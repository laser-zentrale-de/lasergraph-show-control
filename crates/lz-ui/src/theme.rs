use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeMode, ThemeSet};

/// The Laser-Zentrale themes (dark and light). They hold every color value;
/// views read colors from `cx.theme()` by role. Dark is the default; switch
/// with `Theme::change`.
const THEME: &str = include_str!("../assets/theme.json");

fn theme_set() -> ThemeSet {
    serde_json::from_str(THEME).expect("assets/theme.json is a valid theme set")
}

pub(crate) fn apply(cx: &mut App) {
    let themes = theme_set().themes;
    let config = |mode: ThemeMode| {
        let config = themes
            .iter()
            .find(|config| config.mode == mode)
            .expect("assets/theme.json defines a dark and a light theme");
        Rc::new(config.clone())
    };
    let (dark, light) = (config(ThemeMode::Dark), config(ThemeMode::Light));
    Theme::update(cx, |theme| {
        theme.light_theme = light;
        theme.apply_config(&dark);
    });
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::{ActiveTheme as _, Colorize as _, Theme, ThemeMode};
    use gpui_kit::{Hsla, Rgba, TestAppContext};

    /// WCAG 2 relative luminance of a color, ignoring its alpha.
    fn luminance(color: Hsla) -> f32 {
        let rgba = Rgba::from(color);
        let linear = |channel: f32| {
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgba.r) + 0.7152 * linear(rgba.g) + 0.0722 * linear(rgba.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn themed(cx: &mut TestAppContext) -> Theme {
        cx.update(|cx| {
            super::super::init(cx);
            cx.theme().clone()
        })
    }

    /// Both themes, dark first.
    fn themes(cx: &mut TestAppContext) -> [Theme; 2] {
        let dark = themed(cx);
        let light = cx.update(|cx| {
            Theme::change(ThemeMode::Light, None, cx);
            cx.theme().clone()
        });
        [dark, light]
    }

    #[gpui_kit::test]
    fn applies_the_dark_laser_zentrale_theme(cx: &mut TestAppContext) {
        let theme = themed(cx);

        assert!(theme.is_dark());
        assert_eq!(theme.font_family.as_ref(), "Open Sans");
        assert_eq!(theme.background.to_hex(), "#0B0B10");
        assert_eq!(theme.primary.to_hex(), "#03A9F4");
    }

    #[gpui_kit::test]
    fn switches_to_the_light_laser_zentrale_theme_and_back(cx: &mut TestAppContext) {
        let [_, light] = themes(cx);

        assert!(!light.is_dark());
        assert_eq!(light.font_family.as_ref(), "Open Sans");
        assert_eq!(light.background.to_hex(), "#F7F8FA");
        assert_eq!(light.primary.to_hex(), "#03A9F4");

        let dark = cx.update(|cx| {
            Theme::change(ThemeMode::Dark, None, cx);
            cx.theme().clone()
        });
        assert_eq!(dark.background.to_hex(), "#0B0B10");
    }

    #[gpui_kit::test]
    fn text_colors_meet_wcag_aa_on_the_background(cx: &mut TestAppContext) {
        for theme in themes(cx) {
            text_colors_meet_wcag_aa(&theme);
        }
    }

    fn text_colors_meet_wcag_aa(theme: &Theme) {
        for (role, color) in [
            ("foreground", theme.foreground),
            ("muted_foreground", theme.muted_foreground),
            ("success", theme.success),
            ("danger", theme.danger),
            ("link", theme.link),
        ] {
            let ratio = contrast(color, theme.background);
            let name = theme.theme_name();
            assert!(ratio >= 4.5, "{name}: {role} has contrast {ratio:.1} : 1");
        }
    }

    #[gpui_kit::test]
    fn text_on_primary_meets_wcag_aa(cx: &mut TestAppContext) {
        for theme in themes(cx) {
            let ratio = contrast(theme.primary_foreground, theme.primary);
            assert!(
                ratio >= 4.5,
                "{}: primary_foreground has contrast {ratio:.1} : 1",
                theme.theme_name()
            );
        }
    }

    #[gpui_kit::test]
    fn focus_ring_is_visible_on_the_background(cx: &mut TestAppContext) {
        for theme in themes(cx) {
            let ratio = contrast(theme.ring, theme.background);
            let name = theme.theme_name();
            assert!(ratio >= 3.0, "{name}: ring has contrast {ratio:.1} : 1");
        }
    }
}
