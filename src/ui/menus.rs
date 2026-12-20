//! Application menus and keyboard shortcuts (`specs/E1-App_Shell/ViewStructure.md`).
//!
//! Entries whose stories are not implemented yet are visible but disabled.

use lz_ui::component::GlobalState;
use lz_ui::{Action, App, KeyBinding, Menu, MenuItem};

use super::about::APP_NAME;
use super::actions::*;
use crate::model::ThemePreference;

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
fn app_menus(edit_mode: bool, theme: ThemePreference, macos: bool) -> Vec<Menu> {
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
            MenuItem::action("Add Button", AddButton).disabled(!edit_mode),
            MenuItem::action("Grid Size…", OpenGridSize).disabled(!edit_mode),
        ]),
        Menu::new("View").items([MenuItem::submenu(Menu::new("Theme").items([
            MenuItem::action("Auto", UseAutoTheme).checked(theme == ThemePreference::Auto),
            MenuItem::action("Dark", UseDarkTheme).checked(theme == ThemePreference::Dark),
            MenuItem::action("Light", UseLightTheme).checked(theme == ThemePreference::Light),
        ]))]),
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
pub(crate) fn set_app_menus(edit_mode: bool, theme: ThemePreference, cx: &mut App) {
    let macos = cfg!(target_os = "macos");
    cx.set_menus(app_menus(edit_mode, theme, macos));
    GlobalState::global_mut(cx).set_app_menus(
        app_menus(edit_mode, theme, macos)
            .into_iter()
            .map(Menu::owned)
            .collect(),
    );
}

#[cfg(test)]
mod tests {
    use lz_ui::MenuItem;

    use super::app_menus;
    use crate::model::ThemePreference;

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
        let menus = app_menus(false, ThemePreference::Dark, true);

        let names: Vec<_> = menus.iter().map(|menu| menu.name.as_ref()).collect();
        assert_eq!(
            names,
            ["Lasergraph Show-Control", "File", "Edit", "View", "Show"]
        );
        assert_eq!(entries(&menus[0]), ["About Lasergraph Show-Control"]);
        assert!(!menus[0].items[0].is_disabled());
    }

    #[test]
    fn linux_and_windows_show_about_in_the_help_menu() {
        let menus = app_menus(false, ThemePreference::Dark, false);

        let help = menus.last().expect("menus");
        assert_eq!(help.name.as_ref(), "Help");
        assert_eq!(entries(help), ["About Lasergraph Show-Control"]);
    }

    #[test]
    fn view_theme_checks_the_chosen_theme_only() {
        for (theme, expected) in [
            (ThemePreference::Auto, [true, false, false]),
            (ThemePreference::Dark, [false, true, false]),
            (ThemePreference::Light, [false, false, true]),
        ] {
            let menus = app_menus(false, theme, false);
            let view = menus.iter().find(|menu| menu.name == "View").unwrap();
            let [MenuItem::Submenu(submenu)] = &view.items[..] else {
                panic!("View contains only the Theme submenu");
            };
            assert_eq!(submenu.name.as_ref(), "Theme");
            assert_eq!(entries(submenu), ["Auto", "Dark", "Light"]);
            let checked: Vec<_> = submenu
                .items
                .iter()
                .map(|item| matches!(item, MenuItem::Action { checked: true, .. }))
                .collect();
            assert_eq!(checked, expected, "{theme:?}");
        }
    }
}
