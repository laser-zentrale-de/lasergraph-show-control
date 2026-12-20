//! Sending to Lasergraph DSPs over TCP (see
//! `specs/E2-DSP_Connection/DspInterface.md`).
//!
//! Every send and check opens its own connection on its own thread, so a slow
//! or unreachable DSP never delays another one or the UI.

use std::future::Future;
use std::io::{self, Write as _};
use std::net::{TcpStream, ToSocketAddrs as _};
use std::thread;
use std::time::{Duration, Instant};

use futures_channel::oneshot;

use crate::model::Dsp;

/// Connecting to a DSP fails after this time.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

/// Writing one line to a DSP fails after this time.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

/// Pause between two lines of one command.
pub const LINE_PAUSE: Duration = Duration::from_millis(100);

/// Sends the lines of a command to `dsp` as `command_line` messages over one
/// new connection. The error is the cause, e.g. `connection refused`.
pub fn send_command(
    dsp: &Dsp,
    lines: Vec<String>,
) -> impl Future<Output = Result<(), String>> + use<> {
    let (host, port) = (dsp.ip_address.clone(), dsp.port);
    on_own_thread(move || send_command_blocking(&host, port, &lines))
}

/// Sends a `reachability_check` to `dsp`. The error is the cause.
pub fn check_reachable(dsp: &Dsp) -> impl Future<Output = Result<(), String>> + use<> {
    let (host, port) = (dsp.ip_address.clone(), dsp.port);
    on_own_thread(move || connect(&host, port).map(drop).map_err(|e| cause(&e)))
}

fn send_command_blocking(host: &str, port: u16, lines: &[String]) -> Result<(), String> {
    let mut stream = connect(host, port).map_err(|e| cause(&e))?;
    stream
        .set_write_timeout(Some(WRITE_TIMEOUT))
        .map_err(|e| cause(&e))?;
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            thread::sleep(LINE_PAUSE);
        }
        let mut message = Vec::with_capacity(line.len() + 1);
        message.extend_from_slice(line.as_bytes());
        message.push(b'\n');
        stream.write_all(&message).map_err(|e| cause(&e))?;
    }
    // Dropping the stream closes the connection.
    Ok(())
}

/// Connects to the first address of `host` that accepts within
/// [`CONNECT_TIMEOUT`] in total.
fn connect(host: &str, port: u16) -> io::Result<TcpStream> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    let mut last_error = None;
    for addr in (host, port).to_socket_addrs()? {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match TcpStream::connect_timeout(&addr, remaining) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "host has no address")))
}

/// A short, lowercase cause, e.g. `connection refused` or `timed out`.
fn cause(error: &io::Error) -> String {
    if matches!(
        error.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    ) {
        return "timed out".into();
    }
    let text = error.to_string();
    let text = match text.find(" (os error") {
        Some(end) => &text[..end],
        None => &text,
    };
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => text.to_string(),
    }
}

