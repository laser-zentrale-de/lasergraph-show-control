//! Views, menus, and keyboard shortcuts (see the epics' `ViewStructure.md`).

mod about;
mod actions;
mod button_editor;
mod dsp_status;
mod grid_size;
mod main_window;
mod menus;
mod messages;
mod settings;
mod unsaved;

pub use about::{APP_NAME, LICENSE, LICENSE_URL, SOURCE_URL, VERSION, WEBSITE_URL};
pub use actions::*;
pub use button_editor::ButtonEditor;
pub use dsp_status::DspStatuses;
pub use grid_size::GridSizeView;
pub use main_window::{AUTO_SAVE_DELAY, MIN_WINDOW_SIZE, MainWindow, main_window_options};
pub use messages::{Message, MessageId, MessageKind, Messages};
pub use settings::SettingsView;

use lz_ui::App;

/// Registers the keyboard shortcuts and the application menus.
pub fn init(cx: &mut App) {
    // The menus read the keymap when they are set, so bind keys first.
    menus::bind_keys(cx);
    menus::set_app_menus(false, crate::model::ThemePreference::default(), true, cx);
}
