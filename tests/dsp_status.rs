//! UI integration tests for sending commands (E2 F2 S1), the initial check
//! (E2 F3 S1), and the DSP status indicator (E2 F3 S2).
//!
//! Each DSP is a local TCP listener (the test double) or a closed port.

extern crate lz_ui as gpui;

mod common;

use std::io::Read as _;
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use lz_ui::test::TestWindowExt as _;
use lz_ui::{AnyWindowHandle, AppContext as _, Entity, Task, TestAppContext};

use lasergraph_show_control::model::{CommandButton, Dsp, DspGroup, DspStatus, Show};
use lasergraph_show_control::ui::{MainWindow, MessageKind};

use common::{LARGE, SMALL, open};

/// A DSP double: accepts connections and records what each one received.
struct DspDouble {
    dsp: Dsp,
    connections: Arc<Mutex<Vec<String>>>,
}

impl DspDouble {
    fn new(name: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        Self::on(name, listener)
    }

    fn on(name: &str, listener: TcpListener) -> Self {
        let dsp = dsp(name, listener.local_addr().unwrap());
        let connections = Arc::new(Mutex::new(Vec::new()));
        let recorded = connections.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut text = String::new();
                stream.unwrap().read_to_string(&mut text).unwrap();
                recorded.lock().unwrap().push(text);
            }
        });
        Self { dsp, connections }
    }

    /// What each connection received so far, waiting up to 2 s for `count`.
    fn received(&self, count: usize) -> Vec<String> {
        let started = Instant::now();
        loop {
            let connections = self.connections.lock().unwrap().clone();
            if connections.len() >= count || started.elapsed() > Duration::from_secs(2) {
                return connections;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn dsp(name: &str, addr: SocketAddr) -> Dsp {
    let mut dsp = Dsp::new(name, addr.ip().to_string());
    dsp.port = addr.port();
    dsp
}

/// A DSP on a port where nothing listens.
fn unreachable(name: &str) -> Dsp {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    dsp(name, listener.local_addr().unwrap())
}

fn show(dsps: Vec<Dsp>, groups: Vec<DspGroup>) -> Show {
    let mut show = Show::default();
    show.dsps = dsps;
    show.groups = groups;
    show
}

fn group(name: &str, dsps: &[&str]) -> DspGroup {
    let mut group = DspGroup::new(name);
    group.dsps = dsps.iter().map(|dsp| dsp.to_string()).collect();
    group
}

fn button(group: &str, commands: &[&str]) -> CommandButton {
    let mut button = CommandButton::new(
        "Intro",
        commands.iter().map(|line| line.to_string()).collect(),
        "#03a9f4",
    );
    button.group = group.into();
    button
}

/// Opens the main window with `show`, without waiting for the checks.
async fn open_with(
    cx: &mut TestAppContext,
    show: Show,
) -> (AnyWindowHandle, Entity<MainWindow>, Task<()>) {
    // The DSP doubles answer from other threads in real time.
    cx.executor().allow_parking();
    let (handle, view) = open(cx, SMALL).await;
    let checks = cx
        .update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.open_show(show, window, cx))
        })
        .unwrap();
    (handle, view, checks)
}

/// Opens the main window with `show` and waits for every check.
async fn opened(cx: &mut TestAppContext, show: Show) -> (AnyWindowHandle, Entity<MainWindow>) {
    let (handle, view, checks) = open_with(cx, show).await;
    checks.await;
    cx.run_until_parked();
    (handle, view)
}

async fn send(view: &Entity<MainWindow>, button: CommandButton, cx: &mut TestAppContext) {
    let sending = view.update(cx, |view, cx| view.send_command(&button, cx));
    sending.await;
    cx.run_until_parked();
}

fn status(view: &Entity<MainWindow>, name: &str, cx: &mut TestAppContext) -> DspStatus {
    view.read_with(cx, |view, cx| view.dsp_statuses().read(cx).status(name))
}

fn errors(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Vec<String> {
    view.read_with(cx, |view, cx| {
        view.messages()
            .read(cx)
            .messages()
            .iter()
            .filter(|message| *message.kind() == MessageKind::Error)
            .map(|message| message.text().to_string())
            .collect()
    })
}

fn dot_label(handle: AnyWindowHandle, cx: &mut TestAppContext) -> String {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.find("dsp-status").label().unwrap().to_string()
    })
    .unwrap()
}

