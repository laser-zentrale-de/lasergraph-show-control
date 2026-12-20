//! UI integration tests for the button grid (E3 F1 S1) and triggering a
//! button (E3 F1 S2).
//!
//! The DSP is a local TCP listener (the test double).

extern crate lz_ui as gpui;

mod common;

use std::io::Read as _;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use lz_ui::test::{ElementSnapshot, TestWindowExt as _};
use lz_ui::{
    AnyWindowHandle, AppContext as _, Entity, Pixels, ScrollDelta, Size, TestAppContext, Window,
    point, px, size,
};

use lasergraph_show_control::model::{CommandButton, Dsp, Show};
use lasergraph_show_control::ui::MainWindow;

use common::{LARGE, SMALL, open};

/// A DSP double: accepts connections and records what each one received.
struct DspDouble {
    dsp: Dsp,
    connections: Arc<Mutex<Vec<String>>>,
}

impl DspDouble {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut dsp = Dsp::new("Left", addr.ip().to_string());
        dsp.port = addr.port();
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

    fn received(&self) -> Vec<String> {
        self.connections.lock().unwrap().clone()
    }
}

fn button(label: &str, commands: &[&str]) -> CommandButton {
    CommandButton::new(
        label,
        commands.iter().map(|line| line.to_string()).collect(),
        "#03a9f4",
    )
}

fn show(count: usize, columns: u32, rows: u32) -> Show {
    let mut show = Show::default();
    show.grid.columns = columns;
    show.grid.rows = rows;
    show.buttons = (0..count)
        .map(|i| button(&format!("Button {i}"), &["root"]))
        .collect();
    show
}

/// Opens the main window at `window_size` with `show` and lays it out.
async fn opened(
    cx: &mut TestAppContext,
    window_size: Size<Pixels>,
    show: Show,
) -> (AnyWindowHandle, Entity<MainWindow>) {
    // The DSP doubles answer from other threads in real time.
    cx.executor().allow_parking();
    let (handle, view) = open(cx, window_size).await;
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| view.set_show(show, window, cx))
    })
    .unwrap();
    frames(handle, cx);
    (handle, view)
}

/// Renders twice: the grid lays out with the size measured in the first.
fn frames(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.run_until_parked();
    act(handle, cx, |window, cx| window.render_frame(cx));
    act(handle, cx, |window, cx| window.render_frame(cx));
}

fn act<R>(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut lz_ui::App) -> R,
) -> R {
    cx.update_window(handle, |_, window, cx| f(window, cx))
        .unwrap()
}

fn buttons(handle: AnyWindowHandle, cx: &mut TestAppContext, count: usize) -> Vec<ElementSnapshot> {
    act(handle, cx, |window, _| {
        (0..count)
            .map(|i| window.find(format!("command-button-{i}")))
            .collect()
    })
}

fn grid(handle: AnyWindowHandle, cx: &mut TestAppContext) -> lz_ui::Bounds<Pixels> {
    act(handle, cx, |window, _| window.find("button-grid").bounds())
}

fn click(handle: AnyWindowHandle, cx: &mut TestAppContext, index: usize) {
    act(handle, cx, |window, cx| {
        window.click(format!("command-button-{index}"), cx)
    });
}

fn is_sending(view: &Entity<MainWindow>, cx: &mut TestAppContext, index: usize) -> bool {
    view.read_with(cx, |view, _| view.is_sending(index))
}

/// Waits up to 3 s until the send of the button at `index` has finished.
fn wait_until_sent(view: &Entity<MainWindow>, cx: &mut TestAppContext, index: usize) {
    let started = Instant::now();
    while is_sending(view, cx, index) {
        assert!(started.elapsed() < Duration::from_secs(3), "send finished");
        thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
    }
}

// E3 F1 S1 — Grid Layout

#[lz_ui::test]
async fn buttons_are_shown_in_order_row_by_row_with_at_most_columns(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(6, 4, 4)).await;

    let b = buttons(handle, cx, 6);
    for i in 0..4 {
        assert_eq!(b[i].bounds().top(), b[0].bounds().top(), "{i} in row 1");
    }
    for i in 1..4 {
        assert!(b[i].bounds().left() > b[i - 1].bounds().left());
    }
    assert!(b[4].bounds().top() > b[0].bounds().bottom());
    assert_eq!(b[4].bounds().left(), b[0].bounds().left());
    assert_eq!(b[5].bounds().top(), b[4].bounds().top());
    // A short last row keeps the column width.
    assert_eq!(b[4].bounds().size.width, b[0].bounds().size.width);
}

#[lz_ui::test]
async fn button_height_is_the_visible_grid_height_divided_by_rows(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(16, 4, 4)).await;

    let grid = grid(handle, cx);
    let b = buttons(handle, cx, 16);
    let height = b[0].bounds().size.height;
    // Four rows with their gaps fill the grid, minus its frame and padding.
    let used = b[15].bounds().bottom() - b[0].bounds().top();
    assert!(grid.size.height - used <= px(16.), "{used:?} of {grid:?}");
    assert!(height > grid.size.height / 4. - px(16.));
    assert!(b[15].visible());
}

#[lz_ui::test]
async fn buttons_are_at_least_44_high_and_96_wide(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(24, 12, 12)).await;

    for b in buttons(handle, cx, 12) {
        assert!(b.bounds().size.height >= px(44.), "{:?}", b.bounds());
        assert!(b.bounds().size.width >= px(96.), "{:?}", b.bounds());
    }
}

