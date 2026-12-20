//! Application menus and keyboard shortcuts (`specs/E1-App_Shell/ViewStructure.md`).
//!
//! Entries whose stories are not implemented yet are visible but disabled.

use lz_ui::component::GlobalState;
use lz_ui::{Action, App, KeyBinding, Menu, MenuItem};

use super::about::APP_NAME;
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
        binding("secondary-g", OpenGridSize, cx),
        binding("secondary-,", OpenSettings, cx),
    ];
    cx.bind_keys(bindings);
}

/// A window-wide binding; `secondary` is `cmd` on macOS, `ctrl` elsewhere.
fn binding(keystrokes: &str, action: impl Action, cx: &App) -> KeyBinding {
    KeyBinding::load(keystrokes, Box::new(action), None, false, None, cx)
        .expect("keystrokes are valid")
}

/// The menus; `macos` selects the macOS layout (About in the application menu).
fn app_menus(edit_mode: bool, macos: bool) -> Vec<Menu> {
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
            MenuItem::action("Grid Size…", OpenGridSize).disabled(!edit_mode),
        ]),
        Menu::new("Show").items([MenuItem::action("Settings…", OpenSettings)]),
    ];
    let about = MenuItem::action(format!("About {APP_NAME}"), About);
    if macos {
        // macOS shows the first menu as the application menu; About goes there.
        menus.insert(0, Menu::new(APP_NAME).items([about]));
    } else {
        menus.push(Menu::new("Help").items([about]));
    }
    menus
}

/// Sets the native menus (macOS) and the menus of the in-window menu bar
/// (Linux, Windows). Call it again whenever a checked or disabled state changes.
pub(crate) fn set_app_menus(edit_mode: bool, cx: &mut App) {
    let macos = cfg!(target_os = "macos");
    cx.set_menus(app_menus(edit_mode, macos));
    GlobalState::global_mut(cx).set_app_menus(
        app_menus(edit_mode, macos)
            .into_iter()
            .map(Menu::owned)
            .collect(),
    );
}

#[cfg(test)]
mod tests {
    use lz_ui::MenuItem;

    use super::app_menus;

    fn entries(menu: &lz_ui::Menu) -> Vec<&str> {
        menu.items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Action { name, .. } => Some(name.as_ref()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn macos_shows_about_first_in_the_application_menu_and_no_help_menu() {
        let menus = app_menus(false, true);

        let names: Vec<_> = menus.iter().map(|menu| menu.name.as_ref()).collect();
        assert_eq!(names, ["Lasergraph Show-Control", "File", "Edit", "Show"]);
        assert_eq!(entries(&menus[0]), ["About Lasergraph Show-Control"]);
        assert!(!menus[0].items[0].is_disabled());
    }

    #[test]
    fn linux_and_windows_show_about_in_the_help_menu() {
        let menus = app_menus(false, false);

        let help = menus.last().expect("menus");
        assert_eq!(help.name.as_ref(), "Help");
        assert_eq!(entries(help), ["About Lasergraph Show-Control"]);
    }
}
