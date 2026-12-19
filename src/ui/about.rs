//! The About dialog (E1 F3 S1).

use lz_ui::component::{ActiveTheme as _, WindowExt as _, h_flex, v_flex};
use lz_ui::prelude::*;
use lz_ui::{
    App, ExternalLink, FontWeight, Role, TITLE_FONT_FAMILY, TestSupportExt as _, Window, div, logo,
};

pub const APP_NAME: &str = "Lasergraph Show-Control";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const COPYRIGHT: &str = "© 2026 Laser-Zentrale";
pub const LICENSE: &str = "GPL-3.0-or-later";
pub const WEBSITE_URL: &str = "https://laser-zentrale.de";
pub const SOURCE_URL: &str = "https://github.com/laser-zentrale-de/lasergraph-show-control";
pub const LICENSE_URL: &str =
    "https://github.com/laser-zentrale-de/lasergraph-show-control/blob/main/LICENSE";

/// Opens the About dialog over the main window.
pub fn open_about_dialog(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        let theme = cx.theme();
        let version = format!("Version {VERSION}");
        dialog.child(
            v_flex()
                .id("about")
                .items_center()
                .gap_6()
                .py_4()
                .child(
                    logo(theme.foreground)
                        .id("about-logo")
                        .test_support()
                        .role(Role::Image)
                        .aria_label("Laser-Zentrale")
                        .w_full()
                        .h_6(),
                )
                .child(
                    v_flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .id("about-name")
                                .test_support()
                                .role(Role::Label)
                                .aria_label(APP_NAME)
                                .font_family(TITLE_FONT_FAMILY)
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(APP_NAME),
                        )
                        .child(
                            div()
                                .id("about-version")
                                .test_support()
                                .role(Role::Label)
                                .aria_label(version.clone())
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(version),
                        )
                        .child(
                            div()
                                .id("about-copyright")
                                .test_support()
                                .role(Role::Label)
                                .aria_label(COPYRIGHT)
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(COPYRIGHT),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_4()
                        .text_sm()
                        .child(ExternalLink::new(
                            "about-website",
                            WEBSITE_URL,
                            "laser-zentrale.de",
                        ))
                        .child(ExternalLink::new("about-source", SOURCE_URL, "Source code"))
                        .child(ExternalLink::new("about-license", LICENSE_URL, LICENSE)),
                ),
        )
    });
}
