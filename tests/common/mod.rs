//! Shared setup for UI integration tests.

#![allow(dead_code)] // Each test crate uses a different part.

use lz_ui::component::GlobalState;
use lz_ui::{
    Action, AnyWindowHandle, App, AppContext as _, Bounds, Entity, OwnedMenuItem, Pixels, Size,
    TestAppContext, WindowBounds, WindowOptions, px,
};

use lasergraph_show_control::ui::{self, MainWindow};

pub const SMALL: Size<Pixels> = Size {
    width: px(640.),
    height: px(480.),
};

pub const LARGE: Size<Pixels> = Size {
    width: px(1920.),
    height: px(1080.),
};

/// Opens the main window at `window_size`, initialized like the application.
pub async fn open(
    cx: &mut TestAppContext,
    window_size: Size<Pixels>,
) -> (AnyWindowHandle, Entity<MainWindow>) {
    cx.update(|cx| {
        lz_ui::init(cx);
        ui::init(cx);
    });
    let (handle, view) = cx
        .update(|cx| {
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    window_size,
                ))),
                ..ui::main_window_options(cx)
            };
            lz_ui::open_window(options, cx, |window, cx| {
                cx.new(|cx| MainWindow::new(window, cx))
            })
        })
        .await
        .expect("open the main window");
    (handle, view)
}

/// `(name, checked, disabled)` of a menu entry.
pub type Entry = (String, bool, bool);

/// The entries of every menu, by menu name.
pub fn menu_entries(cx: &App) -> Vec<(String, Vec<Entry>)> {
    GlobalState::global(cx)
        .app_menus()
        .iter()
        .map(|menu| {
            let entries = menu
                .items
                .iter()
                .filter_map(|item| match item {
                    OwnedMenuItem::Action {
                        name,
                        checked,
                        disabled,
                        ..
                    } => Some((name.to_string(), *checked, *disabled)),
                    _ => None,
                })
                .collect();
            (menu.name.to_string(), entries)
        })
        .collect()
}

pub fn menu_entry(cx: &App, menu: &str, entry: &str) -> (bool, bool) {
    menu_entries(cx)
        .into_iter()
        .find(|(name, _)| name == menu)
        .and_then(|(_, entries)| entries.into_iter().find(|(name, _, _)| name == entry))
        .map(|(_, checked, disabled)| (checked, disabled))
        .unwrap_or_else(|| panic!("menu entry {menu} → {entry}"))
}

/// The action of a menu entry, as dispatched when the entry is clicked.
pub fn menu_action(cx: &App, menu: &str, entry: &str) -> Box<dyn Action> {
    GlobalState::global(cx)
        .app_menus()
        .iter()
        .filter(|candidate| candidate.name.as_ref() == menu)
        .flat_map(|menu| menu.items.iter())
        .find_map(|item| match item {
            OwnedMenuItem::Action { name, action, .. } if name == entry => {
                Some(action.boxed_clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("menu entry {menu} → {entry}"))
}
