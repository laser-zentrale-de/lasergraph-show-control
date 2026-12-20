use gpui_kit::base::Link;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _,
    RenderOnce, SharedString, Styled as _, TestSupportExt as _, Window, div,
};

const CONTEXT: &str = "ExternalLink";

gpui_kit::actions!(
    lz_ui,
    [
        /// Opens the focused external link.
        OpenLink
    ]
);

pub(crate) fn init(cx: &mut App) {
    // Binds `enter` closer to the link than enclosing contexts such as a
    // dialog, whose `enter` would otherwise confirm and close it.
    cx.bind_keys([KeyBinding::new("enter", OpenLink, Some(CONTEXT))]);
}

/// A keyboard-focusable link to an external resource (website, repository),
/// opened in the default browser by click, `enter`, or `space`.
///
/// GPUI Kit's styled `Link` is not a tab stop; this styles the focusable Base
/// `Link` with the theme's link color and focus ring.
#[derive(IntoElement)]
pub struct ExternalLink {
    id: ElementId,
    href: SharedString,
    label: SharedString,
}

impl ExternalLink {
    pub fn new(
        id: impl Into<ElementId>,
        href: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            href: href.into(),
            label: label.into(),
        }
    }
}

impl RenderOnce for ExternalLink {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let href = self.href.clone();
        // The wrapper owns the `enter` binding and the id for UI tests (Base
        // `Link` does not register for them); it adds no layout of its own.
        div()
            .id(self.id)
            .test_support()
            .key_context(CONTEXT)
            .on_action(move |_: &OpenLink, _, cx| cx.open_url(&href))
            .child(
                Link::new("link")
                    .href(self.href)
                    .open_with(|href, _, _, cx| cx.open_url(href))
                    .accessibility_label(self.label.clone())
                    .text_color(theme.link)
                    .underline()
                    .rounded(theme.radius)
                    .px_1()
                    // A constant border keeps the layout still when focus arrives.
                    .border_1()
                    .border_color(theme.transparent)
                    .focus_visible(|style| style.border_color(theme.ring))
                    .child(self.label),
            )
    }
}
