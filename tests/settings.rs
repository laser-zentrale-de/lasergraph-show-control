//! UI integration tests for the settings dialog: the show name (E4 F1 S7),
//! the DSPs (E2 F1 S1), and the groups (E2 F1 S2).

extern crate lz_ui as gpui;

mod common;

use std::net::TcpListener;

use lz_ui::component::WindowExt as _;
use lz_ui::test::{TestQueryExt as _, TestWindowExt as _};
use lz_ui::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, VisualTestContext};

use lasergraph_show_control::model::{CommandButton, Dsp, DspGroup, DspStatus, Show};
use lasergraph_show_control::ui::MainWindow;

use common::{LARGE, SMALL, menu_action, menu_entry, open};

const SHOW_TAB: usize = 0;
const DSPS_TAB: usize = 1;
const GROUPS_TAB: usize = 2;

fn example() -> Show {
    let mut show = Show::default();
    show.dsps = vec![
        Dsp::new("Stage Left", "192.168.1.100"),
        Dsp::new("Stage Right", "192.168.1.101"),
    ];
    let mut stage = DspGroup::new("Stage");
    stage.dsps = vec!["Stage Left".into(), "Stage Right".into()];
    show.groups = vec![stage, DspGroup::new("Spare")];
    let mut intro = CommandButton::new("Intro", vec!["root".into()], "#03a9f4");
    intro.group = "Stage".into();
    show.buttons = vec![intro];
    show
}

/// Opens the main window with `show` and the settings dialog on `tab`.
async fn settings(
    cx: &mut TestAppContext,
    show: Show,
    tab: usize,
) -> (AnyWindowHandle, Entity<MainWindow>) {
    let (handle, view) = open(cx, SMALL).await;
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| view.set_show(show, window, cx));
        window.press("secondary-,", cx);
    })
    .unwrap();
    cx.run_until_parked();
    if tab != SHOW_TAB {
        act(handle, cx, |window, cx| {
            window.within("settings-tabs").click(tab, cx)
        });
    }
    (handle, view)
}

/// Runs `f` on a freshly rendered frame and lets the app settle.
fn act(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut lz_ui::Window, &mut lz_ui::App),
) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        f(window, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn read<R>(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut lz_ui::Window, &mut lz_ui::App) -> R,
) -> R {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        f(window, cx)
    })
    .unwrap()
}

/// Replaces the text of the input `id` with `text`.
fn fill(handle: AnyWindowHandle, cx: &mut TestAppContext, id: &'static str, text: &str) {
    act(handle, cx, |window, cx| {
        window.within("settings").click(id, cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        window.input(text, cx);
    });
}

/// Clicks the element at `path` inside the settings view.
fn click(handle: AnyWindowHandle, cx: &mut TestAppContext, path: &[&'static str]) {
    act(handle, cx, |window, cx| {
        let mut settings = window.within("settings");
        match *path {
            [id] => settings.click(id, cx),
            [a, id] => settings.within(a).click(id, cx),
            [a, b, id] => settings.within(a).within(b).click(id, cx),
            _ => panic!("path too deep"),
        }
    });
}

fn show(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Show {
    view.read_with(cx, |view, _| view.show().clone())
}

fn has_label(handle: AnyWindowHandle, cx: &mut TestAppContext, label: &str) -> bool {
    read(handle, cx, |window, _| {
        !window.find_all_by_label(label).is_empty()
            || lz_ui::base::test_support::texts(window)
                .iter()
                .any(|text| text.text() == label)
    })
}

fn is_dialog_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    read(handle, cx, |window, cx| window.has_active_dialog(cx))
}

// Opening and closing

#[lz_ui::test]
async fn settings_entry_and_shortcut_open_the_dialog(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;
    cx.update(|cx| assert_eq!(menu_entry(cx, "Show", "Settings…"), (false, false)));

    let action = cx.update(|cx| menu_action(cx, "Show", "Settings…"));
    act(handle, cx, |window, cx| window.dispatch_action(action, cx));
    assert!(is_dialog_open(handle, cx));
    act(handle, cx, |window, cx| window.press("escape", cx));
    assert!(!is_dialog_open(handle, cx));

    act(handle, cx, |window, cx| window.press("secondary-,", cx));
    assert!(is_dialog_open(handle, cx));
}

#[lz_ui::test]
async fn dialog_shows_the_tabs_show_dsps_and_groups(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), SHOW_TAB).await;

    read(handle, cx, |window, _| {
        let mut tabs = window.within("settings-tabs");
        for (ix, label) in ["Show", "DSPs", "Groups"].into_iter().enumerate() {
            assert_eq!(tabs.find(ix).label(), Some(label));
        }
        let _ = &mut tabs;
    });
}

