//! Where the token lives: the macOS Keychain. Never a file beside the app, never the source, never
//! a message in the conversation it reads.

use crate::TransportError;

/// The Keychain entry's service and account. One entry, one repository's token.
pub const SERVICE: &str = "com.instinct.link";
pub const ACCOUNT: &str = "github-token";

/// A developer's escape hatch for local runs; the window itself always uses the Keychain.
pub const ENVIRONMENT: &str = "INSTINCT_LINK_TOKEN";

/// The token this build should use: the environment when a developer set one, otherwise the
/// Keychain, otherwise nothing and the window says so.
pub fn token() -> Result<String, TransportError> {
    if let Ok(value) = std::env::var(ENVIRONMENT) {
        if !value.trim().is_empty() {
            return Ok(value);
        }
    }
    load()?.ok_or(TransportError::NotConfigured)
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{ACCOUNT, SERVICE};
    use crate::TransportError;
    use security_framework::passwords::{
        delete_generic_password, get_generic_password, set_generic_password,
    };

    pub fn save(token: &str) -> Result<(), TransportError> {
        set_generic_password(SERVICE, ACCOUNT, token.as_bytes()).map_err(|error| {
            TransportError::Refused {
                status: 0,
                detail: format!("keychain write: {error}"),
            }
        })
    }

    /// `None` when nothing is saved yet, which is the normal state before the first setup.
    pub fn load() -> Result<Option<String>, TransportError> {
        match get_generic_password(SERVICE, ACCOUNT) {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).to_string())),
            Err(_) => Ok(None),
        }
    }

    pub fn delete() -> Result<(), TransportError> {
        let _ = delete_generic_password(SERVICE, ACCOUNT);
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use crate::TransportError;

    /// Windows gets its own credential store when the Windows build starts; until then the seam
    /// says so plainly instead of pretending to keep a secret.
    pub fn save(_token: &str) -> Result<(), TransportError> {
        Err(TransportError::Refused {
            status: 0,
            detail: "no credential store on this platform yet".into(),
        })
    }

    pub fn load() -> Result<Option<String>, TransportError> {
        Ok(None)
    }

    pub fn delete() -> Result<(), TransportError> {
        Ok(())
    }
}

pub use platform::{delete, load, save};
