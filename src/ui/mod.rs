//! Views, menus, and keyboard shortcuts (see the epics' `ViewStructure.md`).

mod actions;
mod main_window;
mod menus;
mod messages;

pub use actions::*;
pub use main_window::{MIN_WINDOW_SIZE, MainWindow, main_window_options};
pub use messages::{Message, MessageId, MessageKind, Messages};

use lz_ui::App;

/// Registers the keyboard shortcuts and the application menus.
pub fn init(cx: &mut App) {
    // The menus read the keymap when they are set, so bind keys first.
    menus::bind_keys(cx);
    menus::set_app_menus(false, cx);
}
