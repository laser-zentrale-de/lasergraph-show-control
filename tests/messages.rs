//! UI integration tests for the message area (E1 F1 S2).

extern crate lz_ui as gpui;

mod common;

use std::time::Duration;

use lz_ui::component::WindowExt as _;
use lz_ui::test::TestWindowExt as _;
use lz_ui::{AnyWindowHandle, AppContext as _, Entity, Focusable as _, TestAppContext};

use lasergraph_show_control::ui::{MainWindow, MessageKind, Messages};

use common::{LARGE, SMALL, open};

fn messages(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Entity<Messages> {
    view.read_with(cx, |view, _| view.messages().clone())
}

fn shown(messages: &Entity<Messages>, cx: &mut TestAppContext) -> Vec<(MessageKind, String)> {
    messages.read_with(cx, |messages, _| {
        messages
            .messages()
            .iter()
            .map(|message| (message.kind().clone(), message.text().to_string()))
            .collect()
    })
}

fn is_main_view_focused(
    handle: AnyWindowHandle,
    view: &Entity<MainWindow>,
    cx: &mut TestAppContext,
) -> bool {
    cx.update_window(handle, |_, window, cx| {
        view.read(cx).focus_handle(cx).is_focused(window)
    })
    .unwrap()
}

fn success(topic: &str) -> MessageKind {
    MessageKind::Success {
        topic: topic.into(),
    }
}

// Error messages

#[lz_ui::test]
async fn error_message_names_its_cause_and_disappears_after_2_seconds(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);

    let id = messages.update(cx, |messages, cx| {
        messages.show_error("Couldn’t reach DSP 192.168.1.20.", cx)
    });
    cx.executor().advance_clock(Duration::from_millis(1900));
    cx.run_until_parked();

    assert_eq!(
        shown(&messages, cx),
        [(
            MessageKind::Error,
            "Couldn’t reach DSP 192.168.1.20.".into()
        )]
    );
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(id.element_id()).visible());
    })
    .unwrap();

    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(shown(&messages, cx).is_empty());
}

#[lz_ui::test]
async fn error_message_closes_with_its_close_button(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);

    let id = messages.update(cx, |messages, cx| messages.show_error("First failure.", cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.within(id.element_id()).click("close", cx);
    })
    .unwrap();
    cx.run_until_parked();

    assert!(shown(&messages, cx).is_empty());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(id.element_id()).is_none());
    })
    .unwrap();
}

#[lz_ui::test]
async fn several_error_messages_show_newest_at_the_bottom(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);

    let first = messages.update(cx, |messages, cx| messages.show_error("First failure.", cx));
    let second = messages.update(cx, |messages, cx| {
        messages.show_error("Second failure.", cx)
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let first = window.find(first.element_id());
        let second = window.find(second.element_id());
        assert!(first.visible() && second.visible());
        assert!(second.bounds().top() >= first.bounds().bottom());
    })
    .unwrap();
}

#[lz_ui::test]
async fn messages_are_shown_at_the_bottom_right_over_the_grid(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, LARGE).await;
    let messages = messages(&view, cx);

    let id = messages.update(cx, |messages, cx| messages.show_error("Failure.", cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let grid = window.find("button-grid").bounds();
        let message = window.find(id.element_id()).bounds();
        assert!(grid.contains(&message.origin));
        assert!(message.right() <= grid.right() && message.bottom() <= grid.bottom());
        assert!(message.center().x > grid.center().x && message.center().y > grid.center().y);
    })
    .unwrap();
}

#[lz_ui::test]
async fn messages_do_not_take_focus_or_open_a_dialog(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);
    assert!(is_main_view_focused(handle, &view, cx));

    messages.update(cx, |messages, cx| {
        messages.show_error("Failure.", cx);
        messages.show_success("auto-save", "Saved.", cx);
    });
    cx.run_until_parked();

    assert!(is_main_view_focused(handle, &view, cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(!window.has_active_dialog(cx));
    })
    .unwrap();
}

// Success messages

#[lz_ui::test]
async fn success_message_disappears_after_2_seconds(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);

    let id = messages.update(cx, |messages, cx| {
        messages.show_success("auto-save", "Saved.", cx)
    });
    cx.executor().advance_clock(Duration::from_millis(1900));
    cx.run_until_parked();
    assert_eq!(
        shown(&messages, cx),
        [(success("auto-save"), "Saved.".into())]
    );
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(id.element_id()).visible());
    })
    .unwrap();

    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(shown(&messages, cx).is_empty());
}

#[lz_ui::test]
async fn new_success_message_replaces_one_of_the_same_kind(cx: &mut TestAppContext) {
    let (_, view) = open(cx, SMALL).await;
    let messages = messages(&view, cx);

    messages.update(cx, |messages, cx| {
        messages.show_success("auto-save", "Saved at 20:00.", cx);
        messages.show_success("dsp-check", "All DSPs reachable.", cx);
    });
    cx.executor().advance_clock(Duration::from_millis(1500));
    messages.update(cx, |messages, cx| {
        messages.show_success("auto-save", "Saved at 20:01.", cx)
    });
    assert_eq!(
        shown(&messages, cx),
        [
            (success("dsp-check"), "All DSPs reachable.".into()),
            (success("auto-save"), "Saved at 20:01.".into()),
        ]
    );

    // The replaced message's timer does not close its replacement.
    cx.executor().advance_clock(Duration::from_millis(1000));
    cx.run_until_parked();
    assert_eq!(
        shown(&messages, cx),
        [(success("auto-save"), "Saved at 20:01.".into())]
    );
}
