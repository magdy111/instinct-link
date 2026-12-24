//! The Instinct Link binary: register the fonts, open one window, draw it with GPUI.

mod logging;

use gpui::{prelude::*, px, size, App, Bounds, TitlebarOptions, WindowBounds, WindowOptions};
use gpui_platform::application;
use il_core::{layout, WINDOW_TITLE};
use il_ui::{fonts, LinkView};

fn main() {
    logging::install();

    application().run(|cx: &mut App| {
        if let Err(error) = fonts::register(cx) {
            logging::line(&error);
        }

        let bounds = Bounds::centered(
            None,
            size(px(layout::DEFAULT_WIDTH), px(layout::DEFAULT_HEIGHT)),
            cx,
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        cx.open_window(options, |_, cx| cx.new(|cx| LinkView::new(cx)))
            .detach_and_log_err(cx);
        logging::line("window opened");
        cx.activate(true);
    });
}
