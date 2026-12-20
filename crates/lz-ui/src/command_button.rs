use std::rc::Rc;

use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{ActiveTheme as _, Sizable as _};
use gpui_kit::{
    App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, Rgba, Role, SharedString, Size, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, black, div, prelude::FluentBuilder as _, px, white,
};

/// Label size when every label fits.
pub const MAX_LABEL_SIZE: Pixels = px(48.);
/// Labels never shrink below this; longer ones are truncated.
pub const MIN_LABEL_SIZE: Pixels = px(14.);

/// Share of the button height the label may take at most.
const LABEL_HEIGHT_SHARE: f32 = 0.35;
/// Share of the inner button width the longest label may take at most.
const LABEL_WIDTH_SHARE: f32 = 0.8;

/// The one label size for all buttons of size `cell`: it grows and shrinks
/// with the buttons, up to [`MAX_LABEL_SIZE`] and down to [`MIN_LABEL_SIZE`],
/// and leaves room around the longest label.
pub fn fitting_label_size<'a>(
    labels: impl IntoIterator<Item = &'a str>,
    cell: Size<Pixels>,
    window: &Window,
) -> Pixels {
    let max = (cell.height * LABEL_HEIGHT_SHARE).clamp(MIN_LABEL_SIZE, MAX_LABEL_SIZE);
    // Horizontal padding of the button (`px_3` on both sides).
    let available = (cell.width - window.rem_size() * 1.5) * LABEL_WIDTH_SHARE;
    let style = window.text_style();
    let widest = labels
        .into_iter()
        .map(|label| {
            let run = style.to_run(label.len());
            window
                .text_system()
                .shape_line(label.to_string().into(), max, &[run], None)
                .width
        })
        .fold(px(0.), Pixels::max);
    if widest <= available {
        return max;
    }
    (max * (available / widest)).max(MIN_LABEL_SIZE)
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A live-show trigger: a large, user-colored button operated by mouse or
/// touch only. It never takes keyboard focus. While `sending`, it shows a
/// spinner and ignores clicks.
#[derive(IntoElement)]
pub struct CommandButton {
    id: ElementId,
    label: SharedString,
    color: Hsla,
    sending: bool,
    label_size: Pixels,
    on_click: Option<ClickHandler>,
}

impl CommandButton {
    /// `color` is the fill chosen by the user; the label color follows from it.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, color: Hsla) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color,
            sending: false,
            label_size: MAX_LABEL_SIZE,
            on_click: None,
        }
    }

    pub fn sending(mut self, sending: bool) -> Self {
        self.sending = sending;
        self
    }

    /// Shared by all buttons of a grid, see [`fitting_label_size`].
    pub fn label_size(mut self, size: Pixels) -> Self {
        self.label_size = size;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CommandButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let text_color = label_color(self.color);
        let sending = self.sending;
        div()
            .id(self.id)
            .test_support()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .size_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .px_3()
            .rounded(cx.theme().radius_lg)
            .bg(self.color)
            .text_color(text_color)
            .text_size(self.label_size)
            .when(sending, |this| {
                this.child(Spinner::new().small().color(text_color))
            })
            .child(
                div()
                    .id("label")
                    .test_support()
                    .min_w_0()
                    .truncate()
                    .child(self.label),
            )
            .when_some(self.on_click.filter(|_| !sending), |this, on_click| {
                let hover = self.color.blend(text_color.opacity(0.15));
                this.cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .active(|style| style.opacity(0.7))
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            })
    }
}

/// Black or white, whichever has the higher contrast to `fill`; at least
/// 4.58 : 1 for every fill.
pub fn label_color(fill: Hsla) -> Hsla {
    if contrast(black(), fill) >= contrast(white(), fill) {
        black()
    } else {
        white()
    }
}

/// WCAG 2 contrast ratio of two colors, ignoring alpha.
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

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

#[cfg(test)]
mod tests {
    use gpui_kit::{hsla, rgb};

    use super::*;

    #[test]
    fn label_meets_wcag_aa_on_every_fill() {
        let mut fills = vec![
            rgb(0x03a9f4).into(),
            rgb(0x777777).into(),
            rgb(0x767676).into(),
        ];
        for h in 0..12 {
            for l in 0..=20 {
                fills.push(hsla(h as f32 / 12., 1., l as f32 / 20., 1.));
            }
        }
        for fill in fills {
            let ratio = contrast(label_color(fill), fill);
            assert!(ratio >= 4.5, "{fill:?} has contrast {ratio:.2} : 1");
        }
    }

    #[test]
    fn dark_label_on_light_fill_and_light_label_on_dark_fill() {
        assert_eq!(label_color(white()), black());
        assert_eq!(label_color(black()), white());
    }
}
