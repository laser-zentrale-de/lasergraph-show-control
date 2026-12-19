//! Application menus and keyboard shortcuts (`specs/E1-App_Shell/ViewStructure.md`).
//!
//! Entries whose stories are not implemented yet are visible but disabled.

use lz_ui::component::GlobalState;
use lz_ui::{Action, App, KeyBinding, Menu, MenuItem};

use super::actions::*;

pub(crate) fn bind_keys(cx: &mut App) {
    let bindings = [
        binding("secondary-n", NewShow, cx),
        binding("secondary-o", OpenShow, cx),
        binding("secondary-s", SaveShow, cx),
        binding("secondary-shift-s", SaveShowAs, cx),
        binding("secondary-q", Quit, cx),
        binding("secondary-e", ToggleEditMode, cx),
        binding("secondary-b", AddButton, cx),
        binding("secondary-,", OpenSettings, cx),
    ];
    cx.bind_keys(bindings);
}

/// A window-wide binding; `secondary` is `cmd` on macOS, `ctrl` elsewhere.
fn binding(keystrokes: &str, action: impl Action, cx: &App) -> KeyBinding {
    KeyBinding::load(keystrokes, Box::new(action), None, false, None, cx)
        .expect("keystrokes are valid")
}

fn app_menus(edit_mode: bool) -> Vec<Menu> {
    let mut menus = vec![
        Menu::new("File").items([
            MenuItem::action("New", NewShow).disabled(true),
            MenuItem::action("Open…", OpenShow).disabled(true),
            MenuItem::separator(),
            MenuItem::action("Save", SaveShow).disabled(true),
            MenuItem::action("Save As…", SaveShowAs).disabled(true),
            MenuItem::action("Auto-Save", ToggleAutoSave).disabled(true),
            MenuItem::separator(),
            MenuItem::action("Quit", Quit).disabled(true),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Edit Mode", ToggleEditMode).checked(edit_mode),
            // Disabled in play mode; edit mode enables it with E3 F2 S1.
            MenuItem::action("Add Button", AddButton).disabled(true),
        ]),
        Menu::new("Show").items([MenuItem::action("Settings…", OpenSettings).disabled(true)]),
    ];
    // macOS shows the first menu as the application menu.
    if cfg!(target_os = "macos") {
        menus.insert(0, Menu::new("Lasergraph Show-Control"));
    }
    menus
}

/// Sets the native menus (macOS) and the menus of the in-window menu bar
/// (Linux, Windows). Call it again whenever a checked or disabled state changes.
pub(crate) fn set_app_menus(edit_mode: bool, cx: &mut App) {
    cx.set_menus(app_menus(edit_mode));
    GlobalState::global_mut(cx)
        .set_app_menus(app_menus(edit_mode).into_iter().map(Menu::owned).collect());
}