/// Runs blocking work on a new thread; the future resolves with its result.
fn on_own_thread(
    work: impl FnOnce() -> Result<(), String> + Send + 'static,
) -> impl Future<Output = Result<(), String>> {
    let (sender, receiver) = oneshot::channel();
    let spawned = thread::Builder::new().name("dsp".into()).spawn(move || {
        let _ = sender.send(work());
    });
    async move {
        spawned.map_err(|e| format!("could not start a thread: {e}"))?;
        receiver
            .await
            .unwrap_or_else(|_| Err("internal error".into()))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;
    use std::net::{SocketAddr, TcpListener};

    use super::*;

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        // The futures complete from their own thread; a simple poll loop is
        // enough here.
        use std::pin::pin;
        use std::sync::Arc;
        use std::task::{Context, Poll, Wake, Waker};
        struct ThreadWaker(thread::Thread);
        impl Wake for ThreadWaker {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
        let mut cx = Context::from_waker(&waker);
        let mut future = pin!(future);
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return value;
            }
            thread::park();
        }
    }

    fn dsp_at(addr: SocketAddr) -> Dsp {
        let mut dsp = Dsp::new("Test", addr.ip().to_string());
        dsp.port = addr.port();
        dsp
    }

    /// Byte batches with their arrival time.
    type Received = Vec<(Instant, Vec<u8>)>;

    /// A DSP double that accepts one connection and returns everything it
    /// received.
    fn listen() -> (Dsp, thread::JoinHandle<Received>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let dsp = dsp_at(listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut received = Vec::new();
            let mut buffer = [0; 1024];
            loop {
                match stream.read(&mut buffer).unwrap() {
                    0 => return received,
                    n => received.push((Instant::now(), buffer[..n].to_vec())),
                }
            }
        });
        (dsp, handle)
    }

    /// A port on which nothing listens.
    fn closed_port() -> Dsp {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        dsp_at(listener.local_addr().unwrap())
    }

    #[test]
    fn sends_every_line_in_order_and_closes_the_connection() {
        let (dsp, dsp_double) = listen();
        let lines = vec!["root".into(), String::new(), "insert entry 5".into()];

        block_on(send_command(&dsp, lines)).unwrap();

        // The double only returns after the connection was closed.
        let received = dsp_double.join().unwrap();
        let bytes: Vec<u8> = received.iter().flat_map(|(_, b)| b.clone()).collect();
        assert_eq!(bytes, b"root\n\ninsert entry 5\n");
    }

    #[test]
    fn lines_are_sent_at_least_100_ms_apart() {
        let (dsp, dsp_double) = listen();

        block_on(send_command(&dsp, vec!["a".into(), "b".into(), "c".into()])).unwrap();

        let received = dsp_double.join().unwrap();
        assert_eq!(received.len(), 3, "one batch per line: {received:?}");
        for pair in received.windows(2) {
            assert!(pair[1].0 - pair[0].0 >= LINE_PAUSE - Duration::from_millis(5));
        }
    }

    #[test]
    fn every_send_uses_a_new_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let dsp = dsp_at(listener.local_addr().unwrap());
        let accepted = thread::spawn(move || {
            (0..2)
                .map(|_| {
                    let mut text = String::new();
                    listener
                        .accept()
                        .unwrap()
                        .0
                        .read_to_string(&mut text)
                        .unwrap();
                    text
                })
                .collect::<Vec<_>>()
        });

        block_on(send_command(&dsp, vec!["root".into()])).unwrap();
        block_on(send_command(&dsp, vec!["film1".into()])).unwrap();

        assert_eq!(accepted.join().unwrap(), ["root\n", "film1\n"]);
    }

    #[test]
    fn refused_connection_fails_with_the_cause() {
        let error = block_on(send_command(&closed_port(), vec!["root".into()])).unwrap_err();
        assert_eq!(error, "connection refused");
    }

    #[test]
    fn connect_times_out_after_2_seconds() {
        // A non-routable address never answers.
        let mut dsp = Dsp::new("Test", "10.255.255.1");
        dsp.port = 8210;
        let started = Instant::now();

        let result = block_on(check_reachable(&dsp));

        let elapsed = started.elapsed();
        // Some networks reject the address at once; then there is no timeout
        // to measure.
        if result == Err("timed out".into()) {
            assert!(elapsed >= CONNECT_TIMEOUT - Duration::from_millis(50));
            assert!(elapsed < CONNECT_TIMEOUT + Duration::from_secs(1));
        } else {
            assert!(result.is_err());
        }
    }

    #[test]
    fn write_timeout_maps_to_timed_out() {
        assert_eq!(cause(&io::ErrorKind::WouldBlock.into()), "timed out");
        assert_eq!(cause(&io::ErrorKind::TimedOut.into()), "timed out");
    }

    #[test]
    fn cause_is_short_and_lowercase() {
        let error = io::Error::from_raw_os_error(111);
        let text = cause(&error);
        assert!(!text.contains("os error"), "{text}");
        assert!(text.starts_with(char::is_lowercase), "{text}");
    }

    #[test]
    fn check_succeeds_when_the_dsp_accepts_and_sends_nothing() {
        let (dsp, dsp_double) = listen();

        block_on(check_reachable(&dsp)).unwrap();

        assert!(dsp_double.join().unwrap().is_empty());
    }

    #[test]
    fn check_fails_when_the_dsp_refuses() {
        assert_eq!(
            block_on(check_reachable(&closed_port())),
            Err("connection refused".into())
        );
    }

    #[test]
    fn unknown_host_fails() {
        let dsp = Dsp::new("Test", "no-such-dsp.invalid");
        assert!(block_on(check_reachable(&dsp)).is_err());
    }
}
