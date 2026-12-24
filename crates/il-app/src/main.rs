//! The Instinct Link binary: register the fonts, open one window, draw it with GPUI.

mod logging;

use std::time::Duration;

use gpui::{prelude::*, px, size, App, Bounds, TitlebarOptions, WindowBounds, WindowOptions};
use gpui_platform::application;
use il_core::{layout, WINDOW_TITLE};
use il_ui::{fonts, LinkView};

/// `--smoke <milliseconds>`: open the window, then close it by itself. Used by the build that
/// photographs the window on a runner, so nothing is left running after the picture is taken.
fn flag(name: &str) -> bool {
    std::env::args().skip(1).any(|argument| argument == name)
}

fn smoke_millis() -> Option<u64> {
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == "--smoke" {
            return args.next().and_then(|value| value.parse().ok());
        }
    }
    None
}

fn main() {
    logging::install();

    if let Some(millis) = smoke_millis() {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(millis));
            logging::line("smoke run finished");
            std::process::exit(0);
        });
    }

    application().run(|cx: &mut App| {
        if let Err(error) = fonts::register(cx) {
            logging::line(&error);
        }
        // Ask the machine which families it really has, and draw with one of those.
        let names = cx.text_system().all_font_names();
        let family = fonts::resolve(&names);
        logging::line(&format!(
            "families: {} in total; plex-like: {:?}",
            names.len(),
            fonts::candidates(&names)
        ));
        logging::line(&format!("drawing with the family {family:?}"));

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

        let window_family = family.clone();
        let debug_text = flag("--debug-text");
        let opened = cx.open_window(options, move |_, cx| {
            let family = window_family.clone();
            cx.new(|cx| LinkView::new(cx, family, debug_text))
        });
        logging::line("window opened");
        cx.activate(true);

        // A window that never draws again may never upload its glyphs. On a runner there is no
        // mouse to wake it, so the smoke run asks for a few more frames itself.
        cx.spawn(async move |cx| {
            if let Ok(handle) = opened.await {
                for _ in 0..16 {
                    cx.background_executor()
                        .timer(Duration::from_millis(700))
                        .await;
                    handle.update(cx, |_, window, _| window.refresh()).ok();
                }
            }
        })
        .detach();
    });
}
