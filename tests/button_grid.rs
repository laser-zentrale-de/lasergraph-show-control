//! UI integration tests for the button grid (E3 F1 S1), triggering a button
//! (E3 F1 S2), and the grid context menu (E3 F1 S3).
//!
//! The DSP is a local TCP listener (the test double).

extern crate lz_ui as gpui;

mod common;

use std::io::Read as _;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use lz_ui::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
use lz_ui::{
    AnyWindowHandle, AppContext as _, Bounds, ElementId, Entity, Pixels, ScrollDelta, Size,
    TestAppContext, Window, point, px, size,
};

use lasergraph_show_control::model::{CommandButton, Dsp, Show};
use lasergraph_show_control::ui::MainWindow;

use common::{LARGE, SMALL, menu_action, menu_entry, open};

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

fn button(label: &str, commands: &[&str], row: u32, column: u32) -> CommandButton {
    CommandButton::new(
        label,
        commands.iter().map(|line| line.to_string()).collect(),
        "#03a9f4",
    )
    .at(row, column)
}

/// A show with a `columns` × `rows` grid and the buttons at `cells`
/// (`row`, `column`), labeled `Button {row}-{column}`.
fn show(columns: u32, rows: u32, cells: &[(u32, u32)]) -> Show {
    let mut show = Show::default();
    show.grid.columns = columns;
    show.grid.rows = rows;
    show.buttons = cells
        .iter()
        .map(|&(row, column)| button(&format!("Button {row}-{column}"), &["root"], row, column))
        .collect();
    show
}

