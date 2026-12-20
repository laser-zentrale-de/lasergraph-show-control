//! UI integration tests for the main window (E1 F1 S1) and the operating
//! mode (E1 F2 S1).

extern crate lz_ui as gpui;

mod common;

use lz_ui::test::TestWindowExt as _;
use lz_ui::{AppContext as _, Bounds, Pixels, TestAppContext, VisualTestContext, px};

use lasergraph_show_control::model::{Settings, ThemePreference};
use lasergraph_show_control::ui::{
    MIN_WINDOW_SIZE, MainWindow, UseAutoTheme, UseDarkTheme, UseLightTheme, main_window_options,
};
use lz_ui::component::ActiveTheme as _;

use common::{LARGE, SMALL, menu_action, menu_entries, menu_entry, open};

fn window_bounds(size: lz_ui::Size<Pixels>) -> Bounds<Pixels> {
    Bounds::new(Default::default(), size)
}

fn is_edit_mode(view: &lz_ui::Entity<MainWindow>, cx: &mut TestAppContext) -> bool {
    view.read_with(cx, |view, _| view.is_edit_mode())
}

// E1 F1 S1 — Window Layout

#[lz_ui::test]
async fn shows_the_menu_bar_header_and_button_grid(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, LARGE).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let menu_bar = window.find("menu-bar");
        let header = window.find("header");
        let grid = window.find("button-grid");

        assert!(menu_bar.visible());
        assert!(header.visible());
        assert!(grid.visible());
        assert!(header.bounds().top() >= menu_bar.bounds().bottom());
        assert!(grid.bounds().top() >= header.bounds().bottom());
    })
    .unwrap();
}

#[lz_ui::test]
async fn menu_bar_shows_file_edit_view_show_and_help(cx: &mut TestAppContext) {
    open(cx, SMALL).await;

    cx.update(|cx| {
        let names: Vec<_> = menu_entries(cx).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["File", "Edit", "View", "Show", "Help"]);
    });
}

#[lz_ui::test]
async fn menus_show_their_entries_and_disable_edit_entries_in_play_mode(cx: &mut TestAppContext) {
    open(cx, SMALL).await;

    cx.update(|cx| {
        let entries = menu_entries(cx);
        let expected = [
            (
                "File",
                vec!["New", "Open…", "Save", "Save As…", "Auto-Save", "Quit"],
            ),
            ("Edit", vec!["Edit Mode", "Add Button", "Grid Size…"]),
            // Only the `Theme` submenu (E1 F4 S1).
            ("View", vec![]),
            ("Show", vec!["Settings…"]),
            ("Help", vec!["About Lasergraph Show-Control"]),
        ];
        for ((menu, items), (expected_menu, expected_items)) in entries.iter().zip(expected) {
            assert_eq!(menu, expected_menu);
            let names: Vec<_> = items.iter().map(|(name, _, _)| name.as_str()).collect();
            assert_eq!(names, expected_items);
            // In play mode; `Grid Size…` is enabled in edit mode (E3 F1 S1).
            for (name, _, disabled) in items {
                let enabled = [
                    "New",
                    "Open…",
                    "Save",
                    "Save As…",
                    "Auto-Save",
                    "Quit",
                    "Edit Mode",
                    "Settings…",
                    "About Lasergraph Show-Control",
                ];
                assert_eq!(
                    *disabled,
                    !enabled.contains(&name.as_str()),
                    "{menu} → {name}"
                );
            }
        }
    });
}

#[lz_ui::test]
async fn header_shows_the_show_name(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let show_name = window.find("show-name");
        assert!(show_name.visible());
        assert_eq!(show_name.label(), Some("Untitled Show"));
    })
    .unwrap();
}

#[lz_ui::test]
async fn window_title_shows_the_show_name(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    let title = VisualTestContext::from_window(handle, cx).window_title();
    assert!(title.is_some_and(|title| title.starts_with("Untitled")));
}

#[lz_ui::test]
async fn button_grid_fills_the_space_below_the_header(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let header = window.find("header").bounds();
        let grid = window.find("button-grid").bounds();
        let inset = grid.top() - header.bottom();

        assert!(inset >= px(0.));
        // The same inset on every side: the grid takes all remaining space.
        assert_eq!(grid.left(), inset);
        assert_eq!(SMALL.width - grid.right(), inset);
        assert_eq!(SMALL.height - grid.bottom(), inset);
    })
    .unwrap();
}

