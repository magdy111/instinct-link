//! Everything the window shows that is not a pixel: the panes' widths, the colours, the words and
//! the way a file size is written in Arabic. Kept free of any UI or OS dependency so it builds and
//! tests on a plain machine with no window server.

pub mod format;
pub mod layout;
pub mod model;
pub mod strings;
pub mod theme;

/// The product name, in one place: the bundle, the window title and the about text all read it.
pub const APP_NAME: &str = "Instinct Link";

/// The window title, as asked for: the app's name, not the page's.
pub const WINDOW_TITLE: &str = APP_NAME;

/// Where the conversations live: one private repository per person, holding that person's issues
/// and files and nothing else. The app's token reaches this repository only.
pub const DATA_REPO_OWNER: &str = "magdy111";
pub const DATA_REPO_NAME: &str = "instinct-link-data";