#[lz_ui::test]
async fn close_button_closes_the_dialog(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), SHOW_TAB).await;

    act(handle, cx, |window, cx| {
        window.within("dialog").click("close", cx)
    });

    assert!(!is_dialog_open(handle, cx));
}

#[lz_ui::test]
async fn closing_the_dialog_checks_every_dsp(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut dsp = Dsp::new("Closed", "127.0.0.1");
    dsp.port = closed.local_addr().unwrap().port();
    drop(closed);
    let mut show = Show::default();
    show.dsps = vec![dsp];
    let (handle, view) = settings(cx, show, SHOW_TAB).await;
    let status = |cx: &mut TestAppContext| {
        view.read_with(cx, |view, cx| view.dsp_statuses().read(cx).status("Closed"))
    };
    assert_eq!(status(cx), DspStatus::Unknown);

    act(handle, cx, |window, cx| {
        window.within("dialog").click("close", cx)
    });

    assert_ne!(status(cx), DspStatus::Unknown);
}

// Show (E4 F1 S7)

#[lz_ui::test]
async fn show_tab_shows_the_current_name(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), SHOW_TAB).await;

    read(handle, cx, |window, _| {
        let input = window.within("settings").find("show-name-input");
        assert!(input.visible());
        assert_eq!(input.value(), Some("Untitled Show"));
    });
}

#[lz_ui::test]
async fn valid_name_is_shown_in_header_and_title(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), SHOW_TAB).await;

    fill(handle, cx, "show-name-input", "Summer Show");

    assert_eq!(show(&view, cx).name, "Summer Show");
    read(handle, cx, |window, _| {
        assert_eq!(window.find("show-name").label(), Some("Summer Show"));
    });
    let title = VisualTestContext::from_window(handle, cx).window_title();
    assert!(title.is_some_and(|title| title.starts_with("Summer Show")));
}

#[lz_ui::test]
async fn empty_or_long_name_shows_a_problem_and_is_not_used(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), SHOW_TAB).await;

    fill(handle, cx, "show-name-input", "");
    assert!(has_label(handle, cx, "Name is required."));
    assert_eq!(show(&view, cx).name, "Untitled Show");

    fill(handle, cx, "show-name-input", &"x".repeat(81));
    assert!(has_label(
        handle,
        cx,
        "Name can have at most 80 characters."
    ));
    assert_eq!(show(&view, cx).name, "Untitled Show");

    fill(handle, cx, "show-name-input", &"x".repeat(80));
    assert!(!has_label(
        handle,
        cx,
        "Name can have at most 80 characters."
    ));
    assert_eq!(show(&view, cx).name, "x".repeat(80));
}

// Grid size (E3 F1 S1)

#[lz_ui::test]
async fn show_tab_shows_the_grid_size(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), SHOW_TAB).await;

    read(handle, cx, |window, _| {
        let settings = window.within("settings");
        assert_eq!(settings.find("grid-columns").value(), Some("4"));
        assert_eq!(settings.find("grid-rows").value(), Some("4"));
    });
}

#[lz_ui::test]
async fn columns_and_rows_accept_1_to_12(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), SHOW_TAB).await;

    fill(handle, cx, "grid-columns", "12");
    fill(handle, cx, "grid-rows", "1");
    assert_eq!(
        (show(&view, cx).grid.columns, show(&view, cx).grid.rows),
        (12, 1)
    );

    for value in ["0", "13", "x"] {
        fill(handle, cx, "grid-columns", value);
        fill(handle, cx, "grid-rows", value);
        assert!(has_label(
            handle,
            cx,
            "Columns must be a number from 1 to 12."
        ));
        assert!(has_label(handle, cx, "Rows must be a number from 1 to 12."));
        assert_eq!(
            (show(&view, cx).grid.columns, show(&view, cx).grid.rows),
            (12, 1)
        );
    }
}

// DSPs (E2 F1 S1)

#[lz_ui::test]
async fn dsps_tab_lists_every_dsp(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), DSPS_TAB).await;

    read(handle, cx, |window, _| {
        let mut settings = window.within("settings");
        let mut list = settings.within("dsp-list");
        let mut row = list.within("dsp-Stage Left");
        assert_eq!(row.find("name").label(), Some("Stage Left"));
        assert_eq!(row.find("detail").label(), Some("192.168.1.100:8210"));
        let _ = &mut row;
        assert!(list.try_find("dsp-Stage Right").is_some());
    });
}

