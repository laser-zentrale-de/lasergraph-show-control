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

        // A missing or unreadable settings file yields the defaults.
        let settings_path = model::Settings::default_path();
        let (settings, settings_error) = match settings_path.as_deref().map(model::Settings::load) {
            Some(Ok(settings)) => (settings, None),
            Some(Err(error)) => (model::Settings::default(), Some(error)),
            None => (model::Settings::default(), None),
        };

        let options = ui::main_window_options(cx);
        lz_ui::open_window(options, cx, move |window, cx| {
            cx.new(|cx| {
                let main_window =
                    ui::MainWindow::with_settings(settings, settings_path, window, cx);
                if let Some(error) = settings_error {
                    main_window.messages().update(cx, |messages, cx| {
                        messages.show_error(format!("Couldn’t read the settings: {error}"), cx);
                    });
                }
                main_window
            })
        })
        .detach_and_log_err(cx);
    });
}
