use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeSet};

/// The Laser-Zentrale theme. It holds every color value; views read colors
/// from `cx.theme()` by role. There is no light theme.
const THEME: &str = include_str!("../assets/theme.json");

fn theme_set() -> ThemeSet {
    serde_json::from_str(THEME).expect("assets/theme.json is a valid theme set")
}

pub(crate) fn apply(cx: &mut App) {
    let config = theme_set()
        .themes
        .into_iter()
        .next()
        .expect("assets/theme.json defines a theme");
    Theme::update(cx, |theme| theme.apply_config(&Rc::new(config)));
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::{ActiveTheme as _, Colorize as _, Theme};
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

    #[gpui_kit::test]
    fn applies_the_dark_laser_zentrale_theme(cx: &mut TestAppContext) {
        let theme = themed(cx);

        assert!(theme.is_dark());
        assert_eq!(theme.font_family.as_ref(), "Open Sans");
        assert_eq!(theme.background.to_hex(), "#0B0B10");
        assert_eq!(theme.primary.to_hex(), "#03A9F4");
    }

    #[gpui_kit::test]
    fn text_colors_meet_wcag_aa_on_the_background(cx: &mut TestAppContext) {
        let theme = themed(cx);

        for (role, color) in [
            ("foreground", theme.foreground),
            ("muted_foreground", theme.muted_foreground),
            ("success", theme.success),
            ("danger", theme.danger),
            ("link", theme.link),
        ] {
            let ratio = contrast(color, theme.background);
            assert!(ratio >= 4.5, "{role} has contrast {ratio:.1} : 1");
        }
    }

    #[gpui_kit::test]
    fn text_on_primary_meets_wcag_aa(cx: &mut TestAppContext) {
        let theme = themed(cx);

        let ratio = contrast(theme.primary_foreground, theme.primary);
        assert!(
            ratio >= 4.5,
            "primary_foreground has contrast {ratio:.1} : 1"
        );
    }

    #[gpui_kit::test]
    fn focus_ring_is_visible_on_the_background(cx: &mut TestAppContext) {
        let theme = themed(cx);

        let ratio = contrast(theme.ring, theme.background);
        assert!(ratio >= 3.0, "ring has contrast {ratio:.1} : 1");
    }
}