/// Every cell of a `columns` × `rows` grid.
fn all_cells(columns: u32, rows: u32) -> Vec<(u32, u32)> {
    (1..=rows)
        .flat_map(|row| (1..=columns).map(move |column| (row, column)))
        .collect()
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

fn press(handle: AnyWindowHandle, cx: &mut TestAppContext, key: &str) {
    act(handle, cx, |window, cx| window.press(key, cx));
    frames(handle, cx);
}

fn edit_mode(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    press(handle, cx, "secondary-e");
}

fn button_id(row: u32, column: u32) -> String {
    format!("command-button-{row}-{column}")
}

fn cell_id(row: u32, column: u32) -> String {
    format!("cell-{row}-{column}")
}

fn bounds(handle: AnyWindowHandle, cx: &mut TestAppContext, id: String) -> Bounds<Pixels> {
    act(handle, cx, |window, _| window.find(id).bounds())
}

fn exists(handle: AnyWindowHandle, cx: &mut TestAppContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    act(handle, cx, |window, _| window.try_find(id).is_some())
}

fn grid(handle: AnyWindowHandle, cx: &mut TestAppContext) -> Bounds<Pixels> {
    bounds(handle, cx, "button-grid".into())
}

fn click(handle: AnyWindowHandle, cx: &mut TestAppContext, row: u32, column: u32) {
    act(handle, cx, |window, cx| {
        window.click(button_id(row, column), cx)
    });
}

fn is_sending(view: &Entity<MainWindow>, cx: &mut TestAppContext, row: u32, column: u32) -> bool {
    view.read_with(cx, |view, _| view.is_sending(row, column))
}

/// Waits up to 3 s until the send of the button at `row`, `column` has
/// finished.
fn wait_until_sent(view: &Entity<MainWindow>, cx: &mut TestAppContext, row: u32, column: u32) {
    let started = Instant::now();
    while is_sending(view, cx, row, column) {
        assert!(started.elapsed() < Duration::from_secs(3), "send finished");
        thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
    }
}

fn grid_size(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> (u32, u32) {
    view.read_with(cx, |view, _| {
        (view.show().grid.columns, view.show().grid.rows)
    })
}

fn has_text(handle: AnyWindowHandle, cx: &mut TestAppContext, text: &str) -> bool {
    act(handle, cx, |window, _| {
        !window.find_all_by_label(text).is_empty()
            || lz_ui::base::test_support::texts(window)
                .iter()
                .any(|candidate| candidate.text() == text)
    })
}

/// Replaces the text of the grid size field `id`.
fn fill(handle: AnyWindowHandle, cx: &mut TestAppContext, id: &'static str, text: &str) {
    act(handle, cx, |window, cx| {
        window.within("grid-size").click(id, cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        window.input(text, cx);
    });
    frames(handle, cx);
}

fn dialog_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    exists(handle, cx, "grid-size")
}

fn right_click(handle: AnyWindowHandle, cx: &mut TestAppContext, id: String) {
    act(handle, cx, |window, cx| window.right_click(id, cx));
    frames(handle, cx);
}

/// The labels and disabled states of the open context menu.
fn menu_items(handle: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<(String, bool)> {
    act(handle, cx, |window, _| {
        let menu = window.within("popup-menu");
        (0usize..)
            .map_while(|i| menu.try_find(i))
            .map(|item| {
                (
                    item.label().unwrap_or_default().to_string(),
                    item.disabled() == Some(true),
                )
            })
            .collect()
    })
}

// E3 F1 S1 — Grid Layout: cells

#[lz_ui::test]
async fn the_grid_has_columns_times_rows_cells(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(5, 3, &[])).await;
    edit_mode(handle, cx);

    for (row, column) in all_cells(5, 3) {
        assert!(exists(handle, cx, cell_id(row, column)), "{row}/{column}");
    }
    assert!(!exists(handle, cx, cell_id(1, 6)));
    assert!(!exists(handle, cx, cell_id(4, 1)));
    // Five cells per row, three rows.
    let first = bounds(handle, cx, cell_id(1, 1));
    assert_eq!(bounds(handle, cx, cell_id(1, 5)).top(), first.top());
    assert!(bounds(handle, cx, cell_id(1, 5)).left() > bounds(handle, cx, cell_id(1, 4)).left());
    assert_eq!(bounds(handle, cx, cell_id(3, 1)).left(), first.left());
    assert!(bounds(handle, cx, cell_id(3, 1)).top() > bounds(handle, cx, cell_id(2, 1)).top());
}

#[lz_ui::test]
async fn each_button_fills_the_cell_of_its_row_and_column(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(4, 4, &[(2, 3), (4, 1)])).await;

    for (row, column) in [(2, 3), (4, 1)] {
        assert_eq!(
            bounds(handle, cx, button_id(row, column)),
            bounds(handle, cx, cell_id(row, column))
        );
    }
    // A gap stays where no button is.
    assert!(!exists(handle, cx, button_id(1, 1)));
}

#[lz_ui::test]
async fn empty_cells_are_placeholders_in_edit_mode_only(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(4, 4, &[(1, 1)])).await;
    let placeholder = |handle, cx: &mut TestAppContext, row, column| {
        act(handle, cx, |window, _| {
            window
                .within(cell_id(row, column))
                .try_find("placeholder")
                .is_some_and(|placeholder| placeholder.visible())
        })
    };

    assert!(!placeholder(handle, cx, 1, 2), "invisible in play mode");

    edit_mode(handle, cx);
    for (row, column) in all_cells(4, 4).into_iter().skip(1) {
        assert!(placeholder(handle, cx, row, column), "{row}/{column}");
    }
    assert!(
        !placeholder(handle, cx, 1, 1),
        "the button's cell is not empty"
    );
}

#[lz_ui::test]
async fn clicking_an_empty_cell_in_play_mode_does_nothing(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[(1, 1)]);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show.clone()).await;

    act(handle, cx, |window, cx| window.click(cell_id(1, 2), cx));
    frames(handle, cx);

    assert!(!is_sending(&view, cx, 1, 1));
    assert!(!exists(handle, cx, "popup-menu"));
    assert_eq!(view.read_with(cx, |view, _| view.show().clone()), show);
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}

#[lz_ui::test]
async fn an_empty_show_in_play_mode_shows_a_hint_how_to_add_buttons(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[])).await;

    let hint = act(handle, cx, |window, _| window.find("button-grid-hint"));
    assert!(hint.visible());
    assert!(hint.label().is_some_and(|text| text.contains("empty cell")));

    edit_mode(handle, cx);
    assert!(!exists(handle, cx, "button-grid-hint"));
}

// E3 F1 S1 — Grid Layout: size

#[lz_ui::test]
async fn cells_divide_the_visible_grid_area(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, LARGE, show(4, 4, &[(4, 4)])).await;

    let grid = grid(handle, cx);
    let first = bounds(handle, cx, cell_id(1, 1));
    let last = bounds(handle, cx, button_id(4, 4));
    // Four cells with their gaps fill the grid, minus its frame and padding.
    let used = last.bottom_right() - first.origin;
    assert!(grid.size.width - used.x <= px(16.), "{used:?} of {grid:?}");
    assert!(grid.size.height - used.y <= px(16.), "{used:?} of {grid:?}");
    assert!(first.size.width > grid.size.width / 4. - px(16.));
    assert!(first.size.height > grid.size.height / 4. - px(16.));
    assert!(last.size.width >= first.size.width - px(1.));
}

