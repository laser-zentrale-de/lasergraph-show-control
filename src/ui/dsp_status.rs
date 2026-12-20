//! Sending to the DSPs (E2 F2 S1), checking them (E2 F3 S1), and the DSP
//! status indicator with its popover (E2 F3 S2).

use std::collections::HashMap;
use std::time::SystemTime;

use lz_ui::component::button::{Button, ButtonVariants as _};
use lz_ui::component::popover::Popover;
use lz_ui::component::{ActiveTheme as _, h_flex, v_flex};
use lz_ui::prelude::*;
use lz_ui::{
    Anchor, AnyElement, App, Context, ElementId, Entity, FontWeight, Hsla, Role, SharedString,
    Task, TestSupportExt as _, Window, div,
};

use super::messages::Messages;
use crate::dsp;
use crate::model::{Dsp, DspStatus, OverallStatus};

/// The DSPs of the show and the latest check or send result of each. Owns the
/// status indicator in the header.
pub struct DspStatuses {
    dsps: Vec<Dsp>,
    statuses: HashMap<String, DspStatus>,
    /// Increases whenever the DSPs are replaced; older results are ignored.
    generation: u64,
    messages: Entity<Messages>,
}

/// Whether a result comes from a check or a send; only the message differs.
#[derive(Clone, Copy)]
enum Operation {
    Check,
    Send,
}

impl DspStatuses {
    /// Starts without DSPs; error messages go to `messages`.
    pub fn new(messages: Entity<Messages>) -> Self {
        Self {
            dsps: Vec::new(),
            statuses: HashMap::new(),
            generation: 0,
            messages,
        }
    }

    /// The DSPs whose status is shown.
    pub fn dsps(&self) -> &[Dsp] {
        &self.dsps
    }

    /// The latest result of the DSP named `name`.
    pub fn status(&self, name: &str) -> DspStatus {
        self.statuses.get(name).cloned().unwrap_or_default()
    }

    /// The status of all DSPs together, as shown by the dot.
    pub fn overall(&self) -> OverallStatus {
        OverallStatus::of(
            self.dsps
                .iter()
                .map(|dsp| self.statuses.get(&dsp.name).unwrap_or(&DspStatus::Unknown)),
        )
    }

    /// Replaces the DSPs and sends a `reachability_check` to each of them in
    /// parallel. The task finishes when every check has finished.
    pub fn check_all(&mut self, dsps: Vec<Dsp>, cx: &mut Context<Self>) -> Task<()> {
        self.generation += 1;
        self.statuses = dsps
            .iter()
            .map(|dsp| (dsp.name.clone(), DspStatus::Checking))
            .collect();
        self.dsps = dsps;
        cx.notify();
        let checks = self
            .dsps
            .iter()
            .map(|dsp| self.run(dsp, Operation::Check, dsp::check_reachable(dsp), cx))
            .collect();
        join(checks, cx)
    }

    /// Sends the command `lines` to each of `dsps` in parallel. The task
    /// finishes when the send to every DSP has finished.
    pub fn send(&mut self, dsps: &[Dsp], lines: &[String], cx: &mut Context<Self>) -> Task<()> {
        let sends = dsps
            .iter()
            .map(|dsp| {
                let send = dsp::send_command(dsp, lines.to_vec());
                self.run(dsp, Operation::Send, send, cx)
            })
            .collect();
        join(sends, cx)
    }