fn is_failed(status: &DspStatus, cause: &str) -> bool {
    matches!(status, DspStatus::Failed { error, .. } if error == cause)
}

// E2 F3 S1 — Initial Check

#[lz_ui::test]
async fn opening_a_show_checks_every_dsp_without_sending_data(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let right = DspDouble::new("Right");
    let (_, view) = opened(cx, show(vec![left.dsp.clone(), right.dsp.clone()], vec![])).await;

    assert_eq!(status(&view, "Left", cx), DspStatus::Ok);
    assert_eq!(status(&view, "Right", cx), DspStatus::Ok);
    assert_eq!(left.received(1), [""]);
    assert_eq!(right.received(1), [""]);
    assert!(errors(&view, cx).is_empty());
}

#[lz_ui::test]
async fn a_dsp_is_checking_while_its_check_runs(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (_, view, checks) = open_with(cx, show(vec![left.dsp.clone()], vec![])).await;

    assert_eq!(status(&view, "Left", cx), DspStatus::Checking);
    checks.await;
    cx.run_until_parked();
    assert_eq!(status(&view, "Left", cx), DspStatus::Ok);
}

#[lz_ui::test]
async fn a_failed_check_sets_failed_and_names_the_dsp_and_cause(cx: &mut TestAppContext) {
    let (_, view) = opened(cx, show(vec![unreachable("Left")], vec![])).await;

    assert!(is_failed(&status(&view, "Left", cx), "connection refused"));
    assert_eq!(
        errors(&view, cx),
        ["Couldn’t reach DSP \"Left\": connection refused."]
    );
}

#[lz_ui::test]
async fn checks_run_in_parallel(cx: &mut TestAppContext) {
    // Non-routable addresses: each check takes up to the 2 s timeout.
    let dsps = (1..=3)
        .map(|i| Dsp::new(format!("DSP {i}"), format!("10.255.255.{i}")))
        .collect();
    let started = Instant::now();

    let (_, view) = opened(cx, show(dsps, vec![])).await;

    assert!(started.elapsed() < Duration::from_secs(4));
    for i in 1..=3 {
        let status = status(&view, &format!("DSP {i}"), cx);
        assert!(matches!(status, DspStatus::Failed { .. }), "{status:?}");
    }
}

#[lz_ui::test]
async fn the_ui_stays_responsive_while_checking(cx: &mut TestAppContext) {
    let (handle, view, _checks) =
        open_with(cx, show(vec![Dsp::new("Slow", "10.255.255.1")], vec![])).await;

    // The check is still running; the window keeps handling input.
    cx.update_window(handle, |_, window, cx| window.press("secondary-e", cx))
        .unwrap();
    assert!(view.read_with(cx, |view, _| view.is_edit_mode()));
}

// E2 F2 S1 — Send Commands

#[lz_ui::test]
async fn sends_the_lines_to_every_dsp_of_the_group_only(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let right = DspDouble::new("Right");
    let back = DspDouble::new("Back");
    let (_, view) = opened(
        cx,
        show(
            vec![left.dsp.clone(), right.dsp.clone(), back.dsp.clone()],
            vec![group("Stage", &["Left", "Right"])],
        ),
    )
    .await;

    send(&view, button("Stage", &["root", "", "film1"]), cx).await;

    // The first connection is the check; the send uses a new one.
    assert_eq!(left.received(2), ["", "root\n\nfilm1\n"]);
    assert_eq!(right.received(2), ["", "root\n\nfilm1\n"]);
    assert_eq!(back.received(2), [""]);
    assert!(
        errors(&view, cx).is_empty(),
        "a successful send shows no message"
    );
}

#[lz_ui::test]
async fn the_group_all_sends_to_every_dsp(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let right = DspDouble::new("Right");
    let (_, view) = opened(cx, show(vec![left.dsp.clone(), right.dsp.clone()], vec![])).await;

    send(&view, button("All", &["root"]), cx).await;

    assert_eq!(left.received(2), ["", "root\n"]);
    assert_eq!(right.received(2), ["", "root\n"]);
}

