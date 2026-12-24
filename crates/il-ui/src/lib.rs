//! The window: the title bar, the chat column and the files panel, in the order the approved
//! sample draws them. GPUI does the drawing; every measurement and colour comes from `il-core`.

pub mod color;
pub mod fonts;
pub mod view;

pub use view::LinkView;
