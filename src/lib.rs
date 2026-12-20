//! Lasergraph Show-Control: send show-control commands to Laseranimation
//! Sollinger Lasergraph DSPs.

// GPUI's derive macros name GPUI as `::gpui`; the application reaches GPUI
// through the `lz-ui` design crate only (see `harness/ui-ux-guidelines.md`).
extern crate lz_ui as gpui;

pub mod dsp;
pub mod model;
pub mod ui;

use lz_ui::{App, AppContext as _, TaskExt as _};

/// Starts the application and opens the main window.
pub fn run() {
    lz_ui::application().run(|cx: &mut App| {
        lz_ui::init(cx);
        ui::init(cx);

        // Closing the only window ends the application on every platform.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = ui::main_window_options(cx);
        let settings_path = model::Settings::default_path();
        lz_ui::open_window(options, cx, move |window, cx| {
            cx.new(|cx| ui::MainWindow::start(settings_path, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