#[lz_ui::test]
async fn cells_are_at_least_96_wide_and_44_high(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(12, 12, &all_cells(12, 12))).await;

    for (row, column) in all_cells(12, 12) {
        let b = bounds(handle, cx, button_id(row, column));
        assert!(b.size.width >= px(96.), "{row}/{column}: {b:?}");
        assert!(b.size.height >= px(44.), "{row}/{column}: {b:?}");
    }
}

#[lz_ui::test]
async fn the_grid_scrolls_horizontally_and_vertically(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(12, 12, &[(1, 1), (12, 12)])).await;

    let last = bounds(handle, cx, button_id(12, 12));
    assert!(last.left() > SMALL.width, "right of the window");
    assert!(last.top() > SMALL.height, "below the window");
    let first = bounds(handle, cx, button_id(1, 1));

    for delta in [point(px(-5000.), px(0.)), point(px(0.), px(-5000.))] {
        act(handle, cx, |window, cx| {
            window.scroll("button-grid-scroll", ScrollDelta::Pixels(delta), cx)
        });
    }
    frames(handle, cx);

    let moved = bounds(handle, cx, button_id(1, 1));
    assert!(
        moved.left() < first.left() && moved.top() < first.top(),
        "{first:?} → {moved:?}"
    );
    // Scrolled to the end, the last button is fully reachable.
    let grid = grid(handle, cx);
    let last = bounds(handle, cx, button_id(12, 12));
    assert!(
        last.right() <= grid.right() && last.bottom() <= grid.bottom(),
        "{last:?} in {grid:?}"
    );
}

#[lz_ui::test]
async fn a_smaller_window_keeps_every_button_in_its_cell(cx: &mut TestAppContext) {
    let cells = [(1, 1), (1, 6), (2, 3), (4, 6)];
    let (handle, _) = opened(cx, LARGE, show(6, 4, &cells)).await;

    for width in [1920., 1280., 800., 640.] {
        cx.simulate_window_resize(handle, size(px(width), px(480.)));
        frames(handle, cx);
        for (row, column) in cells {
            let b = bounds(handle, cx, button_id(row, column));
            assert_eq!(
                b,
                bounds(handle, cx, cell_id(row, column)),
                "{row}/{column} at {width}"
            );
            assert!(b.size.width >= px(96.), "{row}/{column} at {width}");
        }
        // Columns and rows keep their order.
        let left = |handle, cx: &mut _, column| bounds(handle, cx, button_id(1, column)).left();
        assert!(left(handle, cx, 1) < left(handle, cx, 6));
        assert_eq!(
            bounds(handle, cx, button_id(4, 6)).left(),
            bounds(handle, cx, button_id(1, 6)).left()
        );
    }
}

// E3 F1 S1 — Grid Layout: grid size dialog

#[lz_ui::test]
async fn grid_size_is_available_in_edit_mode_only(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[])).await;

    assert!(
        cx.update(|cx| menu_entry(cx, "Edit", "Grid Size…")).1,
        "disabled"
    );
    press(handle, cx, "secondary-g");
    assert!(!dialog_open(handle, cx));
    let action = cx.update(|cx| menu_action(cx, "Edit", "Grid Size…"));
    act(handle, cx, |window, cx| window.dispatch_action(action, cx));
    frames(handle, cx);
    assert!(!dialog_open(handle, cx));

    edit_mode(handle, cx);
    assert!(
        !cx.update(|cx| menu_entry(cx, "Edit", "Grid Size…")).1,
        "enabled"
    );
    press(handle, cx, "secondary-g");
    assert!(dialog_open(handle, cx));
    press(handle, cx, "escape");
    assert!(!dialog_open(handle, cx));

    let action = cx.update(|cx| menu_action(cx, "Edit", "Grid Size…"));
    act(handle, cx, |window, cx| window.dispatch_action(action, cx));
    frames(handle, cx);
    assert!(dialog_open(handle, cx));
}

