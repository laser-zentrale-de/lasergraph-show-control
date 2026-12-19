use std::sync::{Arc, LazyLock};

use gpui_kit::{Image, ImageFormat, Img, ObjectFit, StyledImage as _, img};

/// The three Laser-Zentrale stripes (red, green, blue), drawn in their own colors.
static LOGO_MARK: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../assets/icons/logo-lines.svg").to_vec(),
    ))
});

/// The Laser-Zentrale logo mark: the three brand stripes. Decorative only; size
/// it with the rem helpers (e.g. `.h_5().w_6()`), it keeps its aspect ratio.
pub fn logo_mark() -> Img {
    img(LOGO_MARK.clone()).object_fit(ObjectFit::Contain)
}
