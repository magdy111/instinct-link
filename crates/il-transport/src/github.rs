//! The GitHub implementation of the seam: issues for conversations, comments for messages, the
//! contents API for files.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use base64::Engine as _;
use serde_json::{json, Value};

use crate::{Attachment, Message, Repo, Transport, TransportError, MAX_FILE_BYTES};

const API: &str = "https://api.github.com";

/// One repository, spoken to over the REST API with a token that reaches that repository and
/// nothing else.
pub struct GitHub {
    repo: Repo,
    token: String,
    api: String,
    /// The account the token belongs to, asked for once. It is how a comment is known to be ours.
    login: OnceLock<String>,
    agent: ureq::Agent,
}

impl GitHub {
    pub fn new(repo: Repo, token: impl Into<String>) -> Self {
        GitHub {
            repo,
            token: token.into(),
            api: API.to_string(),
            login: OnceLock::new(),
            agent: ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout(Duration::from_secs(30))
                .user_agent(concat!("InstinctLink/", env!("CARGO_PKG_VERSION")))
                .build(),
        }
    }

    /// Point the same client at another host. Only tests use this, to talk to a local stand-in
    /// instead of the real API.
    pub fn with_api_base(mut self, base: impl Into<String>) -> Self {
        self.api = base.into().trim_end_matches('/').to_string();
        self
    }

    /// A plain read, for the few places that look before they leap.
    pub fn get_json(&self, path: &str) -> Result<Value, TransportError> {
        self.request("GET", &format!("{}{}", self.api, path), None)
    }

    /// The token's account, resolved once per client.
    fn me(&self) -> Result<&str, TransportError> {
        if let Some(login) = self.login.get() {
            return Ok(login.as_str());
        }
        let value = self.get_json("/user")?;
        let login = value["login"].as_str().unwrap_or_default().to_string();
        if login.is_empty() {
            return Err(TransportError::Refused {
                status: 401,
                detail: "the token belongs to no account".into(),
            });
        }
        let _ = self.login.set(login);
        Ok(self.login.get().map(String::as_str).unwrap_or_default())
    }

    fn request(
        &self,
        method: &str,
        url: &str,
        body: Option<Value>,
    ) -> Result<Value, TransportError> {
        let mut request = self
            .agent
            .request(method, url)
            .set("Accept", "application/vnd.github+json")
            .set("X-GitHub-Api-Version", "2022-11-28");
        if !self.token.is_empty() {
            request = request.set("Authorization", &format!("Bearer {}", self.token));
        }

        let response = match body {
            Some(value) => request.send_json(value),
            None => request.call(),
        };

        let response = match response {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                return Err(TransportError::Refused {
                    status,
                    detail: response.into_string().unwrap_or_default(),
                })
            }
            Err(ureq::Error::Transport(transport)) => {
                return Err(TransportError::Offline(transport.to_string()))
            }
        };

        let text = response
            .into_string()
            .map_err(|error| TransportError::Offline(error.to_string()))?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        // Status 0 means "an answer arrived and it was not the JSON we asked for".
        serde_json::from_str(&text).map_err(|error| TransportError::Refused {
            status: 0,
            detail: format!("unreadable answer: {error}"),
        })
    }
}

impl Transport for GitHub {
    fn send(&self, thread: u64, body: &str) -> Result<Message, TransportError> {
        let url = format!(
            "{}/repos/{}/issues/{}/comments",
            self.api,
            self.repo.slug(),
            thread
        );
        let value = self.request("POST", &url, Some(json!({ "body": body })))?;
        Ok(Message {
            id: value["id"].as_u64().unwrap_or(0),
            body: value["body"].as_str().unwrap_or(body).to_string(),
            from_me: true,
            created_at: value["created_at"].as_str().unwrap_or_default().to_string(),
        })
    }