#[lz_ui::test]
async fn a_failing_dsp_does_not_stop_the_others(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (_, view) = opened(
        cx,
        show(vec![unreachable("Right"), left.dsp.clone()], vec![]),
    )
    .await;
    view.update(cx, |view, cx| {
        view.messages().update(cx, |messages, cx| {
            let ids: Vec<_> = messages.messages().iter().map(|m| m.id()).collect();
            ids.into_iter().for_each(|id| messages.close(id, cx));
        })
    });

    send(&view, button("All", &["root", "film1"]), cx).await;

    assert_eq!(left.received(2), ["", "root\nfilm1\n"]);
    assert_eq!(status(&view, "Left", cx), DspStatus::Ok);
    assert!(is_failed(&status(&view, "Right", cx), "connection refused"));
    assert_eq!(
        errors(&view, cx),
        ["Couldn’t send to DSP \"Right\": connection refused."]
    );
}

#[lz_ui::test]
async fn sends_to_dsps_in_parallel(cx: &mut TestAppContext) {
    // Non-routable addresses: each send takes up to the 2 s timeout.
    let left = DspDouble::new("Left");
    let dsps = vec![
        Dsp::new("Slow 1", "10.255.255.1"),
        Dsp::new("Slow 2", "10.255.255.2"),
        left.dsp.clone(),
    ];
    let (_, view, _checks) = open_with(cx, show(dsps, vec![])).await;
    let started = Instant::now();

    send(&view, button("All", &["root"]), cx).await;

    assert!(started.elapsed() < Duration::from_secs(4));
    assert!(left.received(2).contains(&"root\n".to_string()));
}

#[lz_ui::test]
async fn an_empty_group_sends_nothing_and_names_the_group(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (_, view) = opened(cx, show(vec![left.dsp.clone()], vec![group("Empty", &[])])).await;

    send(&view, button("Empty", &["root"]), cx).await;

    assert_eq!(errors(&view, cx), ["Group \"Empty\" has no DSPs."]);
    assert_eq!(left.received(2), [""]);
}

// E2 F3 S2 — Status Indicator

#[lz_ui::test]
async fn the_dot_is_muted_without_dsps(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, show(vec![], vec![])).await;

    assert_eq!(dot_label(handle, cx), "DSP status: unknown");
}

#[lz_ui::test]
async fn the_dot_is_muted_while_checking(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (handle, _, checks) = open_with(cx, show(vec![left.dsp.clone()], vec![])).await;

    assert_eq!(dot_label(handle, cx), "DSP status: unknown");
    checks.await;
}

#[lz_ui::test]
async fn the_dot_is_green_when_every_dsp_is_ok(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (handle, _) = opened(cx, show(vec![left.dsp.clone()], vec![])).await;

    assert_eq!(dot_label(handle, cx), "DSP status: all OK");
}

#[lz_ui::test]
async fn the_dot_is_red_when_one_dsp_failed(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (handle, _) = opened(
        cx,
        show(vec![left.dsp.clone(), unreachable("Right")], vec![]),
    )
    .await;

    assert_eq!(dot_label(handle, cx), "DSP status: failed");
}

#[lz_ui::test]
async fn sends_update_the_status_and_the_dot_turns_green_again(cx: &mut TestAppContext) {
    // Reserve a port, check while it is closed, then let the DSP come up.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let (handle, view) = opened(cx, show(vec![dsp("Left", addr)], vec![])).await;
    assert_eq!(dot_label(handle, cx), "DSP status: failed");

    let left = DspDouble::on("Left", TcpListener::bind(addr).unwrap());
    send(&view, button("All", &["root"]), cx).await;

    assert_eq!(left.received(1), ["root\n"]);
    assert_eq!(status(&view, "Left", cx), DspStatus::Ok);
    assert_eq!(dot_label(handle, cx), "DSP status: all OK");
}

#[lz_ui::test]
async fn a_dsp_not_targeted_by_a_send_keeps_its_status(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let (_, view) = opened(
        cx,
        show(
            vec![left.dsp.clone(), unreachable("Right")],
            vec![group("Left only", &["Left"])],
        ),
    )
    .await;
    let before = status(&view, "Right", cx);

    send(&view, button("Left only", &["root"]), cx).await;

    assert_eq!(status(&view, "Right", cx), before);
}

