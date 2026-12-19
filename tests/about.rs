//! UI integration tests for the About dialog (E1 F3 S1).

extern crate lz_ui as gpui;

mod common;

use lz_ui::component::WindowExt as _;
use lz_ui::test::TestWindowExt as _;
use lz_ui::{AnyWindowHandle, AppContext as _, Entity, Focusable as _, TestAppContext};

use lasergraph_show_control::ui::{
    LICENSE, LICENSE_URL, MainWindow, SOURCE_URL, VERSION, WEBSITE_URL,
};

use common::{SMALL, menu_action, menu_entry, open};

const ABOUT: &str = "About Lasergraph Show-Control";

/// Opens the About dialog through its menu entry.
async fn open_about(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<MainWindow>) {
    let (handle, view) = open(cx, SMALL).await;
    let action = cx.update(|cx| menu_action(cx, "Help", ABOUT));
    cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
        .unwrap();
    cx.run_until_parked();
    (handle, view)
}

fn is_dialog_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.has_active_dialog(cx)
    })
    .unwrap()
}

const LINKS: [(&str, &str); 3] = [
    ("about-website", WEBSITE_URL),
    ("about-source", SOURCE_URL),
    ("about-license", LICENSE_URL),
];

// Menu

#[lz_ui::test]
async fn help_menu_shows_the_about_entry(cx: &mut TestAppContext) {
    open(cx, SMALL).await;

    cx.update(|cx| assert_eq!(menu_entry(cx, "Help", ABOUT), (false, false)));
}

#[lz_ui::test]
async fn about_entry_is_enabled_in_edit_mode(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| window.press("secondary-e", cx))
        .unwrap();
    cx.update(|cx| assert_eq!(menu_entry(cx, "Help", ABOUT), (false, false)));
}

#[lz_ui::test]
async fn about_entry_opens_the_about_dialog(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;
    assert!(!is_dialog_open(handle, cx));

    let action = cx.update(|cx| menu_action(cx, "Help", ABOUT));
    cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
        .unwrap();
    cx.run_until_parked();

    assert!(is_dialog_open(handle, cx));
}

#[lz_ui::test]
async fn about_dialog_opened_from_the_menu_bar_has_keyboard_focus(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    // Help is the fourth menu; About is its only entry.
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window
            .within("app-menu-bar")
            .within(3usize)
            .click("menu", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window
            .within("popup-menu")
            .within("items")
            .click(0usize, cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(is_dialog_open(handle, cx));

    // `escape` reaches the dialog only if the dialog has the focus.
    cx.update_window(handle, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();
    assert!(!is_dialog_open(handle, cx));
    let focused = cx
        .update_window(handle, |_, window, cx| {
            view.read(cx).focus_handle(cx).is_focused(window)
        })
        .unwrap();
    assert!(focused);
}

// Content

#[lz_ui::test]
async fn about_dialog_shows_logo_name_version_and_copyright(cx: &mut TestAppContext) {
    let (handle, _) = open_about(cx).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("about-logo").visible());
        assert_eq!(
            window.find("about-name").label(),
            Some("Lasergraph Show-Control")
        );
        let version = format!("Version {VERSION}");
        assert_eq!(window.find("about-version").label(), Some(version.as_str()));
        assert_eq!(VERSION.split('.').count(), 3);
        let copyright = window.find("about-copyright");
        assert!(copyright.visible());
        assert!(copyright.label().is_some_and(|text| text.starts_with('©')));
    })
    .unwrap();
}

#[lz_ui::test]
async fn links_open_website_source_code_and_license(cx: &mut TestAppContext) {
    let (handle, _) = open_about(cx).await;
    assert_eq!(LICENSE, "GPL-3.0-or-later");

    for (id, url) in LINKS {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some(url), "{id}");
    }
    assert_eq!(WEBSITE_URL, "https://laser-zentrale.de");
    assert_eq!(
        SOURCE_URL,
        "https://github.com/laser-zentrale-de/lasergraph-show-control"
    );
    assert!(LICENSE_URL.starts_with(SOURCE_URL) && LICENSE_URL.ends_with("/LICENSE"));
}

// Keyboard and closing

#[lz_ui::test]
async fn links_are_reachable_with_tab_and_open_with_enter(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    // Reach each focus stop of a freshly opened dialog with `tab`, then press
    // `enter`; every link must be reached and opened this way.
    let mut opened = Vec::new();
    for tabs in 0..6 {
        let action = cx.update(|cx| menu_action(cx, "Help", ABOUT));
        cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
            .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            for _ in 0..tabs {
                window.press("tab", cx);
            }
            window.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        opened.extend(cx.opened_url());
        if is_dialog_open(handle, cx) {
            cx.update_window(handle, |_, window, cx| window.press("escape", cx))
                .unwrap();
            cx.run_until_parked();
        }
    }
    for (id, url) in LINKS {
        assert!(
            opened.iter().any(|opened| opened == url),
            "{id}: {opened:?}"
        );
    }
}

#[lz_ui::test]
async fn escape_closes_the_dialog_and_returns_focus(cx: &mut TestAppContext) {
    let (handle, view) = open_about(cx).await;
    assert!(is_dialog_open(handle, cx));

    cx.update_window(handle, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();

    assert!(!is_dialog_open(handle, cx));
    let focused = cx
        .update_window(handle, |_, window, cx| {
            view.read(cx).focus_handle(cx).is_focused(window)
        })
        .unwrap();
    assert!(focused);
}

#[lz_ui::test]
async fn close_button_closes_the_dialog_and_returns_focus(cx: &mut TestAppContext) {
    let (handle, view) = open_about(cx).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.within("dialog").click("close", cx);
    })
    .unwrap();
    cx.run_until_parked();

    assert!(!is_dialog_open(handle, cx));
    let focused = cx
        .update_window(handle, |_, window, cx| {
            view.read(cx).focus_handle(cx).is_focused(window)
        })
        .unwrap();
    assert!(focused);
}
