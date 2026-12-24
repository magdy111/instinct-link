//! The Link's one network seam.
//!
//! The channel is a private repository on GitHub: one issue per conversation, one comment per
//! message, uploaded files beside them under `files/<thread>/`. Issues give threads, order and
//! timestamps for free, and two writers never fight over one file the way they would over a single
//! document both sides rewrite.
//!
//! Every comment there is written by one GitHub account, so a message's author says nothing about
//! whose voice it is in; the other side signs its own with a mark, and [`github::read_body`] strips
//! it before the window ever sees the words.
//!
//! Everything the window needs from the network is three verbs, so the day the channel changes the
//! window does not: [`Transport::send`], [`Transport::fetch_new`] and [`Transport::upload_file`].

pub mod github;
pub mod keychain;

use std::fmt;
use std::path::Path;

use il_core::strings::Strings;

/// The most one file may weigh. GitHub refuses larger uploads through the contents API, so the
/// limit is stated here once and the window says it in words instead of failing mid-upload.
pub const MAX_FILE_BYTES: u64 = 25 * 1024 * 1024;

/// Where the data lives: the owner's private repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    pub owner: String,
    pub name: String,
}

impl Repo {
    pub fn new(owner: impl Into<String>, name: impl Into<String>) -> Self {
        Repo {
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// `owner/name`, the way every GitHub path wants it.
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

/// One message in a conversation, as the channel stores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The channel's own id. Monotonic, so it doubles as the cursor for [`Transport::fetch_new`].
    pub id: u64,
    pub body: String,
    /// True when this build wrote it, false when it came back from the other side.
    pub from_me: bool,
    /// The channel's timestamp, ISO 8601 as it arrives. The window formats it for reading.
    pub created_at: String,
}

/// A file that now lives in the repository, and the link a message can point at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub url: String,
    pub bytes: u64,
}

/// The three things the window may ask of the network.
pub trait Transport: Send + Sync {
    /// Post a message into a conversation.
    fn send(&self, thread: u64, body: &str) -> Result<Message, TransportError>;

    /// Every message newer than `after`, oldest first. `None` means the whole conversation.
    fn fetch_new(&self, thread: u64, after: Option<u64>) -> Result<Vec<Message>, TransportError>;

    /// Put a file in the conversation's folder and hand back its link.
    fn upload_file(&self, thread: u64, path: &Path) -> Result<Attachment, TransportError>;
}

/// What can go wrong, kept as data so the window can decide what to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportError {
    /// No token saved yet: the app has nothing to read the repository with.
    NotConfigured,
    /// The network did not answer.
    Offline(String),
    /// The channel answered and said no.
    Refused { status: u16, detail: String },
    /// The file is over [`MAX_FILE_BYTES`], and no upload was attempted.
    FileTooLarge { name: String, bytes: u64 },
    /// The file the window asked to upload is not on this machine.
    FileMissing { path: String },
}

impl TransportError {
    /// The sentence the window shows. Arabic, no jargon, and never a raw status code.
    pub fn user_message(&self) -> String {
        match self {
            TransportError::NotConfigured => Strings::TRANSPORT_NO_TOKEN.to_string(),
            TransportError::Offline(_) => Strings::TRANSPORT_OFFLINE.to_string(),
            TransportError::Refused { status, .. } if *status == 401 || *status == 403 => {
                Strings::TRANSPORT_FORBIDDEN.to_string()
            }
            TransportError::Refused { .. } => Strings::TRANSPORT_FAILED.to_string(),
            TransportError::FileTooLarge { name, .. } => {
                format!("{} {}", Strings::TRANSPORT_FILE_TOO_LARGE, name)
            }
            TransportError::FileMissing { path } => {
                format!("{} {}", Strings::TRANSPORT_FILE_MISSING, path)
            }
        }
    }
}

impl fmt::Display for TransportError {
    /// For the log, not for the window: the window uses [`TransportError::user_message`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransportError::NotConfigured => write!(f, "no token configured"),
            TransportError::Offline(detail) => write!(f, "offline: {detail}"),
            TransportError::Refused { status, detail } => write!(f, "refused {status}: {detail}"),
            TransportError::FileTooLarge { name, bytes } => {
                write!(f, "file too large: {name} ({bytes} bytes)")
            }
            TransportError::FileMissing { path } => write!(f, "file missing: {path}"),
        }
    }
}

impl std::error::Error for TransportError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_owner_slash_name() {
        assert_eq!(Repo::new("magdy111", "instinct-link-data").slug(), "magdy111/instinct-link-data");
    }

    #[test]
    fn every_error_has_an_arabic_sentence_and_no_status_code() {
        let errors = [
            TransportError::NotConfigured,
            TransportError::Offline("dns".into()),
            TransportError::Refused { status: 403, detail: "nope".into() },
            TransportError::Refused { status: 500, detail: "boom".into() },
            TransportError::FileTooLarge { name: "video.mov".into(), bytes: 30_000_000 },
            TransportError::FileMissing { path: "/tmp/gone".into() },
        ];
        for error in errors {
            let text = error.user_message();
            assert!(text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)), "{text}");
            assert!(!text.contains("403") && !text.contains("500"), "{text}");
        }
    }

    #[test]
    fn the_limit_is_the_one_github_gives_us() {
        assert_eq!(MAX_FILE_BYTES, 25 * 1024 * 1024);
    }
}