#[lz_ui::test]
async fn add_creates_a_dsp_with_port_8210(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), DSPS_TAB).await;

    click(handle, cx, &["add"]);
    let port = read(handle, cx, |window, _| {
        window
            .within("settings")
            .find("dsp-port")
            .value()
            .map(str::to_string)
    });
    assert_eq!(port.as_deref(), Some("8210"));
    fill(handle, cx, "dsp-name", "Back");
    fill(handle, cx, "dsp-ip-address", "10.0.0.3");
    click(handle, cx, &["dsp-form", "save"]);

    assert_eq!(show(&view, cx).dsps[2], Dsp::new("Back", "10.0.0.3"));
    assert!(has_label(handle, cx, "10.0.0.3:8210"));
}

#[lz_ui::test]
async fn invalid_fields_show_problems_and_are_not_saved(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), DSPS_TAB).await;

    click(handle, cx, &["add"]);
    fill(handle, cx, "dsp-name", "stage left");
    fill(handle, cx, "dsp-ip-address", "dsp.local");
    fill(handle, cx, "dsp-port", "0");
    click(handle, cx, &["dsp-form", "save"]);

    assert!(has_label(handle, cx, "Another DSP already has this name."));
    assert!(has_label(
        handle,
        cx,
        "Enter an IPv4 address, e.g. 192.168.1.100."
    ));
    assert!(has_label(handle, cx, "Port must be between 1 and 65535."));
    assert_eq!(show(&view, cx).dsps.len(), 2);

    fill(handle, cx, "dsp-name", "All");
    fill(handle, cx, "dsp-ip-address", "");
    fill(handle, cx, "dsp-port", "");
    click(handle, cx, &["dsp-form", "save"]);
    assert!(has_label(handle, cx, "The name \"All\" is reserved."));
    assert!(has_label(handle, cx, "IP address is required."));
    assert!(has_label(handle, cx, "Port is required."));

    fill(handle, cx, "dsp-name", "");
    click(handle, cx, &["dsp-form", "save"]);
    assert!(has_label(handle, cx, "Name is required."));
    assert_eq!(show(&view, cx).dsps.len(), 2);
}

#[lz_ui::test]
async fn renaming_a_dsp_updates_its_groups(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), DSPS_TAB).await;

    click(handle, cx, &["dsp-list", "dsp-Stage Left", "edit"]);
    fill(handle, cx, "dsp-name", "Front");
    act(handle, cx, |window, cx| window.press("enter", cx));

    assert!(is_dialog_open(handle, cx), "enter keeps the settings open");
    let show = show(&view, cx);
    assert_eq!(show.dsps[0].name, "Front");
    assert_eq!(show.groups[0].dsps, ["Front", "Stage Right"]);
}

#[lz_ui::test]
async fn delete_removes_a_dsp_after_confirmation(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), DSPS_TAB).await;

    click(handle, cx, &["dsp-list", "dsp-Stage Left", "delete"]);
    assert_eq!(show(&view, cx).dsps.len(), 2, "asks first");
    act(handle, cx, |window, cx| window.click("cancel", cx));
    assert_eq!(show(&view, cx).dsps.len(), 2);

    click(handle, cx, &["dsp-list", "dsp-Stage Left", "delete"]);
    act(handle, cx, |window, cx| window.click("ok", cx));

    let show = show(&view, cx);
    assert_eq!(show.dsps.len(), 1);
    assert_eq!(show.groups[0].dsps, ["Stage Right"]);
    assert!(is_dialog_open(handle, cx), "the settings stay open");
}

// Groups (E2 F1 S2)

#[lz_ui::test]
async fn groups_tab_lists_all_first_with_every_dsp(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), GROUPS_TAB).await;

    read(handle, cx, |window, _| {
        let mut settings = window.within("settings");
        let mut list = settings.within("group-list");
        let rows = list.elements();
        let first = rows
            .iter()
            .find(|element| element.label() == Some("All"))
            .expect("All");
        let stage = rows
            .iter()
            .find(|element| element.label() == Some("Stage"))
            .expect("Stage");
        assert!(first.bounds().origin.y < stage.bounds().origin.y);
        let mut all = list.within("group-All");
        assert_eq!(all.find("detail").label(), Some("Stage Left, Stage Right"));
        assert!(all.try_find("edit").is_none(), "All cannot be renamed");
        assert!(all.try_find("delete").is_none(), "All cannot be deleted");
        let _ = &mut all;
        let spare = list.within("group-Spare");
        assert_eq!(spare.find("detail").label(), Some("No DSPs"));
    });
}