#[lz_ui::test]
async fn the_grid_size_dialog_shows_and_applies_the_size(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[])).await;
    assert_eq!(grid_size(&view, cx), (4, 4), "a new show has 4 × 4 cells");
    edit_mode(handle, cx);
    press(handle, cx, "secondary-g");

    act(handle, cx, |window, _| {
        let dialog = window.within("grid-size");
        assert_eq!(dialog.find("grid-columns").value(), Some("4"));
        assert_eq!(dialog.find("grid-rows").value(), Some("4"));
    });

    fill(handle, cx, "grid-columns", "12");
    fill(handle, cx, "grid-rows", "1");
    assert_eq!(grid_size(&view, cx), (12, 1), "applied right away");
    assert!(exists(handle, cx, cell_id(1, 12)));
    assert!(!exists(handle, cx, cell_id(2, 1)));

    for value in ["0", "13", "x", ""] {
        fill(handle, cx, "grid-columns", value);
        fill(handle, cx, "grid-rows", value);
        assert!(has_text(
            handle,
            cx,
            "Columns must be a number from 1 to 12."
        ));
        assert!(has_text(handle, cx, "Rows must be a number from 1 to 12."));
        assert_eq!(grid_size(&view, cx), (12, 1), "{value:?}");
    }
}

#[lz_ui::test]
async fn the_grid_size_never_takes_a_button_its_cell(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[(3, 4)])).await;
    edit_mode(handle, cx);
    press(handle, cx, "secondary-g");

    fill(handle, cx, "grid-columns", "6");
    fill(handle, cx, "grid-rows", "5");
    assert_eq!(grid_size(&view, cx), (6, 5));
    assert_eq!(
        bounds(handle, cx, button_id(3, 4)),
        bounds(handle, cx, cell_id(3, 4))
    );

    fill(handle, cx, "grid-columns", "3");
    assert!(has_text(
        handle,
        cx,
        "Button \u{201c}Button 3-4\u{201d} is in column 4."
    ));
    fill(handle, cx, "grid-rows", "2");
    assert!(has_text(
        handle,
        cx,
        "Button \u{201c}Button 3-4\u{201d} is in row 3."
    ));
    assert_eq!(grid_size(&view, cx), (6, 5));
    assert!(exists(handle, cx, button_id(3, 4)));
}

#[lz_ui::test]
async fn close_closes_the_grid_size_dialog(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[])).await;
    edit_mode(handle, cx);
    press(handle, cx, "secondary-g");

    act(handle, cx, |window, cx| {
        let close = window.find_all_by_label("Close");
        let id = close[0].path().last().cloned().unwrap();
        window.click(id, cx);
    });
    frames(handle, cx);
    assert!(!dialog_open(handle, cx));
}

// E3 F1 S1 — Grid Layout: buttons

#[lz_ui::test]
async fn each_button_shows_its_label(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[(1, 1), (2, 2)])).await;

    for (row, column) in [(1, 1), (2, 2)] {
        let label = act(handle, cx, |window, _| {
            window
                .find(button_id(row, column))
                .label()
                .map(str::to_string)
        });
        assert_eq!(
            label.as_deref(),
            Some(format!("Button {row}-{column}").as_str())
        );
    }
}

#[lz_ui::test]
async fn a_long_label_stays_inside_its_button(cx: &mut TestAppContext) {
    let mut show = show(4, 4, &[(1, 1)]);
    show.buttons[0].label = "x".repeat(40);
    let (handle, _) = opened(cx, SMALL, show).await;

    let button = bounds(handle, cx, button_id(1, 1));
    let label = act(handle, cx, |window, _| {
        window.within(button_id(1, 1)).find("label").bounds()
    });
    assert!(label.left() >= button.left());
    assert!(label.right() <= button.right());
}

// E3 F1 S2 — Trigger Button

#[lz_ui::test]
async fn clicking_a_button_in_play_mode_sends_its_command(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[]);
    show.dsps = vec![dsp.dsp.clone()];
    show.buttons = vec![button("Intro", &["root", "film1"], 2, 3)];
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 2, 3);
    assert!(is_sending(&view, cx, 2, 3), "shows the sending state");
    wait_until_sent(&view, cx, 2, 3);

    assert_eq!(dsp.received(), ["root\nfilm1\n"]);
}

#[lz_ui::test]
async fn clicking_a_button_in_edit_mode_sends_nothing(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[(1, 1)]);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show).await;
    edit_mode(handle, cx);

    click(handle, cx, 1, 1);

    assert!(!is_sending(&view, cx, 1, 1));
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}