#[lz_ui::test]
async fn window_cannot_be_smaller_than_640_by_480(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let options = main_window_options(cx);
        assert_eq!(options.window_min_size, Some(MIN_WINDOW_SIZE));
        assert_eq!(MIN_WINDOW_SIZE, SMALL);
    });
}

#[lz_ui::test]
async fn at_640_by_480_menu_bar_header_and_grid_are_fully_visible(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let bounds = window_bounds(SMALL);
        for id in [
            "menu-bar",
            "header",
            "show-name",
            "edit-mode",
            "dsp-status",
            "button-grid",
        ] {
            let element = window.find(id);
            assert!(element.visible(), "{id} is visible");
            let element = element.bounds();
            assert!(
                bounds.contains(&element.origin)
                    && bounds.contains(&element.bottom_right().map(|v| v - px(1.))),
                "{id} lies inside the window: {element:?}"
            );
        }
    })
    .unwrap();
}

#[lz_ui::test]
async fn at_1920_by_1080_the_button_grid_uses_the_full_width(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, LARGE).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let grid = window.find("button-grid").bounds();
        let inset = grid.left();
        assert!(inset <= px(16.));
        assert_eq!(LARGE.width - grid.right(), inset);
    })
    .unwrap();
}

#[lz_ui::test]
async fn resizing_does_not_clip_or_overlap_the_header(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, LARGE).await;

    for width in [1920., 1280., 800., 640.] {
        let window_size = lz_ui::size(px(width), px(480.));
        cx.simulate_window_resize(handle, window_size);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let header = window.find("header").bounds();
            let show_name = window.find("show-name").bounds();
            let switch = window.find("edit-mode").bounds();
            let status = window.find("dsp-status").bounds();

            assert!(show_name.right() <= switch.left(), "at {width}");
            assert!(switch.right() <= status.left(), "at {width}");
            assert!(status.right() <= header.right(), "at {width}");
            assert!(header.right() <= window_size.width, "at {width}");
            for element in [show_name, switch, status] {
                assert!(element.top() >= header.top() && element.bottom() <= header.bottom());
            }
        })
        .unwrap();
    }
}

#[lz_ui::test]
async fn dsp_status_keeps_its_place_in_the_header_when_resized(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, LARGE).await;

    let mut places = Vec::new();
    for window_size in [LARGE, SMALL] {
        cx.simulate_window_resize(handle, window_size);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let status = window.find("dsp-status").bounds();
            places.push((
                window_size.width - status.right(),
                status.top(),
                status.size,
            ));
        })
        .unwrap();
    }
    assert_eq!(places[0], places[1]);
}

// E1 F2 S1 — Edit and Play Mode

#[lz_ui::test]
async fn starts_in_play_mode_with_the_mode_switch_off(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    assert!(!is_edit_mode(&view, cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let switch = window.find("edit-mode");
        assert!(switch.visible());
        assert_eq!(switch.label(), Some("Edit Mode"));
        assert_eq!(switch.checked(), Some(false));
    })
    .unwrap();
}

#[lz_ui::test]
async fn mode_switch_turns_edit_mode_on_and_off(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| window.click("edit-mode", cx))
        .unwrap();
    assert!(is_edit_mode(&view, cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("edit-mode").checked(), Some(true));
        window.click("edit-mode", cx);
    })
    .unwrap();
    assert!(!is_edit_mode(&view, cx));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("edit-mode").checked(), Some(false));
    })
    .unwrap();
}

#[lz_ui::test]
async fn edit_mode_menu_entry_toggles_the_mode(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    for expected in [true, false] {
        // The menu entry dispatches its action like a click on it.
        let action = cx.update(|cx| menu_action(cx, "Edit", "Edit Mode"));
        cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
            .unwrap();
        cx.run_until_parked();
        assert_eq!(is_edit_mode(&view, cx), expected);
    }
}

