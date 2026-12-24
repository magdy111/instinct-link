//! What the window keeps while it is open. Milestone one holds it in memory: there is no network
//! code and no account here yet.

use crate::format;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub text: String,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Document,
    Image,
    Audio,
    Archive,
    Other,
}

impl FileKind {
    pub fn of(name: &str) -> FileKind {
        let extension = name
            .rsplit_once('.')
            .map(|(_, extension)| extension.to_ascii_lowercase())
            .unwrap_or_default();
        match extension.as_str() {
            "pdf" | "doc" | "docx" | "txt" | "rtf" | "md" | "pages" => FileKind::Document,
            "png" | "jpg" | "jpeg" | "heic" | "gif" | "webp" | "tiff" => FileKind::Image,
            "m4a" | "mp3" | "wav" | "aiff" | "flac" => FileKind::Audio,
            "zip" | "rar" | "7z" | "tar" | "gz" => FileKind::Archive,
            _ => FileKind::Other,
        }
    }

    /// The three-letter tag drawn in the file's tile: the design has no icon set of its own yet,
    /// and a real extension reads better than a shape that means nothing.
    pub fn tag(self) -> &'static str {
        match self {
            FileKind::Document => "DOC",
            FileKind::Image => "IMG",
            FileKind::Audio => "AUD",
            FileKind::Archive => "ZIP",
            FileKind::Other => "FILE",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SharedFile {
    pub name: String,
    pub bytes: u64,
    pub direction: Direction,
}

impl SharedFile {
    pub fn new(name: impl Into<String>, bytes: u64, direction: Direction) -> SharedFile {
        SharedFile {
            name: name.into(),
            bytes,
            direction,
        }
    }

    pub fn kind(&self) -> FileKind {
        FileKind::of(&self.name)
    }

    /// "استلمته · ٢٫٤ م.ب"
    pub fn meta(&self) -> String {
        format::file_meta(self.direction == Direction::Incoming, self.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_tells_us_what_kind_of_file_it_is() {
        assert_eq!(FileKind::of("مشروع-دون.pdf"), FileKind::Document);
        assert_eq!(FileKind::of("لقطة-٢٣.PNG"), FileKind::Image);
        assert_eq!(FileKind::of("صوت-الشرح.m4a"), FileKind::Audio);
        assert_eq!(FileKind::of("no-extension"), FileKind::Other);
    }

    #[test]
    fn the_tile_tag_is_short_enough_to_draw() {
        for kind in [
            FileKind::Document,
            FileKind::Image,
            FileKind::Audio,
            FileKind::Archive,
            FileKind::Other,
        ] {
            assert!(kind.tag().len() <= 4);
        }
    }
}
