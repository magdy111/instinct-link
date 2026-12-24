//! The window's one view. Right to left, as the approved sample draws it: the chat on the right,
//! the files panel on the left, the title bar above both.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    div, prelude::*, px, svg, AnyElement, Context, ExternalPaths, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, PathPromptOptions, Render, SharedString, Window,
};
use il_core::{
    format,
    layout,
    model::{Delivery, Direction, Message, SharedFile},
    strings::Strings,
    theme::{Accent, Rgba, Tokens},
    WINDOW_TITLE,
};
use il_transport::{github::GitHub, keychain, Repo, Transport, TransportError};

use crate::color::to_gpui;

/// How often the window asks the repository whether anything has arrived. The other side reads the
/// repository when it comes up rather than the moment a message lands, so this is about noticing,
/// not about being quick.
const POLL_EVERY: Duration = Duration::from_secs(20);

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
    accent: Accent,
    messages: Vec<Message>,
    files: Vec<SharedFile>,
    /// The path each file in `files` came from, index for index. Only the app can read the disk,
    /// and only the path can be uploaded, so the two lists are kept in step.
    file_paths: Vec<Option<PathBuf>>,
    draft: String,
    focus: FocusHandle,
    /// The channel, when this build holds a token for it. `None` means nothing leaves the machine,
    /// and the window says so in words instead of pretending.
    transport: Option<Arc<dyn Transport>>,
    /// The conversation this window reads and writes: one issue in the repository.
    thread: u64,
    /// One sentence at the top of the chat when something needs saying.
    notice: Option<String>,
    /// The newest message id this window has seen, which is how the next poll knows what is new.
    last_seen: Option<u64>,
    /// One poll at a time, however many times the window is woken.
    polling: bool,
    /// True while the token field is open.
    signing_in: bool,
    token: String,
    sign_focus: FocusHandle,
}

impl LinkView {
    pub fn new(cx: &mut Context<Self>, family: Option<String>) -> LinkView {
        LinkView::with_transport(cx, family, None)
    }

    /// The same window with a channel behind it, or without one.
    pub fn with_transport(
        cx: &mut Context<Self>,
        family: Option<String>,
        transport: Option<Arc<dyn Transport>>,
    ) -> LinkView {
        LinkView {
            family,
            accent: Accent::default(),
            messages: Vec::new(),
            files: Vec::new(),
            file_paths: Vec::new(),
            draft: String::new(),
            focus: cx.focus_handle(),
            transport,
            thread: 1,
            notice: None,
            last_seen: None,
            polling: false,
            signing_in: false,
            token: String::new(),
            sign_focus: cx.focus_handle(),
        }
    }

    fn cycle_accent(&mut self, cx: &mut Context<Self>) {
        self.accent = self.accent.next();
        cx.notify();
    }