#[lz_ui::test]
async fn edit_mode_menu_entry_is_checked_in_edit_mode(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update(|cx| assert_eq!(menu_entry(cx, "Edit", "Edit Mode"), (false, false)));
    cx.update_window(handle, |_, window, cx| window.click("edit-mode", cx))
        .unwrap();
    cx.update(|cx| assert_eq!(menu_entry(cx, "Edit", "Edit Mode"), (true, false)));
}

#[lz_ui::test]
async fn secondary_e_toggles_the_mode(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    for expected in [true, false] {
        cx.update_window(handle, |_, window, cx| window.press("secondary-e", cx))
            .unwrap();
        assert_eq!(is_edit_mode(&view, cx), expected);
    }
}

#[lz_ui::test]
async fn add_button_is_disabled_in_play_mode(cx: &mut TestAppContext) {
    open(cx, SMALL).await;

    cx.update(|cx| assert_eq!(menu_entry(cx, "Edit", "Add Button"), (false, true)));
}

#[lz_ui::test]
async fn switching_the_mode_does_not_move_the_button_grid(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, SMALL).await;

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let play = window.find("button-grid").bounds();
        window.press("secondary-e", cx);
        let edit = window.find("button-grid").bounds();
        assert_eq!(play, edit);
    })
    .unwrap();
}

// E1 F4 S1 — Theme

fn theme_entries(cx: &lz_ui::App) -> Vec<(String, bool)> {
    let menus = lz_ui::component::GlobalState::global(cx).app_menus();
    let view = menus.iter().find(|menu| menu.name == "View").unwrap();
    let [lz_ui::OwnedMenuItem::Submenu(theme)] = &view.items[..] else {
        panic!("View contains only the Theme submenu");
    };
    assert_eq!(theme.name.as_ref(), "Theme");
    theme
        .items
        .iter()
        .filter_map(|item| match item {
            lz_ui::OwnedMenuItem::Action { name, checked, .. } => {
                Some((name.to_string(), *checked))
            }
            _ => None,
        })
        .collect()
}

#[lz_ui::test]
async fn theme_is_dark_by_default(cx: &mut TestAppContext) {
    let (_, view) = open(cx, SMALL).await;

    assert_eq!(
        view.read_with(cx, |view, _| view.theme_preference()),
        ThemePreference::Dark
    );
    cx.update(|cx| {
        assert!(cx.theme().is_dark());
        assert_eq!(
            theme_entries(cx),
            [
                ("Auto".into(), false),
                ("Dark".into(), true),
                ("Light".into(), false)
            ]
        );
    });
}

#[lz_ui::test]
async fn theme_entries_switch_the_theme(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;

    // The test window's system appearance is light.
    for (action, expected, dark) in [
        (
            Box::new(UseLightTheme) as Box<dyn lz_ui::Action>,
            ThemePreference::Light,
            false,
        ),
        (Box::new(UseDarkTheme), ThemePreference::Dark, true),
        (Box::new(UseAutoTheme), ThemePreference::Auto, false),
    ] {
        cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
            .unwrap();
        cx.run_until_parked();

        assert_eq!(
            view.read_with(cx, |view, _| view.theme_preference()),
            expected
        );
        cx.update(|cx| {
            assert_eq!(cx.theme().is_dark(), dark, "{expected:?}");
            let checked: Vec<_> = theme_entries(cx)
                .into_iter()
                .filter(|(_, checked)| *checked)
                .map(|(name, _)| name)
                .collect();
            assert_eq!(checked, [format!("{expected:?}")]);
        });
    }
}

#[lz_ui::test]
async fn chosen_theme_is_saved_in_the_settings(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    cx.update(|cx| {
        lz_ui::init(cx);
        lasergraph_show_control::ui::init(cx);
    });
    let settings_path = path.clone();
    let (handle, _) = cx
        .update(|cx| {
            lz_ui::open_window(main_window_options(cx), cx, move |window, cx| {
                cx.new(|cx| {
                    MainWindow::with_settings(Settings::default(), Some(settings_path), window, cx)
                })
            })
        })
        .await
        .unwrap();

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(UseLightTheme), cx)
    })
    .unwrap();
    cx.run_until_parked();

    assert_eq!(Settings::load(&path).unwrap().theme, ThemePreference::Light);
}
