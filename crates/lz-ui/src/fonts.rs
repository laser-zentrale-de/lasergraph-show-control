use std::borrow::Cow;

use gpui_kit::App;

/// Font family for view and panel titles. UI text uses the theme's font.
pub const TITLE_FONT_FAMILY: &str = "Montserrat";

/// Open Sans and Montserrat, SIL Open Font License (see `assets/fonts/`).
const FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/OpenSans-Regular.ttf"),
    include_bytes!("../assets/fonts/OpenSans-SemiBold.ttf"),
    include_bytes!("../assets/fonts/OpenSans-Bold.ttf"),
    include_bytes!("../assets/fonts/Montserrat-SemiBold.ttf"),
];

pub(crate) fn register(cx: &mut App) {
    let fonts = FONTS.iter().map(|font| Cow::Borrowed(*font)).collect();
    // The fonts are compiled in, so a failure here is a broken build, not a
    // runtime condition; keep running with the platform fallback font.
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("lz-ui: could not register the embedded fonts: {error}");
    }
}
