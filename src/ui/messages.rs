//! Non-blocking error and success messages (E1 F1 S2).

use std::time::Duration;

use lz_ui::component::alert::Alert;
use lz_ui::component::{ActiveTheme as _, v_flex};
use lz_ui::prelude::*;
use lz_ui::{AnyElement, Context, ElementId, SharedString, TestSupportExt as _, Window, div};

/// How long a message stays visible.
pub const MESSAGE_DURATION: Duration = Duration::from_secs(2);

/// Identifies one shown message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MessageId(u64);

impl MessageId {
    /// The id of the message's element in the message area.
    pub fn element_id(self) -> ElementId {
        ("message", self.0).into()
    }
}

/// Whether a message reports an error or a success.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageKind {
    /// Disappears by itself; the user can also close it earlier.
    Error,
    /// Disappears by itself. A new success message replaces a visible one
    /// with the same `topic` (e.g. `"auto-save"`).
    Success { topic: SharedString },
}

/// One shown message.
#[derive(Clone, Debug)]
pub struct Message {
    id: MessageId,
    kind: MessageKind,
    text: SharedString,
}

impl Message {
    pub fn id(&self) -> MessageId {
        self.id
    }

    pub fn kind(&self) -> &MessageKind {
        &self.kind
    }

    pub fn text(&self) -> &SharedString {
        &self.text
    }
}

/// The message area at the bottom right of the main window. It owns the shown
/// messages, oldest first, and never takes keyboard focus.
#[derive(Default)]
pub struct Messages {
    messages: Vec<Message>,
    next_id: u64,
}

impl Messages {
    pub fn new() -> Self {
        Self::default()
    }

    /// The shown messages, oldest first.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Shows an error message. `text` names the cause.
    pub fn show_error(
        &mut self,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> MessageId {
        let id = self.push(MessageKind::Error, text.into());
        self.close_later(id, cx);
        cx.notify();
        id
    }

    /// Shows a success message for [`MESSAGE_DURATION`].
    pub fn show_success(
        &mut self,
        topic: impl Into<SharedString>,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> MessageId {
        let kind = MessageKind::Success {
            topic: topic.into(),
        };
        self.messages.retain(|message| message.kind != kind);
        let id = self.push(kind, text.into());
        self.close_later(id, cx);
        cx.notify();
        id
    }

    fn close_later(&self, id: MessageId, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MESSAGE_DURATION).await;
            this.update(cx, |this, cx| this.close(id, cx)).ok();
        })
        .detach();
    }

    /// Closes a message; does nothing if it is no longer shown.
    pub fn close(&mut self, id: MessageId, cx: &mut Context<Self>) {
        let count = self.messages.len();
        self.messages.retain(|message| message.id != id);
        if self.messages.len() != count {
            cx.notify();
        }
    }

    fn push(&mut self, kind: MessageKind, text: SharedString) -> MessageId {
        let id = MessageId(self.next_id);
        self.next_id += 1;
        self.messages.push(Message { id, kind, text });
        id
    }

    fn render_message(&self, message: &Message, cx: &mut Context<Self>) -> AnyElement {
        let id = message.id;
        let alert = match message.kind {
            MessageKind::Error => {
                let this = cx.entity().downgrade();
                Alert::error(("alert", id.0), message.text.clone()).on_close(move |_, _, cx| {
                    this.update(cx, |this, cx| this.close(id, cx)).ok();
                })
            }
            MessageKind::Success { .. } => Alert::success(("alert", id.0), message.text.clone()),
        };
        // The alert's tint is translucent; an opaque surface keeps the text
        // readable over the button grid.
        div()
            .id(id.element_id())
            .test_support()
            // Keeps clicks on the message from reaching the button below.
            .occlude()
            .bg(cx.theme().popover)
            .rounded(cx.theme().radius)
            .shadow_md()
            .child(alert)
            .into_any_element()
    }
}

impl Render for Messages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.messages.is_empty() {
            return div().into_any_element();
        }
        div()
            .id("messages")
            .absolute()
            .right_0()
            .bottom_0()
            .w_96()
            .max_w_full()
            .max_h_full()
            .p_4()
            .overflow_y_scroll()
            .child(
                v_flex().gap_2().children(
                    self.messages
                        .iter()
                        .map(|message| self.render_message(message, cx))
                        .collect::<Vec<AnyElement>>(),
                ),
            )
            .into_any_element()
    }
}