    fn run(
        &self,
        dsp: &Dsp,
        operation: Operation,
        work: impl Future<Output = Result<(), String>> + 'static,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let generation = self.generation;
        let name = dsp.name.clone();
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.apply(name, operation, result, cx);
                }
            })
            .ok();
        })
    }

    fn apply(
        &mut self,
        name: String,
        operation: Operation,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let status = match result {
            Ok(()) => DspStatus::Ok,
            Err(cause) => {
                let text = match operation {
                    Operation::Check => format!("Couldn’t reach DSP \"{name}\": {cause}."),
                    Operation::Send => format!("Couldn’t send to DSP \"{name}\": {cause}."),
                };
                self.messages
                    .update(cx, |messages, cx| messages.show_error(text, cx));
                DspStatus::failed(cause)
            }
        };
        self.statuses.insert(name, status);
        cx.notify();
    }

    fn render_rows(&self, cx: &App) -> AnyElement {
        let theme = cx.theme();
        if self.dsps.is_empty() {
            return div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child("This show has no DSPs.")
                .into_any_element();
        }
        v_flex()
            .gap_3()
            .children(self.dsps.iter().map(|dsp| {
                let status = self.status(&dsp.name);
                let (result, color) = match &status {
                    DspStatus::Unknown => ("Unknown", theme.muted_foreground),
                    DspStatus::Checking => ("Checking…", theme.muted_foreground),
                    DspStatus::Ok => ("OK", theme.success),
                    DspStatus::Failed { .. } => ("Failed", theme.danger),
                };
                let address = format!("{}:{}", dsp.ip_address, dsp.port);
                v_flex()
                    .id(ElementId::Name(format!("dsp-{}", dsp.name).into()))
                    .test_support()
                    .gap_0p5()
                    .child(
                        h_flex()
                            .gap_4()
                            .justify_between()
                            .child(
                                text("name", dsp.name.clone())
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(text("result", result).flex_none().text_color(color)),
                    )
                    .child(
                        text("address", address)
                            .text_sm()
                            .font_family(theme.mono_font_family.clone())
                            .text_color(theme.muted_foreground),
                    )
                    .when_some(failure(&status), |row, (error, failed_at)| {
                        row.child(text("error", error).text_sm()).child(
                            text("failed-at", format!("Failed at {failed_at}"))
                                .text_sm()
                                .text_color(theme.muted_foreground),
                        )
                    })
            }))
            .into_any_element()
    }
}

impl Render for DspStatuses {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (color, label): (Hsla, &str) = match self.overall() {
            OverallStatus::Ok => (theme.success, "DSP status: all OK"),
            OverallStatus::Failed => (theme.danger, "DSP status: failed"),
            OverallStatus::Unknown => (theme.muted_foreground, "DSP status: unknown"),
        };
        let this = cx.entity();
        Popover::new("dsp-status-popover")
            .anchor(Anchor::TopRight)
            .trigger(
                Button::new("dsp-status")
                    .ghost()
                    .accessibility_label(label)
                    .tooltip("DSP status")
                    .child(div().size_3().rounded_full().bg(color)),
            )
            .content(move |_, _, cx| {
                v_flex()
                    .id("dsp-status-list")
                    .test_support()
                    .role(Role::List)
                    .aria_label("DSPs")
                    .w_72()
                    .max_w_full()
                    .child(this.read(cx).render_rows(cx))
            })
    }
}

/// Text in an observed element whose accessible label is the text itself.
fn text(id: &'static str, text: impl Into<SharedString>) -> impl IntoElement + Styled {
    let text = text.into();
    div()
        .id(id)
        .test_support()
        .aria_label(text.clone())
        .child(text)
}

/// The cause and local time (`HH:MM:SS`) of a failure.
fn failure(status: &DspStatus) -> Option<(String, String)> {
    let DspStatus::Failed { error, failed_at } = status else {
        return None;
    };
    Some((error.clone(), local_time(*failed_at)))
}

fn local_time(time: SystemTime) -> String {
    jiff::Timestamp::try_from(time)
        .map(|timestamp| {
            timestamp
                .to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%H:%M:%S")
                .to_string()
        })
        .unwrap_or_default()
}

/// A task that finishes when every one of `tasks` has finished.
fn join(tasks: Vec<Task<()>>, cx: &mut Context<DspStatuses>) -> Task<()> {
    cx.spawn(async move |_, _| {
        for task in tasks {
            task.await;
        }
    })
}
