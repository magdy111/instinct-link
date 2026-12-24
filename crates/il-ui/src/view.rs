//! The window's one view. Right to left, as the approved sample draws it: the chat on the right,
//! the files panel on the left, the title bar above both.

use std::path::PathBuf;

use gpui::{
    div, prelude::*, px, svg, Context, ExternalPaths, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, PathPromptOptions, Render, SharedString, Window,
};
use il_core::{
    format,
    layout,
    model::{Direction, Message, SharedFile},
    strings::Strings,
    theme::{Accent, Rgba, Tokens},
    WINDOW_TITLE,
};

use crate::color::to_gpui;

/// The window's own icons, drawn from the same shapes as the approved sample.
mod icon {
    use il_core::model::FileKind;

    pub const BUBBLE: &[u8] = include_bytes!("../assets/icons/bubble.svg");
    pub const PAPERCLIP: &[u8] = include_bytes!("../assets/icons/paperclip.svg");
    pub const ARROW_UP: &[u8] = include_bytes!("../assets/icons/arrow-up.svg");
    pub const ARROW_DOWN: &[u8] = include_bytes!("../assets/icons/arrow-down.svg");
    pub const TRAY_DOWN: &[u8] = include_bytes!("../assets/icons/tray-down.svg");
    pub const DOC: &[u8] = include_bytes!("../assets/icons/doc.svg");
    pub const PHOTO: &[u8] = include_bytes!("../assets/icons/photo.svg");
    pub const WAVEFORM: &[u8] = include_bytes!("../assets/icons/waveform.svg");
    pub const ARCHIVE: &[u8] = include_bytes!("../assets/icons/archive.svg");

    pub fn of(kind: FileKind) -> &'static [u8] {
        match kind {
            FileKind::Document => DOC,
            FileKind::Image => PHOTO,
            FileKind::Audio => WAVEFORM,
            FileKind::Archive => ARCHIVE,
            FileKind::Other => DOC,
        }
    }
}

pub struct LinkView {
    /// The family the machine actually has, resolved once at startup. Asking for a family that
    /// is not there draws no text at all, so the name comes from the system's own list.
    family: Option<String>,
    /// A diagnostic strip: four ways of drawing a word, so a build can show which one works.
    debug_text: bool,
    accent: Accent,
    messages: Vec<Message>,
    files: Vec<SharedFile>,
    draft: String,
    focus: FocusHandle,
}

impl LinkView {
    pub fn new(cx: &mut Context<Self>, family: Option<String>, debug_text: bool) -> LinkView {
        LinkView {
            family,
            debug_text,
            accent: Accent::default(),
            messages: Vec::new(),
            files: Vec::new(),
            draft: String::new(),
            focus: cx.focus_handle(),
        }
    }

    fn cycle_accent(&mut self, cx: &mut Context<Self>) {
        self.accent = self.accent.next();
        cx.notify();
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let text = self.draft.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.messages.push(Message {
            text,
            direction: Direction::Outgoing,
        });
        self.draft.clear();
        cx.notify();
    }

    /// Files chosen on disk, or dropped on the panel, join the list. Milestone one keeps them in
    /// memory: nothing is uploaded anywhere.
    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string());
            self.files.push(SharedFile::new(name, bytes, Direction::Outgoing));
        }
    }

    fn pick_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("اختار ملفات".into()),
        };
        let picked = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                this.update_in(cx, |this, _window, cx| {
                    this.add_paths(paths);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.platform {
            return;
        }
        match event.keystroke.key.as_str() {
            "backspace" => {
                self.draft.pop();
            }
            "enter" => self.send(cx),
            _ => {
                if let Some(typed) = event.keystroke.key_char.as_ref() {
                    self.draft.push_str(typed);
                }
            }
        }
        cx.notify();
    }
}

impl Focusable for LinkView {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for LinkView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::of(self.accent);

        let mut root = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(to_gpui(tokens.wall))
            .text_color(to_gpui(tokens.body));
        // Only ask for the bundled family when the machine really has it.
        if let Some(family) = self.family.clone() {
            root = root.font_family(family);
        }
        root
            .child(self.titlebar(tokens, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.0))
                    // Right to left: the files panel is drawn first, so it sits on the left.
                    .child(self.files_pane(tokens, cx))
                    .child(div().w(px(1.0)).h_full().bg(to_gpui(tokens.hairline)))
                    .child(self.chat_pane(tokens, cx)),
            )
    }
}

