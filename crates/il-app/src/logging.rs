//! One log file, one line per thing that happened. The owner's rule for every app: a log that
//! records what the app did, kept where it can be read and sent.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn path() -> PathBuf {
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Library").join("Logs").join("InstinctLink.log")
}

/// Appends one line, and never takes the app down if the disk says no.
pub fn line(message: &str) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let path = path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{stamp} {message}");
        let _ = file.flush();
    }
}

/// A panic leaves a line behind before the process goes, so a window that never opened is not a
/// mystery the next morning.
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        line(&format!("panic: {info}"));
        previous(info);
    }));
    line("start");
}