#[lz_ui::test]
async fn right_clicking_a_button_in_play_mode_sends_nothing(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[(1, 1)]);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show).await;

    right_click(handle, cx, button_id(1, 1));

    assert!(!is_sending(&view, cx, 1, 1));
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}

#[lz_ui::test]
async fn a_sending_button_ignores_clicks_until_its_send_finished(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[]);
    show.dsps = vec![dsp.dsp.clone()];
    // Three lines take at least 200 ms to send.
    show.buttons = vec![button("Intro", &["a", "b", "c"], 1, 1)];
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 1, 1);
    click(handle, cx, 1, 1);
    wait_until_sent(&view, cx, 1, 1);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(dsp.received().len(), 1);

    click(handle, cx, 1, 1);
    wait_until_sent(&view, cx, 1, 1);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(dsp.received().len(), 2);
}

#[lz_ui::test]
async fn different_buttons_send_at_the_same_time(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let mut show = show(4, 4, &[]);
    show.dsps = vec![dsp.dsp.clone()];
    show.buttons = vec![
        button("A", &["a", "a"], 1, 1),
        button("B", &["b", "b"], 3, 2),
    ];
    let (handle, view) = opened(cx, SMALL, show).await;

    click(handle, cx, 1, 1);
    click(handle, cx, 3, 2);
    assert!(is_sending(&view, cx, 1, 1) && is_sending(&view, cx, 3, 2));
    wait_until_sent(&view, cx, 1, 1);
    wait_until_sent(&view, cx, 3, 2);
    thread::sleep(Duration::from_millis(100));

    let mut received = dsp.received();
    received.sort();
    assert_eq!(received, ["a\na\n", "b\nb\n"]);
}

#[lz_ui::test]
async fn buttons_never_receive_keyboard_focus(cx: &mut TestAppContext) {
    let dsp = DspDouble::new();
    let cells = [(1, 1), (1, 2), (2, 1)];
    let mut show = show(4, 4, &cells);
    show.dsps = vec![dsp.dsp.clone()];
    let (handle, view) = opened(cx, SMALL, show).await;

    for _ in 0..10 {
        act(handle, cx, |window, cx| window.press("tab", cx));
        for (row, column) in cells {
            let focused = act(handle, cx, |window, _| {
                window.find(button_id(row, column)).focused()
            });
            assert_ne!(focused, Some(true), "button {row}/{column}");
        }
    }
    for key in ["enter", "space"] {
        act(handle, cx, |window, cx| window.press(key, cx));
    }
    for (row, column) in cells {
        assert!(!is_sending(&view, cx, row, column));
    }
    thread::sleep(Duration::from_millis(200));
    assert!(dsp.received().is_empty());
}

// E3 F1 S3 — Grid Context Menu

#[lz_ui::test]
async fn right_clicking_a_button_in_edit_mode_opens_its_context_menu(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[(1, 1)])).await;
    edit_mode(handle, cx);

    right_click(handle, cx, button_id(1, 1));

    let labels: Vec<_> = menu_items(handle, cx)
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(labels, ["Edit…", "Delete…", "Add Button…", "Grid Size…"]);
    // At the mouse pointer: inside the right-clicked button's cell.
    let menu = act(handle, cx, |window, _| window.find("popup-menu").bounds());
    let cell = bounds(handle, cx, cell_id(1, 1));
    assert!(cell.contains(&menu.origin), "{menu:?} at {cell:?}");
}

#[lz_ui::test]
async fn right_clicking_an_empty_cell_in_edit_mode_opens_its_context_menu(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[(1, 1)])).await;
    edit_mode(handle, cx);

    right_click(handle, cx, cell_id(2, 2));

    let labels: Vec<_> = menu_items(handle, cx)
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(labels, ["Add Button…", "Grid Size…"]);
    let menu = act(handle, cx, |window, _| window.find("popup-menu").bounds());
    let cell = bounds(handle, cx, cell_id(2, 2));
    assert!(cell.contains(&menu.origin), "{menu:?} at {cell:?}");
}

#[lz_ui::test]
async fn grid_size_in_the_context_menu_opens_the_grid_size_dialog(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[])).await;
    edit_mode(handle, cx);
    right_click(handle, cx, cell_id(1, 1));

    act(handle, cx, |window, cx| {
        window.within("popup-menu").click(1usize, cx)
    });
    frames(handle, cx);

    assert!(!exists(handle, cx, "popup-menu"));
    assert!(dialog_open(handle, cx));
}