impl LinkView {
    fn titlebar(&self, tokens: Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .h(px(layout::TITLEBAR))
            .px(px(26.0))
            .border_b_1()
            .border_color(to_gpui(tokens.titlebar_line))
            // The traffic lights sit on the left of a Mac window; this keeps the title clear.
            .child(div().w(px(74.0)))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(15.0))
                    .rounded(px(7.5))
                    .bg(to_gpui(tokens.accent.mid()))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| this.cycle_accent(cx)),
                    ),
            )
            .child(
                div()
                    .text_size(px(14.5))
                    .text_color(to_gpui(tokens.title_text))
                    .child(WINDOW_TITLE),
            )
    }

    fn chat_pane(&self, tokens: Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        let middle = if self.messages.is_empty() {
            self.empty_state(tokens).into_any_element()
        } else {
            self.thread(tokens).into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .child(div().flex().flex_col().flex_1().min_h(px(0.0)).child(middle))
            .when(self.debug_text, |pane| pane.child(self.debug_strip(tokens)))
            .child(self.composer(tokens, cx))
    }

    /// Four labels drawn four ways: plain, sized, sized and coloured, and sized with the bundled
    /// family. Only ever shown when the binary is started with `--debug-text`.
    fn debug_strip(&self, tokens: Tokens) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(20.0))
            .py(px(8.0))
            .bg(to_gpui(Rgba::alpha(0x000000, 0.35)))
            .child(div().child("plain text"))
            .child(div().text_size(px(16.0)).child("sized text"))
            .child(
                div()
                    .text_size(px(16.0))
                    .text_color(to_gpui(tokens.accent.light()))
                    .child("sized and coloured"),
            )
            .child(
                div()
                    .text_size(px(16.0))
                    .text_color(to_gpui(Rgba::rgb(0xFFFFFF)))
                    .when_some(self.family.clone(), |element, family| element.font_family(family))
                    .child("family text ١٢٣"),
            )
    }

    fn empty_state(&self, tokens: Tokens) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(16.0))
            .px(px(44.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(layout::EMPTY_ORB))
                    .rounded(px(layout::EMPTY_ORB / 2.0))
                    .bg(to_gpui(tokens.accent.mid().with_alpha(0.14)))
                    .border_1()
                    .border_color(to_gpui(Rgba::alpha(0xFFFFFF, 0.11)))
                    .child(
                        svg()
                            .data(icon::BUBBLE)
                            .size(px(34.0))
                            .text_color(to_gpui(tokens.accent.light())),
                    ),
            )
            .child(
                div()
                    .text_size(px(22.0))
                    .text_color(to_gpui(tokens.text))
                    .child(Strings::EMPTY_TITLE),
            )
            .child(
                div()
                    .max_w(px(460.0))
                    .text_size(px(14.0))
                    .text_color(to_gpui(tokens.text2))
                    .child(Strings::EMPTY_SUB),
            )
    }

    fn thread(&self, tokens: Tokens) -> impl IntoElement {
        let mut column = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .gap(px(14.0))
            .px(px(40.0))
            .pt(px(18.0))
            .pb(px(6.0))
            .overflow_hidden();

        for message in &self.messages {
            column = column.child(self.bubble(tokens, message));
        }
        column
    }

    fn bubble(&self, tokens: Tokens, message: &Message) -> impl IntoElement {
        let outgoing = message.direction == Direction::Outgoing;
        let fill = if outgoing {
            tokens.accent.mid().with_alpha(0.22)
        } else {
            tokens.bubble_in
        };
        let line = if outgoing {
            tokens.accent.mid().with_alpha(0.34)
        } else {
            tokens.bubble_in_line
        };
        let ink = if outgoing {
            Rgba::rgb(0xF0F4FC)
        } else {
            tokens.body
        };

        div()
            .flex()
            .w_full()
            .when(outgoing, |element| element.justify_end())
            .child(
                div()
                    .max_w(px(440.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .rounded(px(17.0))
                    .bg(to_gpui(fill))
                    .border_1()
                    .border_color(to_gpui(line))
                    .text_size(px(14.0))
                    .text_color(to_gpui(ink))
                    .child(message.text.clone()),
            )
    }

    fn composer(&self, tokens: Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.draft.is_empty();
        let shown: SharedString = if empty {
            Strings::COMPOSER_PLACEHOLDER.into()
        } else {
            self.draft.clone().into()
        };

        let attach = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(34.0))
            .rounded(px(10.0))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.pick_files(window, cx)),
            )
            .child(
                svg()
                    .data(icon::PAPERCLIP)
                    .size(px(18.0))
                    .text_color(to_gpui(tokens.muted_icon)),
            );

        let send = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(36.0))
            .rounded(px(18.0))
            .bg(to_gpui(tokens.accent.mid()))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.send(cx)),
            )
            .child(
                svg()
                    .data(icon::ARROW_UP)
                    .size(px(18.0))
                    .text_color(to_gpui(Rgba::rgb(0x0B1020))),
            );

        div().px(px(28.0)).pt(px(16.0)).pb(px(22.0)).child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(13.0))
                .py(px(11.0))
                .rounded(px(18.0))
                .bg(to_gpui(tokens.field))
                .border_1()
                .border_color(to_gpui(tokens.field_line))
                .track_focus(&self.focus)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        window.focus(&this.focus, cx);
                        cx.notify();
                    }),
                )
                .on_key_down(cx.listener(Self::on_key))
                // Right to left: the send button sits on the left, the paperclip on the right.
                .child(send)
                .child(
                    div()
                        .flex_1()
                        .text_size(px(14.5))
                        .text_color(to_gpui(if empty { tokens.placeholder } else { tokens.body }))
                        .child(shown),
                )
                .child(attach),
        )
    }

    fn files_pane(&self, tokens: Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        let mut pane = div()
            .flex()
            .flex_col()
            .w(px(layout::FILES_PANEL))
            .h_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(20.0))
                    .pt(px(18.0))
                    .pb(px(12.0))
                    .child(div().flex_1())
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(8.0))
                            .bg(to_gpui(tokens.badge))
                            .text_size(px(11.5))
                            .text_color(to_gpui(tokens.muted_icon))
                            .child(format::arabic_digits(&self.files.len().to_string())),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(to_gpui(tokens.text))
                            .child(Strings::FILES_TITLE),
                    ),
            )
            .child(self.drop_zone(tokens, cx))
            .child(
                div()
                    .px(px(24.0))
                    .pt(px(14.0))
                    .pb(px(8.0))
                    .text_size(px(11.5))
                    .text_color(to_gpui(tokens.text3))
                    .child(Strings::FILES_SECTION),
            );

        if self.files.is_empty() {
            pane = pane.child(
                div()
                    .px(px(24.0))
                    .text_size(px(12.5))
                    .text_color(to_gpui(tokens.text3))
                    .child(Strings::FILES_EMPTY),
            );
        } else {
            for file in &self.files {
                pane = pane.child(self.file_row(tokens, file));
            }
        }

        pane
    }

    fn drop_zone(&self, tokens: Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        let hover_fill = to_gpui(tokens.accent.mid().with_alpha(0.18));
        let rest_fill = to_gpui(tokens.accent.mid().with_alpha(0.07));

        div().px(px(16.0)).pb(px(10.0)).child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(9.0))
                .h(px(layout::DROP_ZONE))
                .w_full()
                .rounded(px(16.0))
                .border_1()
                .border_dashed()
                .border_color(to_gpui(tokens.drop_line))
                .bg(rest_fill)
                // A file dragged in from Finder lights the zone up.
                .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(hover_fill))
                .on_drop(cx.listener(|this, paths: &ExternalPaths, _window, cx| {
                    this.add_paths(paths.0.iter().cloned().collect());
                    cx.notify();
                }))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| this.pick_files(window, cx)),
                )
                .child(
                    svg()
                        .data(icon::TRAY_DOWN)
                        .size(px(28.0))
                        .text_color(to_gpui(tokens.accent.light())),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(to_gpui(Rgba::rgb(0xCDD4E1)))
                        .child(Strings::DROP_TITLE),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(to_gpui(Rgba::rgb(0x7D8695)))
                        .child(Strings::DROP_SUB),
                ),
        )
    }

    fn file_row(&self, tokens: Tokens, file: &SharedFile) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .mx(px(10.0))
            .px(px(16.0))
            .py(px(10.0))
            .rounded(px(11.0))
            // Right to left: the action goes first, so the tile lands on the right.
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.0))
                    .child(
                        svg()
                            .data(icon::ARROW_DOWN)
                            .size(px(17.0))
                            .text_color(to_gpui(Rgba::rgb(0x919BAB))),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .text_color(to_gpui(Rgba::rgb(0xE2E6EE)))
                            .child(file.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(to_gpui(Rgba::rgb(0x7D8695)))
                            .child(file.meta()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(38.0))
                    .rounded(px(10.0))
                    .bg(to_gpui(tokens.tile))
                    .border_1()
                    .border_color(to_gpui(tokens.tile_line))
                    .child(
                        svg()
                            .data(icon::of(file.kind()))
                            .size(px(18.0))
                            .text_color(to_gpui(tokens.tile_icon)),
                    ),
            )
    }
}