    /// A message the person wrote. It joins the conversation at once, and the channel hears about
    /// it next: a window that waits for the network before showing its own words feels broken.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.draft.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.draft.clear();
        self.messages.push(Message::typed(text));
        let index = self.messages.len() - 1;
        self.deliver(index, window, cx);
    }

    /// Hand one written message to the channel, or say in words why it cannot go.
    fn deliver(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(transport) = self.transport.clone() else {
            if let Some(message) = self.messages.get_mut(index) {
                message.delivery = Delivery::NotSent;
            }
            self.notice = Some(Strings::SIGN_IN_NEEDED.to_string());
            cx.notify();
            return;
        };

        let thread = self.thread;
        let body = self.messages[index].text.clone();
        self.messages[index].delivery = Delivery::Waiting;
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            // The network is slow and the window is not: the call happens off the drawing thread.
            let result = cx
                .background_executor()
                .spawn(async move { transport.send(thread, &body) })
                .await;
            this.update_in(cx, |this, _window, cx| this.settled(index, result, cx))
                .ok();
        })
        .detach();
    }

    fn settled(
        &mut self,
        index: usize,
        result: Result<il_transport::Message, TransportError>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(_) => {
                if let Some(message) = self.messages.get_mut(index) {
                    message.delivery = Delivery::Sent;
                }
                self.notice = None;
            }
            Err(error) => {
                if let Some(message) = self.messages.get_mut(index) {
                    message.delivery = Delivery::NotSent;
                }
                self.notice = Some(error.user_message());
            }
        }
        cx.notify();
    }

    /// Files chosen on disk, or dropped on the panel, join the list and go up next.
    fn add_paths(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.files.len();
        for path in paths {
            let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string());
            self.files.push(SharedFile::new(name, bytes, Direction::Outgoing));
            self.file_paths.push(Some(path));
        }
        for index in first..self.files.len() {
            self.upload(index, window, cx);
        }
    }

    /// Put one file in the conversation's folder, or say in words why it stayed here.
    fn upload(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.file_paths.get(index).cloned().flatten() else {
            return;
        };
        let Some(transport) = self.transport.clone() else {
            self.notice = Some(Strings::SIGN_IN_NEEDED.to_string());
            cx.notify();
            return;
        };

        let thread = self.thread;
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { transport.upload_file(thread, &path) })
                .await;
            this.update_in(cx, |this, _window, cx| {
                match result {
                    Ok(_) => {
                        if let Some(file) = this.files.get_mut(index) {
                            file.uploaded = true;
                        }
                        this.notice = None;
                    }
                    Err(error) => {
                        this.notice = Some(error.user_message());
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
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
                this.update_in(cx, |this, window, cx| {
                    this.add_paths(paths, window, cx);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.platform {
            return;
        }
        match event.keystroke.key.as_str() {
            "backspace" => {
                self.draft.pop();
            }
            "enter" => self.send(window, cx),
            _ => {
                if let Some(typed) = event.keystroke.key_char.as_ref() {
                    self.draft.push_str(typed);
                }
            }
        }
        cx.notify();
    }

    /// The token field: typed into, never shown, saved to the Keychain on Enter.
    fn on_token_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "backspace" => {
                self.token.pop();
            }
            "enter" => {
                self.save_token(window, cx);
                return;
            }
            "escape" => {
                self.token.clear();
                self.signing_in = false;
            }
            _ => {
                if let Some(typed) = event.keystroke.key_char.as_ref() {
                    self.token.push_str(typed);
                }
            }
        }
        cx.notify();
    }

    /// Ask the repository for what has arrived, and keep asking while the window is open.
    pub fn start_polling(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.polling {
            return;
        }
        let Some(transport) = self.transport.clone() else {
            return;
        };
        self.polling = true;
        let thread = self.thread;

        cx.spawn_in(window, async move |this, cx| loop {
            let cursor = match this.update(cx, |view, _| view.last_seen) {
                Ok(cursor) => cursor,
                Err(_) => break, // the window is gone
            };
            let transport = transport.clone();
            let arrived = cx
                .background_executor()
                .spawn(async move { transport.fetch_new(thread, cursor) })
                .await;
            if this
                .update(cx, |view, cx| view.absorb(arrived, cx))
                .is_err()
            {
                break;
            }
            cx.background_executor().timer(POLL_EVERY).await;
        })
        .detach();
    }

    /// Take one poll's worth of messages into the conversation.
    fn absorb(
        &mut self,
        arrived: Result<Vec<il_transport::Message>, TransportError>,
        cx: &mut Context<Self>,
    ) {
        match arrived {
            Ok(messages) => {
                for message in messages {
                    if let Some(cursor) = self.last_seen {
                        if message.id <= cursor {
                            continue;
                        }
                    }
                    self.last_seen = Some(message.id);

                    if message.from_me {
                        // Our own message coming back: the window already shows it, so this is
                        // the moment it is known to have landed, not a second copy of it.
                        if let Some(local) = self.messages.iter_mut().find(|local| {
                            local.direction == Direction::Outgoing
                                && local.text == message.body
                                && local.delivery != Delivery::Sent
                        }) {
                            local.delivery = Delivery::Sent;
                        }
                    } else {
                        self.messages.push(Message::arrived(message.body));
                    }
                }
                self.notice = None;
            }
            Err(error) => {
                self.notice = Some(error.user_message());
            }
        }
        cx.notify();
    }

    /// The person's own token, from their own hands: the app never carries one in its source and
    /// never asks for it in a message.
    fn save_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let token = self.token.trim().to_string();
        if token.is_empty() {
            return;
        }
        match keychain::save(&token) {
            Ok(()) => {
                self.transport = Some(Arc::new(GitHub::new(
                    Repo::new(il_core::DATA_REPO_OWNER, il_core::DATA_REPO_NAME),
                    token,
                )));
                self.token.clear();
                self.signing_in = false;
                self.notice = Some(Strings::SIGN_IN_SAVED.to_string());

                // Anything written or dropped while there was no token goes out now.
                let waiting: Vec<usize> = self
                    .messages
                    .iter()
                    .enumerate()
                    .filter(|(_, message)| {
                        message.direction == Direction::Outgoing && message.delivery == Delivery::NotSent
                    })
                    .map(|(index, _)| index)
                    .collect();
                for index in waiting {
                    self.deliver(index, window, cx);
                }
                let pending: Vec<usize> = self
                    .files
                    .iter()
                    .enumerate()
                    .filter(|(_, file)| !file.uploaded)
                    .map(|(index, _)| index)
                    .collect();
                for index in pending {
                    self.upload(index, window, cx);
                }

                // And from now on, listen.
                self.start_polling(window, cx);
            }
            Err(error) => {
                self.notice = Some(error.user_message());
            }
        }
        cx.notify();
    }

    /// What the photographed build shows: one message typed and one file dropped, both through the
    /// same two paths a person's hands use. With no token they land in the list and say, in words,
    /// that they have not gone anywhere yet.
    pub fn demonstrate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = std::env::temp_dir().join("instinct-link-demo");
        let _ = std::fs::create_dir_all(&folder);
        let path = folder.join("خطة-الأسبوع.pdf");
        let _ = std::fs::write(&path, vec![0u8; 2_400_000]);

        self.draft = "جاهز يا سوزي، ابعتلي آخر نسخة من الخطة.".to_string();
        self.send(window, cx);
        self.add_paths(vec![path], window, cx);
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
            .when(self.notice.is_some() || self.signing_in, |pane| {
                pane.child(self.notice_bar(tokens, cx))
            })
            .child(div().flex().flex_col().flex_1().min_h(px(0.0)).child(middle))
            .child(self.composer(tokens, cx))
    }

    /// One line at the top of the chat: what the window cannot do yet, and the way to fix it.
    fn notice_bar(&self, tokens: Tokens, cx: &mut Context<Self>) -> AnyElement {
        let mut bar = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .mx(px(28.0))
            .mt(px(14.0))
            .px(px(14.0))
            .py(px(10.0))
            .rounded(px(12.0))
            .bg(to_gpui(tokens.accent.mid().with_alpha(0.12)))
            .border_1()
            .border_color(to_gpui(tokens.accent.mid().with_alpha(0.32)));

        if self.signing_in {
            // The field shows dots, never the token itself.
            let shown = if self.token.is_empty() {
                Strings::SIGN_IN_PROMPT.to_string()
            } else {
                "•".repeat(self.token.len())
            };
            let ink = if self.token.is_empty() {
                tokens.placeholder
            } else {
                tokens.body
            };
            bar = bar
                .track_focus(&self.sign_focus)
                .on_key_down(cx.listener(Self::on_token_key))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        window.focus(&this.sign_focus, cx);
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.5))
                        .text_color(to_gpui(ink))
                        .child(shown),
                );
        } else {
            bar = bar
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.5))
                        .text_color(to_gpui(tokens.text2))
                        .child(self.notice.clone().unwrap_or_default()),
                )
                .child(
                    div()
                        .px(px(11.0))
                        .py(px(5.0))
                        .rounded(px(8.0))
                        .bg(to_gpui(tokens.accent.mid()))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(to_gpui(Rgba::rgb(0x0B1020)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                this.signing_in = true;
                                window.focus(&this.sign_focus, cx);
                                cx.notify();
                            }),
                        )
                        .child(Strings::SIGN_IN),
                );
        }

        bar.into_any_element()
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

        // A reply arrives when the other side next reads the repository, so the window never
        // promises that it is coming this second. Only worth saying once something has landed.
        let waiting_on_a_reply = self
            .messages
            .last()
            .map(|message| {
                message.direction == Direction::Outgoing && message.delivery == Delivery::Sent
            })
            .unwrap_or(false);
        if waiting_on_a_reply {
            column = column.child(
                div()
                    .text_size(px(11.5))
                    .text_color(to_gpui(tokens.text3))
                    .child(Strings::REPLY_MAY_TAKE_A_WHILE),
            );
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

        let mut bubble = div()
            .max_w(px(440.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(px(17.0))
            .bg(to_gpui(fill))
            .border_1()
            .border_color(to_gpui(line))
            .text_size(px(14.0))
            .text_color(to_gpui(ink))
            .child(message.text.clone());

        // A bubble that has not landed says so, in small print, instead of looking sent.
        if let Some(note) = message.note() {
            bubble = bubble.child(
                div()
                    .pt(px(4.0))
                    .text_size(px(11.0))
                    .text_color(to_gpui(tokens.text3))
                    .child(note),
            );
        }

        div()
            .flex()
            .w_full()
            .when(outgoing, |element| element.justify_end())
            .child(bubble)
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
                cx.listener(|this, _, window, cx| this.send(window, cx)),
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
                .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    this.add_paths(paths.0.iter().cloned().collect(), window, cx);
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
                            .child(file.line()),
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
