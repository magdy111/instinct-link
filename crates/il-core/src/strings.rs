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

    // How far a message or a file has got, said plainly, so nothing looks sent that is not.
    pub const SENDING: &'static str = "بيتبعت…";
    pub const NOT_SENT: &'static str = "لسه مابعتتش";
    pub const NOT_UPLOADED: &'static str = "لسه ماترفعش";
    pub const SIGN_IN_NEEDED: &'static str =
        "محتاج تسجل دخول على جيت هاب الأول. اللي كتبته محفوظ هنا، ومش هيتبعت غير بعد ما تسجل.";
    pub const SIGN_IN: &'static str = "سجل دخول";
    pub const SIGN_IN_PROMPT: &'static str = "الصق التوكن هنا واضغط إنتر";
    pub const SIGN_IN_SAVED: &'static str = "اتحفظ. هحاول أبعت اللي مكتوب دلوقتي.";
    /// The other side reads the repository when it comes up, not the moment a message lands.
    pub const REPLY_MAY_TAKE_A_WHILE: &'static str = "الرد ممكن يتأخر شوية";

    // The network, said in words a person can act on: no status codes, no English.
    pub const TRANSPORT_NO_TOKEN: &'static str = "مفيش توكن محفوظ لسه، فمش قادر أقرأ الريبو.";
    pub const TRANSPORT_OFFLINE: &'static str = "مش قادر أوصل لجيت هاب دلوقتي. هحاول تاني بعد شوية.";
    pub const TRANSPORT_FORBIDDEN: &'static str = "التوكن مش مسموح له بالريبو ده.";
    pub const TRANSPORT_FAILED: &'static str = "حصلت مشكلة وأنا بكلّم جيت هاب. هستنى وأحاول تاني.";
    pub const TRANSPORT_FILE_TOO_LARGE: &'static str = "أكبر من ٢٥ ميجا. قسّمه أو ارفعه على أجزاء:";
    pub const TRANSPORT_FILE_MISSING: &'static str = "الملف مش موجود على الجهاز:";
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
            Strings::SENDING,
            Strings::NOT_SENT,
            Strings::NOT_UPLOADED,
            Strings::SIGN_IN_NEEDED,
            Strings::SIGN_IN,
            Strings::SIGN_IN_PROMPT,
            Strings::SIGN_IN_SAVED,
            Strings::REPLY_MAY_TAKE_A_WHILE,
            Strings::TRANSPORT_NO_TOKEN,
            Strings::TRANSPORT_OFFLINE,
            Strings::TRANSPORT_FORBIDDEN,
            Strings::TRANSPORT_FAILED,
            Strings::TRANSPORT_FILE_TOO_LARGE,
            Strings::TRANSPORT_FILE_MISSING,
        ] {
            assert!(line.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)), "{line}");
        }
    }
}
