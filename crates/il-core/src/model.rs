//! What the window keeps while it is open: the conversation, the files, and how far each of them
//! has got. Nothing here knows how a message travels, only whether it did.

use crate::format;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Incoming,
    Outgoing,
}

/// How far a message has got. Until the app has a token of its own, a message is kept and marked,
/// never quietly treated as sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// In the channel.
    Sent,
    /// On its way.
    Waiting,
    /// Written, kept on this machine, and not in the channel yet.
    NotSent,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub text: String,
    pub direction: Direction,
    pub delivery: Delivery,
}

impl Message {
    pub fn typed(text: impl Into<String>) -> Message {
        Message {
            text: text.into(),
            direction: Direction::Outgoing,
            delivery: Delivery::Waiting,
        }
    }

    pub fn arrived(text: impl Into<String>) -> Message {
        Message {
            text: text.into(),
            direction: Direction::Incoming,
            delivery: Delivery::Sent,
        }
    }

    /// The small line under a bubble that has not landed yet, if any.
    pub fn note(&self) -> Option<&'static str> {
        match self.delivery {
            Delivery::Sent => None,
            Delivery::Waiting => Some(crate::strings::Strings::SENDING),
            Delivery::NotSent => Some(crate::strings::Strings::NOT_SENT),
        }
    }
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
    /// True once the file is in the channel. Until then the row says so.
    pub uploaded: bool,
}

impl SharedFile {
    pub fn new(name: impl Into<String>, bytes: u64, direction: Direction) -> SharedFile {
        SharedFile {
            name: name.into(),
            bytes,
            direction,
            uploaded: false,
        }
    }

    /// The one line under the name: who sent it, how big, and whether it has gone anywhere.
    pub fn line(&self) -> String {
        let meta = self.meta();
        if self.uploaded {
            meta
        } else {
            format!("{} · {}", meta, crate::strings::Strings::NOT_UPLOADED)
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
