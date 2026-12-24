//! The colours, straight out of the approved layout sample (`docs/design/layout-1.html`).
//! The sample stays the source of truth; the numbers here are copied from it, not invented.

/// A colour kept as plain numbers, so this crate needs no graphics library.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Rgba {
    pub const fn rgb(hex: u32) -> Rgba {
        Rgba {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
            a: 1.0,
        }
    }

    pub const fn alpha(hex: u32, a: f32) -> Rgba {
        Rgba {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
            a,
        }
    }

    pub fn with_alpha(self, a: f32) -> Rgba {
        Rgba { a, ..self }
    }
}

/// The accent the whole window tints with. Five palettes, the first is the sample's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    #[default]
    Blue,
    Violet,
    Teal,
    Amber,
    Rose,
}

impl Accent {
    pub const ALL: [Accent; 5] = [
        Accent::Blue,
        Accent::Violet,
        Accent::Teal,
        Accent::Amber,
        Accent::Rose,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Accent::Blue => "blue",
            Accent::Violet => "violet",
            Accent::Teal => "teal",
            Accent::Amber => "amber",
            Accent::Rose => "rose",
        }
    }

    /// The Arabic name shown in the accent menu.
    pub fn title(self) -> &'static str {
        match self {
            Accent::Blue => "أزرق",
            Accent::Violet => "بنفسجي",
            Accent::Teal => "تركواز",
            Accent::Amber => "عسلي",
            Accent::Rose => "وردي",
        }
    }

    pub fn from_id(id: &str) -> Option<Accent> {
        Accent::ALL.into_iter().find(|accent| accent.id() == id)
    }

    pub fn next(self) -> Accent {
        let index = Accent::ALL.iter().position(|a| *a == self).unwrap_or(0);
        Accent::ALL[(index + 1) % Accent::ALL.len()]
    }

    /// The light end of the accent's gradient: the send button, the empty-state glyph.
    pub fn light(self) -> Rgba {
        match self {
            Accent::Blue => Rgba::rgb(0xC4D7FF),
            Accent::Violet => Rgba::rgb(0xE3CCFF),
            Accent::Teal => Rgba::rgb(0xC8F4EE),
            Accent::Amber => Rgba::rgb(0xFFE3BC),
            Accent::Rose => Rgba::rgb(0xFFD3E2),
        }
    }

    /// The middle of the gradient: the send button's body, the drop zone's tint.
    pub fn mid(self) -> Rgba {
        match self {
            Accent::Blue => Rgba::rgb(0x93B2FF),
            Accent::Violet => Rgba::rgb(0xB98CFF),
            Accent::Teal => Rgba::rgb(0x7FDDD4),
            Accent::Amber => Rgba::rgb(0xFFB86B),
            Accent::Rose => Rgba::rgb(0xFF9CC0),
        }
    }

    /// The far end of the gradient: the outgoing bubble.
    pub fn deep(self) -> Rgba {
        match self {
            Accent::Blue => Rgba::rgb(0xA898FF),
            Accent::Violet => Rgba::rgb(0x8E7BFF),
            Accent::Teal => Rgba::rgb(0x5FC9E8),
            Accent::Amber => Rgba::rgb(0xFF9A6B),
            Accent::Rose => Rgba::rgb(0xE58CFF),
        }
    }

    /// The colour the wall behind the window glows with.
    pub fn glow(self) -> Rgba {
        match self {
            Accent::Blue => Rgba::rgb(0x4670D6),
            Accent::Violet => Rgba::rgb(0x8A50C6),
            Accent::Teal => Rgba::rgb(0x268C9E),
            Accent::Amber => Rgba::rgb(0xC6792A),
            Accent::Rose => Rgba::rgb(0xC6509A),
        }
    }
}

/// Every colour the window draws with.
#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub wall: Rgba,
    pub window_top: Rgba,
    pub window_bottom: Rgba,
    pub title_text: Rgba,
    pub text: Rgba,
    pub body: Rgba,
    pub text2: Rgba,
    pub text3: Rgba,
    pub placeholder: Rgba,
    pub muted_icon: Rgba,
    pub tile_icon: Rgba,
    pub hairline: Rgba,
    pub titlebar_line: Rgba,
    pub field: Rgba,
    pub field_line: Rgba,
    pub tile: Rgba,
    pub tile_line: Rgba,
    pub drop_line: Rgba,
    pub bubble_in: Rgba,
    pub bubble_in_line: Rgba,
    pub badge: Rgba,
    pub accent: Accent,
}

impl Tokens {
    pub fn of(accent: Accent) -> Tokens {
        Tokens {
            wall: Rgba::rgb(0x0A0D14),
            window_top: Rgba::alpha(0x20242F, 0.70),
            window_bottom: Rgba::alpha(0x0F1117, 0.82),
            title_text: Rgba::rgb(0xD3D9E4),
            text: Rgba::rgb(0xE3E8F2),
            body: Rgba::rgb(0xE0E5EF),
            text2: Rgba::rgb(0x8A93A3),
            text3: Rgba::rgb(0x6F7787),
            placeholder: Rgba::rgb(0x737B8B),
            muted_icon: Rgba::rgb(0x9AA3B4),
            tile_icon: Rgba::rgb(0xBFCBE6),
            hairline: Rgba::alpha(0xFFFFFF, 0.075),
            titlebar_line: Rgba::alpha(0xFFFFFF, 0.055),
            field: Rgba::alpha(0xFFFFFF, 0.055),
            field_line: Rgba::alpha(0xFFFFFF, 0.085),
            tile: Rgba::alpha(0xFFFFFF, 0.062),
            tile_line: Rgba::alpha(0xFFFFFF, 0.075),
            drop_line: Rgba::alpha(0xFFFFFF, 0.22),
            bubble_in: Rgba::alpha(0xFFFFFF, 0.065),
            bubble_in_line: Rgba::alpha(0xFFFFFF, 0.075),
            badge: Rgba::alpha(0xFFFFFF, 0.075),
            accent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_accent_has_a_name_and_a_way_back() {
        for accent in Accent::ALL {
            assert!(!accent.title().is_empty());
            assert_eq!(Accent::from_id(accent.id()), Some(accent));
        }
    }

    #[test]
    fn the_accent_cycles_and_comes_home() {
        let mut accent = Accent::Blue;
        for _ in 0..Accent::ALL.len() {
            accent = accent.next();
        }
        assert_eq!(accent, Accent::Blue);
    }

    #[test]
    fn the_sample_colours_are_the_ones_we_draw() {
        let tokens = Tokens::of(Accent::Blue);
        assert_eq!(tokens.text, Rgba::rgb(0xE3E8F2));
        assert_eq!(tokens.accent.mid(), Rgba::rgb(0x93B2FF));
        assert!((tokens.window_top.a - 0.70).abs() < f32::EPSILON);
    }
}
