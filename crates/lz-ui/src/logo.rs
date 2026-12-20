use std::sync::{Arc, LazyLock};

use gpui_kit::component::Colorize as _;
use gpui_kit::{Hsla, Image, ImageFormat, Img, ObjectFit, StyledImage as _, img};

/// The three Laser-Zentrale stripes (red, green, blue), drawn in their own colors.
static LOGO_MARK: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../assets/icons/logo-lines.svg").to_vec(),
    ))
});

/// The full logo; its lettering is drawn in `currentColor`.
const LOGO: &str = include_str!("../assets/icons/logo-full.svg");

/// The Laser-Zentrale logo mark: the three brand stripes. Decorative only; size
/// it with the rem helpers (e.g. `.h_5().w_6()`), it keeps its aspect ratio.
pub fn logo_mark() -> Img {
    img(LOGO_MARK.clone()).object_fit(ObjectFit::Contain)
}

/// The full Laser-Zentrale logo: the brand stripes in their own colors and the
/// lettering in `lettering` (usually `cx.theme().foreground`). Size it with the
/// rem helpers; it keeps its aspect ratio.
pub fn logo(lettering: Hsla) -> Img {
    // GPUI caches the rasterized image by content, so rebuilding it per frame
    // only costs the string replacement.
    let svg = LOGO.replace("currentColor", &lettering.to_hex());
    img(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        svg.into_bytes(),
    )))
    .object_fit(ObjectFit::Contain)
}
