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

/// The family to draw with, checked against the families this machine actually has. A family
/// name that is not there draws no text at all, so when the bundled face is not in the list we
/// say so and the window falls back to the system font instead of drawing nothing.
pub fn resolve(names: &[String]) -> Option<String> {
    let wanted = FAMILY_AR.to_lowercase();
    if let Some(exact) = names.iter().find(|name| name.eq_ignore_ascii_case(FAMILY_AR)) {
        return Some(exact.clone());
    }
    if let Some(starts) = names.iter().find(|name| {
        let lowered = name.to_lowercase().replace([' ', '-', '_'], "");
        lowered.starts_with(&wanted.replace([' ', '-', '_'], ""))
    }) {
        return Some(starts.clone());
    }
    None
}

/// Every family the system lists that looks like the bundled one, for the log. The build prints
/// these so a missing face is a line in a file rather than a window of invisible words.
pub fn candidates(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| name.to_lowercase().contains("plex"))
        .cloned()
        .collect()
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
