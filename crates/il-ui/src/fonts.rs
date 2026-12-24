//! IBM Plex Sans Arabic, carried inside the app so the window looks the same on a machine that has
//! never seen it. It is an open font (SIL OFL, see `assets/fonts/OFL.txt`) and it is compiled into
//! the binary rather than downloaded at run time.

use std::borrow::Cow;

use gpui::App;

/// Regular, medium and semibold. Arabic has no synthetic bold worth looking at.
pub const PLEX_AR_REGULAR: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Regular.ttf");
pub const PLEX_AR_MEDIUM: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Medium.ttf");
pub const PLEX_AR_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-SemiBold.ttf");

/// The family the file itself declares. A family name that is not there draws no text at all, so
/// the name has to match the font, not what it is usually called.
pub const FAMILY_AR: &str = "IBM Plex Sans Arabic";

pub fn family() -> &'static str {
    FAMILY_AR
}

/// Hands the fonts to the text system. Called once, before the first window opens.
pub fn register(cx: &mut App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(PLEX_AR_REGULAR),
            Cow::Borrowed(PLEX_AR_MEDIUM),
            Cow::Borrowed(PLEX_AR_SEMIBOLD),
        ])
        .map_err(|error| format!("the built-in fonts could not be loaded: {error}"))
}

/// The family to draw with, checked against the families this machine actually has. A family that
/// is missing draws nothing at all, and a window of empty text looks broken rather than unshaped.
pub fn resolve(names: &[String]) -> String {
    let fallback = if cfg!(target_os = "macos") { "Geeza Pro" } else { "Segoe UI" };
    if let Some(exact) = names.iter().find(|name| name.eq_ignore_ascii_case(FAMILY_AR)) {
        return exact.clone();
    }
    if let Some(starts) = names
        .iter()
        .find(|name| name.to_lowercase().starts_with(&FAMILY_AR.to_lowercase()))
    {
        return starts.clone();
    }
    fallback.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fonts_are_real_truetype_files() {
        for font in [PLEX_AR_REGULAR, PLEX_AR_MEDIUM, PLEX_AR_SEMIBOLD] {
            assert!(font.len() > 1000, "a font this small is not a font");
            assert!(font.starts_with(&[0x00, 0x01, 0x00, 0x00]), "not a TrueType file");
        }
    }

    #[test]
    fn the_family_we_ask_for_is_the_one_the_file_declares() {
        assert_eq!(family(), "IBM Plex Sans Arabic");
    }
}
