//! Laser-Zentrale design layer for GPUI Kit applications.
//!
//! Applications depend on this crate only, so every application uses the same
//! GPUI and GPUI Kit versions: `use lz_ui::*;` is GPUI, and the Kit layers are
//! `lz_ui::component`, `lz_ui::base`, and `lz_ui::assets`.
//!
//! GPUI's derive macros name GPUI as `::gpui`. An application that depends
//! only on `lz-ui` therefore aliases this crate once at its crate root:
//!
//! ```ignore
//! extern crate lz_ui as gpui;
//! ```
//!
//! Start the application with [`application`] and call [`init`] first in its
//! `run` closure; it initializes GPUI Kit, registers the embedded fonts, and
//! applies the Laser-Zentrale theme.

mod command_button;
mod external_link;
mod fonts;
mod logo;
mod theme;

pub use command_button::{
    CommandButton, MAX_LABEL_SIZE, MIN_LABEL_SIZE, contrast, fitting_label_size, label_color,
};
pub use external_link::{ExternalLink, OpenLink};
pub use fonts::TITLE_FONT_FAMILY;
pub use gpui_kit::*;
pub use logo::{logo, logo_mark};

/// Creates the platform application with the GPUI Kit icon assets.
pub fn application() -> Application {
    gpui_kit::application().with_assets(gpui_kit::assets::Assets)
}

/// Initializes GPUI Kit, registers the embedded fonts, and applies the
/// Laser-Zentrale theme. Call it once, before opening a window.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    external_link::init(cx);
    fonts::register(cx);
    theme::apply(cx);
}