#[lz_ui::test]
async fn a_narrow_window_shows_fewer_columns_in_the_same_order(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(12, 12, 4)).await;

    let grid = grid(handle, cx);
    let b = buttons(handle, cx, 12);
    let top = b[0].bounds().top();
    let columns = b.iter().filter(|b| b.bounds().top() == top).count();
    assert!((1..12).contains(&columns), "{columns}");
    let lefts: Vec<_> = b.iter().map(|b| b.bounds().left()).collect();
    // Row by row, in order, never outside the grid.
    for (i, b) in b.iter().enumerate() {
        assert!(b.bounds().right() <= grid.right(), "{i} is not clipped");
        assert_eq!(b.bounds().left(), lefts[i % columns]);
    }
}

#[lz_ui::test]
async fn the_grid_always_shows_at_least_one_column(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(2, 1, 4)).await;

    let b = buttons(handle, cx, 2);
    assert_eq!(b[0].bounds().left(), b[1].bounds().left());
    assert!(b[1].bounds().top() > b[0].bounds().top());
}

#[lz_ui::test]
async fn resizing_rearranges_without_clipping(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(12, 12, 4)).await;

    for width in [1920., 1280., 800., 640.] {
        cx.simulate_window_resize(handle, size(px(width), px(480.)));
        frames(handle, cx);
        let grid = grid(handle, cx);
        for (i, b) in buttons(handle, cx, 12).iter().enumerate() {
            assert!(b.bounds().right() <= grid.right(), "{i} at {width}");
            assert!(b.bounds().size.width >= px(96.), "{i} at {width}");
        }
    }
}

#[lz_ui::test]
async fn the_grid_scrolls_when_the_buttons_do_not_fit(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(48, 4, 4)).await;

    let last = buttons(handle, cx, 48)[47].bounds();
    assert!(
        last.top() > SMALL.height,
        "the last button is below the window"
    );
    let top = buttons(handle, cx, 1)[0].bounds().top();

    act(handle, cx, |window, cx| {
        window.scroll(
            "command-button-0",
            ScrollDelta::Pixels(point(px(0.), px(-200.))),
            cx,
        )
    });
    frames(handle, cx);

    assert!(buttons(handle, cx, 1)[0].bounds().top() < top);
}

#[lz_ui::test]
async fn each_button_shows_its_label(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(2, 4, 4)).await;

    let b = buttons(handle, cx, 2);
    assert_eq!(b[0].label(), Some("Button 0"));
    assert_eq!(b[1].label(), Some("Button 1"));
}

#[lz_ui::test]
async fn a_long_label_stays_inside_its_button(cx: &mut TestAppContext) {
    let mut show = show(1, 4, 4);
    show.buttons[0].label = "x".repeat(40);
    let (handle, _) = opened(cx, SMALL, show).await;

    let button = buttons(handle, cx, 1)[0].bounds();
    let label = act(handle, cx, |window, _| {
        window.within("command-button-0").find("label").bounds()
    });
    assert!(label.left() >= button.left());
    assert!(label.right() <= button.right());
}

#[lz_ui::test]
async fn an_empty_show_shows_a_hint_how_to_add_buttons(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(0, 4, 4)).await;

    let hint = act(handle, cx, |window, _| window.find("button-grid-hint"));
    assert!(hint.visible());
    assert!(hint.label().is_some_and(|text| text.contains("Add Button")));
}

// E3 F1 S2 — Trigger Button

#[lz_ui::test]
async fn clicking_a_button_in_play_mode_sends_its_command(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(1, 4, 4);
    show.dsps = vec![dsp.dsp.clone()];
    show.buttons[0] = button("Intro", &["root", "film1"]);
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 0);
    assert!(is_sending(&view, cx, 0), "shows the sending state");
    wait_until_sent(&view, cx, 0);

    assert_eq!(dsp.received(), ["root\nfilm1\n"]);
}

#[lz_ui::test]
async fn clicking_a_button_in_edit_mode_sends_nothing(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(1, 4, 4);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show).await;
    act(handle, cx, |window, cx| window.press("secondary-e", cx));

    click(handle, cx, 0);

    assert!(!is_sending(&view, cx, 0));
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}

#[lz_ui::test]
async fn a_sending_button_ignores_clicks_until_its_send_finished(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(1, 4, 4);
    show.dsps = vec![dsp.dsp.clone()];
    // Three lines take at least 200 ms to send.
    show.buttons[0] = button("Intro", &["a", "b", "c"]);
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 0);
    click(handle, cx, 0);
    wait_until_sent(&view, cx, 0);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(dsp.received().len(), 1);

    click(handle, cx, 0);
    wait_until_sent(&view, cx, 0);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(dsp.received().len(), 2);
}

#[lz_ui::test]
async fn different_buttons_send_at_the_same_time(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(2, 4, 4);
    show.dsps = vec![dsp.dsp.clone()];
    show.buttons[0] = button("A", &["a", "a"]);
    show.buttons[1] = button("B", &["b", "b"]);
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 0);
    click(handle, cx, 1);
    assert!(is_sending(&view, cx, 0) && is_sending(&view, cx, 1));
    wait_until_sent(&view, cx, 0);
    wait_until_sent(&view, cx, 1);
    thread::sleep(Duration::from_millis(100));

    let mut received = dsp.received();
    received.sort();
    assert_eq!(received, ["a\na\n", "b\nb\n"]);
}

#[lz_ui::test]
async fn buttons_never_receive_keyboard_focus(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(3, 4, 4);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show).await;

    for _ in 0..10 {
        act(handle, cx, |window, cx| window.press("tab", cx));
        for (i, b) in buttons(handle, cx, 3).iter().enumerate() {
            assert_ne!(b.focused(), Some(true), "button {i}");
        }
    }
    for key in ["enter", "space"] {
        act(handle, cx, |window, cx| window.press(key, cx));
    }
    for i in 0..3 {
        assert!(!is_sending(&view, cx, i));
    }
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}