#[lz_ui::test]
async fn escape_and_clicking_outside_close_the_context_menu(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[])).await;
    edit_mode(handle, cx);

    right_click(handle, cx, cell_id(1, 1));
    assert!(exists(handle, cx, "popup-menu"));
    press(handle, cx, "escape");
    assert!(!exists(handle, cx, "popup-menu"));

    right_click(handle, cx, cell_id(1, 1));
    assert!(exists(handle, cx, "popup-menu"));
    act(handle, cx, |window, cx| window.click("show-name", cx));
    frames(handle, cx);
    assert!(!exists(handle, cx, "popup-menu"));
}

#[lz_ui::test]
async fn right_clicking_the_grid_in_play_mode_opens_no_context_menu(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, SMALL, show(4, 4, &[(1, 1)])).await;

    right_click(handle, cx, button_id(1, 1));
    assert!(!exists(handle, cx, "popup-menu"));
    right_click(handle, cx, cell_id(2, 2));
    assert!(!exists(handle, cx, "popup-menu"));
}

// Move buttons (E3 F2 S4).

fn labels(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Vec<(u32, u32, String)> {
    view.read_with(cx, |view, _| {
        let mut labels: Vec<_> = view
            .show()
            .buttons
            .iter()
            .map(|button| (button.row, button.column, button.label.clone()))
            .collect();
        labels.sort();
        labels
    })
}

/// Drags from the center of cell `from` to the window-local point `to`,
/// rendering a frame between the steps.
fn drag(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    from: (u32, u32),
    to: lz_ui::Point<Pixels>,
) -> bool {
    let start = bounds(handle, cx, cell_id(from.0, from.1)).center();
    act(handle, cx, |window, cx| {
        window.pointer_down(start, lz_ui::MouseButton::Left, cx)
    });
    act(handle, cx, |window, cx| {
        window.pointer_move(
            start + point(px(10.), px(10.)),
            Some(lz_ui::MouseButton::Left),
            cx,
        )
    });
    act(handle, cx, |window, cx| {
        window.pointer_move(to, Some(lz_ui::MouseButton::Left), cx)
    });
    let dragging = act(handle, cx, |_, cx| cx.has_active_drag());
    act(handle, cx, |window, cx| {
        window.pointer_up(to, lz_ui::MouseButton::Left, cx)
    });
    frames(handle, cx);
    dragging
}

fn cell_center(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    row: u32,
    column: u32,
) -> lz_ui::Point<Pixels> {
    bounds(handle, cx, cell_id(row, column)).center()
}

#[lz_ui::test]
async fn dropping_on_an_empty_cell_moves_the_button_there(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[(1, 1), (1, 2)])).await;
    edit_mode(handle, cx);

    let to = cell_center(handle, cx, 3, 3);
    assert!(drag(handle, cx, (1, 1), to), "the button is dragged");

    assert_eq!(
        labels(&view, cx),
        [
            (1, 2, "Button 1-2".to_string()),
            (3, 3, "Button 1-1".to_string())
        ]
    );
    assert!(!exists(handle, cx, button_id(1, 1)));
    assert!(exists(handle, cx, button_id(3, 3)));
}

#[lz_ui::test]
async fn dropping_on_another_button_swaps_only_the_two(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[(1, 1), (1, 2), (2, 2)])).await;
    edit_mode(handle, cx);

    let to = cell_center(handle, cx, 2, 2);
    drag(handle, cx, (1, 1), to);

    assert_eq!(
        labels(&view, cx),
        [
            (1, 1, "Button 2-2".to_string()),
            (1, 2, "Button 1-2".to_string()),
            (2, 2, "Button 1-1".to_string())
        ]
    );
}

#[lz_ui::test]
async fn dropping_outside_the_grid_keeps_every_button(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[(1, 1), (1, 2)])).await;
    edit_mode(handle, cx);
    let before = labels(&view, cx);

    let header = bounds(handle, cx, "header".into()).center();
    drag(handle, cx, (1, 1), header);

    assert_eq!(labels(&view, cx), before);
}

#[lz_ui::test]
async fn buttons_cannot_be_dragged_in_play_mode(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, LARGE, show(4, 4, &[(1, 1)])).await;
    let before = labels(&view, cx);

    let to = cell_center(handle, cx, 3, 3);
    assert!(!drag(handle, cx, (1, 1), to), "no drag in play mode");

    assert_eq!(labels(&view, cx), before);
}