    fn fetch_new(&self, thread: u64, after: Option<u64>) -> Result<Vec<Message>, TransportError> {
        let me = self.me()?.to_string();
        let mut messages = Vec::new();

        // Oldest first, a hundred at a time, until the page comes back short. The cursor is the
        // comment id, not a clock: two machines never have to agree on the time.
        for page in 1..=10u32 {
            let url = format!(
                "{}/repos/{}/issues/{}/comments?per_page=100&sort=created&direction=asc&page={}",
                self.api,
                self.repo.slug(),
                thread,
                page
            );
            let value = self.request("GET", &url, None)?;
            let items = value.as_array().cloned().unwrap_or_default();
            let count = items.len();

            for item in items {
                let id = item["id"].as_u64().unwrap_or(0);
                if let Some(cursor) = after {
                    if id <= cursor {
                        continue;
                    }
                }
                let login = item["user"]["login"].as_str().unwrap_or_default();
                messages.push(Message {
                    id,
                    body: item["body"].as_str().unwrap_or_default().to_string(),
                    from_me: login.eq_ignore_ascii_case(&me),
                    created_at: item["created_at"].as_str().unwrap_or_default().to_string(),
                });
            }

            if count < 100 {
                break;
            }
        }

        messages.sort_by_key(|message| message.id);
        Ok(messages)
    }

    fn upload_file(&self, thread: u64, path: &Path) -> Result<Attachment, TransportError> {
        let shown = path.display().to_string();
        let metadata =
            std::fs::metadata(path).map_err(|_| TransportError::FileMissing { path: shown.clone() })?;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .filter(|name| !name.is_empty())
            .ok_or(TransportError::FileMissing { path: shown.clone() })?;

        // Say no before reading a byte, so a huge file costs nothing but the answer.
        if metadata.len() > MAX_FILE_BYTES {
            return Err(TransportError::FileTooLarge {
                name,
                bytes: metadata.len(),
            });
        }

        let bytes =
            std::fs::read(path).map_err(|_| TransportError::FileMissing { path: shown.clone() })?;
        let url = format!(
            "{}/repos/{}/contents/files/{}/{}",
            self.api,
            self.repo.slug(),
            thread,
            encode_segment(&name)
        );
        let mut payload = json!({
            "message": format!("file: {name}"),
            "content": base64::engine::general_purpose::STANDARD.encode(&bytes),
        });

        match self.request("PUT", &url, Some(payload.clone())) {
            Ok(value) => attachment_from(value, name, metadata.len()),
            Err(TransportError::Refused { status: 422, .. }) => {
                // The name is taken: the API wants the sha of what it holds before it overwrites.
                let existing = self.request("GET", &url, None)?;
                let sha = existing["sha"].as_str().unwrap_or_default().to_string();
                if sha.is_empty() {
                    return Err(TransportError::Refused {
                        status: 422,
                        detail: "the file is already there and has no sha".into(),
                    });
                }
                payload["sha"] = json!(sha);
                let value = self.request("PUT", &url, Some(payload))?;
                attachment_from(value, name, metadata.len())
            }
            Err(error) => Err(error),
        }
    }
}

fn attachment_from(value: Value, name: String, bytes: u64) -> Result<Attachment, TransportError> {
    let content = &value["content"];
    let url = content["download_url"]
        .as_str()
        .or_else(|| content["html_url"].as_str())
        .unwrap_or_default()
        .to_string();
    if url.is_empty() {
        return Err(TransportError::Refused {
            status: 0,
            detail: "the upload answer had no link".into(),
        });
    }
    Ok(Attachment { name, url, bytes })
}

/// One path segment, percent-encoded, so a name with a space or an Arabic letter survives the trip.
fn encode_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_with_a_space_and_an_arabic_letter_survives_the_path() {
        assert_eq!(encode_segment("notes 1.txt"), "notes%201.txt");
        assert_eq!(encode_segment("ملف.pdf"), "%D9%85%D9%84%D9%81.pdf");
    }
}
