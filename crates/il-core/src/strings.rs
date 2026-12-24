//! The words on the screen. Arabic, as the approved sample writes them; one place, so a wording
//! change is a one-line change and nothing is left in English by accident.

pub struct Strings;

impl Strings {
    pub const EMPTY_TITLE: &'static str = "مفيش رسائل لسه";
    pub const EMPTY_SUB: &'static str =
        "اكتب رسالة من تحت، أو اسحب ملف في اللوحة اللي على الشمال وهيوصلني على طول.";
    pub const COMPOSER_PLACEHOLDER: &'static str = "اكتب رسالة…";
    pub const FILES_TITLE: &'static str = "الملفات";
    pub const FILES_SECTION: &'static str = "آخر الملفات";
    pub const FILES_EMPTY: &'static str = "الملفات اللي تتبادلها هتظهر هنا.";
    pub const DROP_TITLE: &'static str = "اسحب الملفات هنا";
    pub const DROP_SUB: &'static str = "أو اضغط للاختيار من الجهاز";
    pub const ATTACH: &'static str = "أضف ملف";
    pub const SEND: &'static str = "ابعت";
    pub const ACCENT: &'static str = "غيّر لون الأكسنت";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_line_of_the_window_is_left_in_english() {
        for line in [
            Strings::EMPTY_TITLE,
            Strings::EMPTY_SUB,
            Strings::COMPOSER_PLACEHOLDER,
            Strings::FILES_TITLE,
            Strings::FILES_SECTION,
            Strings::FILES_EMPTY,
            Strings::DROP_TITLE,
            Strings::DROP_SUB,
            Strings::ATTACH,
            Strings::SEND,
            Strings::ACCENT,
        ] {
            assert!(line.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)), "{line}");
        }
    }
}
