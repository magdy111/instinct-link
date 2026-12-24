//! How numbers and file sizes are written, in the digits the approved design uses.

/// The Arabic-Indic digits, and the decimal separator that goes with them.
fn arabic(ch: char) -> char {
    match ch {
        '0' => '٠',
        '1' => '١',
        '2' => '٢',
        '3' => '٣',
        '4' => '٤',
        '5' => '٥',
        '6' => '٦',
        '7' => '٧',
        '8' => '٨',
        '9' => '٩',
        '.' => '٫',
        other => other,
    }
}

/// The same text with Western digits replaced by Arabic-Indic ones.
pub fn arabic_digits(text: &str) -> String {
    text.chars().map(arabic).collect()
}

/// A byte count the way the files panel writes it: `٢٫٤ م.ب`, `٨٦٠ ك.ب`.
pub fn size_text(bytes: u64) -> String {
    let (value, unit) = if bytes >= 1_000_000_000 {
        (bytes as f64 / 1_000_000_000.0, "ج.ب")
    } else if bytes >= 1_000_000 {
        (bytes as f64 / 1_000_000.0, "م.ب")
    } else if bytes >= 1_000 {
        (bytes as f64 / 1_000.0, "ك.ب")
    } else {
        (bytes as f64, "ب")
    };

    // One decimal below ten, none above it: "٢٫٤" reads better than "٢٫٤٠".
    let number = if value >= 10.0 || unit == "ب" {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    format!("{} {}", arabic_digits(&number), unit)
}

/// "أضفته · ٢٫٤ م.ب" — whose side the file is on, and how big it is. A file the person put in is
/// "added", never "sent": it is only sent once it is really in the channel, and the row says that
/// separately.
pub fn file_meta(received: bool, bytes: u64) -> String {
    let verb = if received { "استلمته" } else { "أضفته" };
    format!("{verb} · {}", size_text(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_come_out_arabic() {
        assert_eq!(arabic_digits("2026"), "٢٠٢٦");
        assert_eq!(arabic_digits("2.4"), "٢٫٤");
    }

    #[test]
    fn the_sample_sizes_read_the_same_way() {
        assert_eq!(size_text(2_400_000), "٢٫٤ م.ب");
        assert_eq!(size_text(860_000), "٨٦٠ ك.ب");
        assert_eq!(size_text(4_100_000), "٤٫١ م.ب");
    }

    #[test]
    fn a_meta_line_says_which_way_it_went() {
        assert_eq!(file_meta(true, 2_400_000), "استلمته · ٢٫٤ م.ب");
        assert_eq!(file_meta(false, 860_000), "أضفته · ٨٦٠ ك.ب");
    }
}