#[lz_ui::test]
async fn a_status_change_does_not_move_the_header(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, show(vec![unreachable("Left")], vec![])).await;
    let places = |cx: &mut TestAppContext| {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            ["show-name", "edit-mode", "dsp-status"].map(|id| window.find(id).bounds())
        })
        .unwrap()
    };
    let failed = places(cx);

    let empty = show(vec![], vec![]);
    let checks = cx
        .update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.open_show(empty, window, cx))
        })
        .unwrap();
    checks.await;

    assert_eq!(dot_label(handle, cx), "DSP status: unknown");
    assert_eq!(places(cx), failed);
}

// Popover

fn open_popover(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click("dsp-status", cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn is_popover_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.try_find("dsp-status-list").is_some()
    })
    .unwrap()
}

/// The texts of a DSP's row in the popover, by element id.
fn row(handle: AnyWindowHandle, name: &str, cx: &mut TestAppContext) -> Vec<(String, String)> {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let row = window.within(format!("dsp-{name}"));
        ["name", "address", "result", "error", "failed-at"]
            .into_iter()
            .filter_map(|id| {
                row.try_find(id)
                    .map(|text| (id.to_string(), text.label().unwrap().to_string()))
            })
            .collect()
    })
    .unwrap()
}

#[lz_ui::test]
async fn clicking_the_dot_opens_the_popover_with_every_dsp(cx: &mut TestAppContext) {
    let left = DspDouble::new("Left");
    let right = unreachable("Right");
    let right_address = format!("127.0.0.1:{}", right.port);
    let (handle, _) = opened(cx, show(vec![left.dsp.clone(), right], vec![])).await;
    assert!(!is_popover_open(handle, cx));

    open_popover(handle, cx);

    assert!(is_popover_open(handle, cx));
    let left_row = row(handle, "Left", cx);
    assert_eq!(
        left_row,
        [
            ("name".into(), "Left".into()),
            ("address".into(), format!("127.0.0.1:{}", left.dsp.port)),
            ("result".into(), "OK".into()),
        ]
    );
    let right_row = row(handle, "Right", cx);
    assert_eq!(right_row[0], ("name".into(), "Right".into()));
    assert_eq!(right_row[1], ("address".into(), right_address));
    assert_eq!(right_row[2], ("result".into(), "Failed".into()));
    assert_eq!(right_row[3], ("error".into(), "connection refused".into()));
    let (id, failed_at) = &right_row[4];
    assert_eq!(id, "failed-at");
    let time = failed_at.strip_prefix("Failed at ").unwrap();
    assert!(
        time.len() == 8 && time.chars().filter(|c| *c == ':').count() == 2,
        "{time}"
    );
}

#[lz_ui::test]
async fn escape_closes_the_popover(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, show(vec![unreachable("Left")], vec![])).await;
    open_popover(handle, cx);
    assert!(is_popover_open(handle, cx));

    cx.update_window(handle, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();

    assert!(!is_popover_open(handle, cx));
}

#[lz_ui::test]
async fn clicking_outside_closes_the_popover(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, show(vec![unreachable("Left")], vec![])).await;
    open_popover(handle, cx);
    assert!(is_popover_open(handle, cx));

    cx.update_window(handle, |_, window, cx| window.click("button-grid", cx))
        .unwrap();
    cx.run_until_parked();

    assert!(!is_popover_open(handle, cx));
}

#[lz_ui::test]
async fn the_popover_fits_the_smallest_and_largest_window(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, show(vec![unreachable("Left")], vec![])).await;
    for size in [SMALL, LARGE] {
        cx.simulate_window_resize(handle, size);
        open_popover(handle, cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let list = window.find("dsp-status-list").bounds();
            assert!(list.left() >= lz_ui::px(0.) && list.right() <= size.width);
            assert!(list.top() >= lz_ui::px(0.) && list.bottom() <= size.height);
        })
        .unwrap();
        cx.update_window(handle, |_, window, cx| window.press("escape", cx))
            .unwrap();
        cx.run_until_parked();
    }
}
