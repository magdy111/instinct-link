//! The window's measurements, taken from the approved sample: a fixed files panel, the chat taking
//! whatever is left, and the smallest window that still holds both without squeezing either.

/// The files panel's width. The sample draws it at 364 points.
pub const FILES_PANEL: f32 = 364.0;
/// The title bar's height.
pub const TITLEBAR: f32 = 56.0;
/// The empty state's circle.
pub const EMPTY_ORB: f32 = 86.0;
/// The drop zone's height in the approved render.
pub const DROP_ZONE: f32 = 250.0;
/// The narrowest the chat column may get before the window refuses to shrink.
pub const MIN_CHAT: f32 = 480.0;
/// The smallest window that holds the sample's proportions.
pub const MIN_WIDTH: f32 = MIN_CHAT + FILES_PANEL + 1.0;
pub const MIN_HEIGHT: f32 = 560.0;
/// The size the window opens at.
pub const DEFAULT_WIDTH: f32 = 1180.0;
pub const DEFAULT_HEIGHT: f32 = 760.0;

/// The two columns, worked out from the window's own width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panes {
    pub chat: f32,
    pub files: f32,
    /// The hairline between them: one point, always there, so the two panes never touch.
    pub divider: f32,
}

impl Panes {
    pub fn of(window_width: f32) -> Panes {
        let width = window_width.max(MIN_WIDTH);
        let divider = 1.0;
        let files = FILES_PANEL.min(width - MIN_CHAT - divider);
        Panes {
            chat: width - files - divider,
            files,
            divider,
        }
    }
}

/// Arabic reads right to left: the chat sits on the right, the files panel on the left. The sample
/// is drawn that way, and the layout mirrors the children rather than the text.
pub const RTL: bool = true;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_columns_fill_the_window_exactly() {
        for width in [MIN_WIDTH, 1180.0, 1600.0, 2400.0] {
            let panes = Panes::of(width);
            assert!((panes.chat + panes.files + panes.divider - width).abs() < 0.01);
        }
    }

    #[test]
    fn the_files_panel_keeps_its_width_on_a_big_window() {
        assert_eq!(Panes::of(1600.0).files, FILES_PANEL);
    }

    #[test]
    fn a_narrow_window_still_leaves_the_chat_its_minimum() {
        let panes = Panes::of(600.0);
        assert_eq!(panes.chat, MIN_CHAT);
    }
}