#[lz_ui::test]
async fn add_creates_a_group_with_chosen_dsps(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), GROUPS_TAB).await;

    click(handle, cx, &["add"]);
    fill(handle, cx, "group-name", "Right");
    click(handle, cx, &["group-form", "member-Stage Right"]);
    click(handle, cx, &["group-form", "save"]);

    let group = show(&view, cx).groups[2].clone();
    assert_eq!(group.name, "Right");
    assert_eq!(group.dsps, ["Stage Right"]);
}

#[lz_ui::test]
async fn group_name_problems_are_shown_and_not_saved(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), GROUPS_TAB).await;

    click(handle, cx, &["add"]);
    for (name, problem) in [
        ("", "Name is required."),
        (&"x".repeat(41), "Name can have at most 40 characters."),
        ("all", "The name \"All\" is reserved."),
        ("STAGE", "Another group already has this name."),
    ] {
        fill(handle, cx, "group-name", name);
        click(handle, cx, &["group-form", "save"]);
        assert!(has_label(handle, cx, problem), "{name}");
    }
    assert_eq!(show(&view, cx).groups.len(), 2);
}

#[lz_ui::test]
async fn editing_a_group_renames_it_and_changes_its_dsps(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), GROUPS_TAB).await;

    click(handle, cx, &["group-list", "group-Stage", "edit"]);
    fill(handle, cx, "group-name", "Front");
    click(handle, cx, &["group-form", "member-Stage Left"]);
    click(handle, cx, &["group-form", "member-Stage Right"]);
    click(handle, cx, &["group-form", "save"]);

    let show = show(&view, cx);
    assert_eq!(show.groups[0].name, "Front");
    assert!(show.groups[0].dsps.is_empty(), "a group may have no DSPs");
    assert_eq!(show.buttons[0].group, "Front");
}

#[lz_ui::test]
async fn delete_is_disabled_for_a_used_group_and_names_its_buttons(cx: &mut TestAppContext) {
    let (handle, _) = settings(cx, example(), GROUPS_TAB).await;

    read(handle, cx, |window, _| {
        let mut settings = window.within("settings");
        let mut list = settings.within("group-list");
        assert_eq!(
            list.within("group-Stage").find("delete").disabled(),
            Some(true)
        );
        assert_eq!(list.find("used-by").label(), Some("Used by Intro"));
        assert_eq!(list.within("group-Spare").find("delete").disabled(), None);
    });
}

#[lz_ui::test]
async fn delete_removes_an_unused_group_after_confirmation(cx: &mut TestAppContext) {
    let (handle, view) = settings(cx, example(), GROUPS_TAB).await;

    click(handle, cx, &["group-list", "group-Spare", "delete"]);
    assert_eq!(show(&view, cx).groups.len(), 2, "asks first");
    act(handle, cx, |window, cx| window.click("ok", cx));

    let names: Vec<_> = show(&view, cx).groups.into_iter().map(|g| g.name).collect();
    assert_eq!(names, ["Stage"]);
}

// Window size

#[lz_ui::test]
async fn dialog_fits_the_window_at_both_sizes(cx: &mut TestAppContext) {
    for size in [SMALL, LARGE] {
        let (handle, view) = open(cx, size).await;
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.set_show(example(), window, cx));
            window.press("secondary-,", cx);
        })
        .unwrap();
        cx.run_until_parked();
        for tab in [SHOW_TAB, DSPS_TAB, GROUPS_TAB] {
            act(handle, cx, |window, cx| {
                window.within("settings-tabs").click(tab, cx)
            });
            read(handle, cx, |window, _| {
                let viewport = window.viewport_size();
                let bounds = window.find("settings").bounds();
                assert!(bounds.origin.x >= lz_ui::px(0.));
                assert!(
                    bounds.origin.x + bounds.size.width <= viewport.width,
                    "{size:?}"
                );
                let add = window.within("settings").try_find("add");
                if tab != SHOW_TAB {
                    assert!(add.is_some_and(|add| add.visible()), "{size:?} {tab}");
                }
            });
        }
    }
}
