//! The main window (E1 F1 S1), the operating mode (E1 F2 S1), and the button
//! grid (E3 F1).

use std::collections::HashSet;

use lz_ui::component::menu::AppMenuBar;
use lz_ui::component::switch::Switch;
use lz_ui::component::{ActiveTheme as _, Colorize as _, h_flex, v_flex};
use lz_ui::prelude::*;
use lz_ui::{
    AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight, Hsla,
    Pixels, Role, SharedString, Size, TITLE_FONT_FAMILY, Task, TestSupportExt as _,
    TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, div, logo_mark, px, size,
};

use super::about::{APP_NAME, open_about_dialog};
use super::actions::{About, OpenSettings, ToggleEditMode};
use super::dsp_status::DspStatuses;
use super::menus;
use super::messages::Messages;
use super::settings::open_settings_dialog;
use crate::model::{CommandButton, Dsp, Grid, Show};

/// The main window cannot be made smaller than this.
pub const MIN_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(640.),
    height: px(480.),
};

/// How to add buttons, shown in an empty grid (E3 F1 S1).
const HINT: &str = "Turn on Edit Mode, then choose Edit → Add Button.";

/// A command button is never lower than this (E3 F1 S1).
pub const MIN_BUTTON_HEIGHT: Pixels = px(44.);

/// A command button is never narrower than this (E3 F1 S1).
pub const MIN_BUTTON_WIDTH: Pixels = px(96.);

/// Preferred size of a new main window; never larger than the display.
const DEFAULT_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(1280.),
    height: px(800.),
};

pub fn main_window_options(cx: &App) -> WindowOptions {
    let display = cx
        .primary_display()
        .map(|display| display.bounds().size)
        .unwrap_or(DEFAULT_WINDOW_SIZE);
    let window_size = size(
        DEFAULT_WINDOW_SIZE.width.min(display.width),
        DEFAULT_WINDOW_SIZE.height.min(display.height),
    );
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size,
            cx,
        ))),
        window_min_size: Some(MIN_WINDOW_SIZE),
        titlebar: Some(TitlebarOptions {
            title: Some(APP_NAME.into()),
            ..Default::default()
        }),
        app_id: Some("lasergraph-show-control".into()),
        ..Default::default()
    }
}

/// The single application window: menu bar, header, button grid, and the
/// message area over the grid. Owns the show and the operating mode.
pub struct MainWindow {
    show: Show,
    show_name: SharedString,
    edit_mode: bool,
    menu_bar: Entity<AppMenuBar>,
    messages: Entity<Messages>,
    dsp_statuses: Entity<DspStatuses>,
    /// Indexes of the buttons whose send has not finished.
    sending: HashSet<usize>,
    /// Size of the visible grid area, measured in the last frame.
    grid_area: Size<Pixels>,
    focus_handle: FocusHandle,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let show = Show::default();
        let show_name = SharedString::from(show.name.clone());
        window.set_window_title(&format!("{show_name} – {APP_NAME}"));
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        let messages = cx.new(|_| Messages::new());
        let dsp_statuses = cx.new(|_| DspStatuses::new(messages.clone()));
        Self {
            show,
            show_name,
            edit_mode: false,
            menu_bar: AppMenuBar::new(cx),
            messages,
            dsp_statuses,
            sending: HashSet::new(),
            grid_area: Size::default(),
            focus_handle,
        }
    }

    /// The open show.
    pub fn show(&self) -> &Show {
        &self.show
    }

    /// Replaces the open show and checks its DSPs (E2 F3 S1). The task
    /// finishes when every check has finished.
    pub fn open_show(
        &mut self,
        show: Show,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        self.set_show(show, window, cx);
        self.check_dsps(cx)
    }

    /// Replaces the open show without checking its DSPs, e.g. after a change
    /// in the settings dialog (E2 F1, E4 F1 S7).
    pub fn set_show(&mut self, show: Show, window: &mut Window, cx: &mut Context<Self>) {
        self.show_name = show.name.clone().into();
        window.set_window_title(&format!("{} – {APP_NAME}", self.show_name));
        self.show = show;
        // Indexes refer to the old buttons.
        self.sending.clear();
        cx.notify();
    }

    /// Sends a `reachability_check` to every DSP of the show (E2 F3 S1). The
    /// task finishes when every check has finished.
    pub fn check_dsps(&mut self, cx: &mut Context<Self>) -> Task<()> {
        let dsps = self.show.dsps.clone();
        self.dsp_statuses
            .update(cx, |statuses, cx| statuses.check_all(dsps, cx))
    }

    /// Sends the command of `button` to every DSP of its target group (E2 F2
    /// S1). The task finishes when the send to every DSP has finished.
    pub fn send_command(&mut self, button: &CommandButton, cx: &mut Context<Self>) -> Task<()> {
        let dsps: Vec<Dsp> = match self.show.dsps_of_group(&button.group) {
            Some(dsps) if !dsps.is_empty() => dsps.into_iter().cloned().collect(),
            Some(_) => {
                self.show_error(format!("Group \"{}\" has no DSPs.", button.group), cx);
                return Task::ready(());
            }
            None => {
                self.show_error(format!("Group \"{}\" doesn’t exist.", button.group), cx);
                return Task::ready(());
            }
        };
        self.dsp_statuses.update(cx, |statuses, cx| {
            statuses.send(&dsps, &button.commands, cx)
        })
    }

    /// Triggers the button at `index` in play mode (E3 F1 S2): sends its
    /// command unless its previous send is still running.
    pub fn trigger(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.edit_mode || self.sending.contains(&index) {
            return;
        }
        let Some(button) = self.show.buttons.get(index).cloned() else {
            return;
        };
        self.sending.insert(index);
        cx.notify();
        let send = self.send_command(&button, cx);
        cx.spawn(async move |this, cx| {
            send.await;
            this.update(cx, |this, cx| {
                this.sending.remove(&index);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the send of the button at `index` has not finished.
    pub fn is_sending(&self, index: usize) -> bool {
        self.sending.contains(&index)
    }

    /// The DSPs and their status.
    pub fn dsp_statuses(&self) -> &Entity<DspStatuses> {
        &self.dsp_statuses
    }

    fn show_error(&self, text: String, cx: &mut Context<Self>) {
        self.messages
            .update(cx, |messages, cx| messages.show_error(text, cx));
    }

    /// Whether the window is in edit mode (otherwise in play mode).
    pub fn is_edit_mode(&self) -> bool {
        self.edit_mode
    }

    pub fn messages(&self) -> &Entity<Messages> {
        &self.messages
    }

    fn set_edit_mode(&mut self, edit_mode: bool, cx: &mut Context<Self>) {
        if self.edit_mode == edit_mode {
            return;
        }
        self.edit_mode = edit_mode;
        menus::set_app_menus(edit_mode, cx);
        self.menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
        cx.notify();
    }

    fn toggle_edit_mode(&mut self, _: &ToggleEditMode, _: &mut Window, cx: &mut Context<Self>) {
        self.set_edit_mode(!self.edit_mode, cx);
    }

    fn about(&mut self, _: &About, window: &mut Window, cx: &mut Context<Self>) {
        // Opened from a menu, the menu restores focus to the main window
        // after this action; open afterwards so the dialog keeps the focus.
        window.defer(cx, open_about_dialog);
    }

    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        // Like About: open after a menu has restored the focus.
        let main_window = cx.entity();
        window.defer(cx, move |window, cx| {
            open_settings_dialog(main_window, window, cx);
        });
    }

    fn render_menu_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("menu-bar")
            .test_support()
            .flex_none()
            .h_8()
            .px_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(self.menu_bar.clone())
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .id("header")
            .test_support()
            .flex_none()
            .gap_4()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(cx.theme().border)
            // Brand mark and show name form one group at the leading edge.
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_3()
                    .child(logo_mark().flex_none().h_5().w_6())
                    .child(
                        div()
                            .id("show-name")
                            .test_support()
                            .role(Role::Heading)
                            .aria_label(self.show_name.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(TITLE_FONT_FAMILY)
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.show_name.clone()),
                    ),
            )
            .child(
                Switch::new("edit-mode")
                    .label("Edit Mode")
                    .checked(self.edit_mode)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        this.set_edit_mode(*checked, cx);
                    })),
            )
            .child(div().flex_none().child(self.dsp_statuses.clone()))
    }

    fn render_button_grid(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = (!self.show.buttons.is_empty()).then(|| self.render_buttons(window, cx));
        let this = cx.entity();
        let theme = cx.theme();
        // The frame is always drawn, transparent in play mode, so switching
        // the mode does not move the grid.
        let frame_color = if self.edit_mode {
            theme.primary
        } else {
            theme.transparent
        };
        let measure = canvas(
            move |bounds, _, cx| {
                this.update(cx, |this, cx| {
                    if this.grid_area != bounds.size {
                        this.grid_area = bounds.size;
                        cx.notify();
                    }
                })
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let content = match buttons {
            Some(buttons) => buttons.into_any_element(),
            None => v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_1()
                .child(div().text_color(theme.foreground).child("No buttons"))
                .child(
                    div()
                        .id("button-grid-hint")
                        .test_support()
                        .aria_label(HINT)
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(HINT),
                )
                .into_any_element(),
        };
        div().flex_1().min_h_0().p_4().child(
            div()
                .id("button-grid")
                .test_support()
                .relative()
                .size_full()
                .p_1()
                .border_2()
                .border_color(frame_color)
                .rounded(theme.radius_lg)
                .child(div().relative().size_full().child(measure).child(content))
                .child(self.messages.clone()),
        )
    }

    fn render_buttons(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let gap = window.rem_size() * 0.5;
        let (columns, height) = grid_layout(self.show.grid, self.grid_area, gap);
        let buttons: Vec<_> = self.show.buttons.iter().enumerate().collect();
        v_flex()
            .id("button-grid-scroll")
            .absolute()
            .size_full()
            .overflow_y_scroll()
            .gap_2()
            .children(buttons.chunks(columns).map(|row| {
                h_flex()
                    .flex_none()
                    .w_full()
                    .h(height)
                    .gap_2()
                    .children(row.iter().map(|&(index, button)| {
                        let color = Hsla::parse_hex(&button.color).unwrap_or(cx.theme().primary);
                        div().flex_1().min_w_0().h_full().child(
                            lz_ui::CommandButton::new(
                                ElementId::Name(format!("command-button-{index}").into()),
                                button.label.clone(),
                                color,
                            )
                            .sending(self.sending.contains(&index))
                            .on_click(cx.listener(move |this, _, _, cx| this.trigger(index, cx))),
                        )
                    }))
                    // Keep the buttons of a short last row as wide as the others.
                    .children((row.len()..columns).map(|_| div().flex_1().min_w_0()))
            }))
            .into_any_element()
    }
}

/// The number of columns and the button height for a visible grid area of
/// `area` with `gap` between buttons (E3 F1 S1).
fn grid_layout(grid: Grid, area: Size<Pixels>, gap: Pixels) -> (usize, Pixels) {
    let fitting = ((area.width + gap) / (MIN_BUTTON_WIDTH + gap)).floor() as usize;
    let columns = fitting.clamp(1, grid.columns.max(1) as usize);
    let rows = grid.rows.max(1) as f32;
    let height = ((area.height - gap * (rows - 1.)) / rows).max(MIN_BUTTON_HEIGHT);
    (columns, height)
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("main-window")
            .key_context("MainWindow")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::toggle_edit_mode))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(Self::open_settings))
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            // macOS shows the menus in the system menu bar.
            .when(!cfg!(target_os = "macos"), |this| {
                this.child(self.render_menu_bar(cx))
            })
            .child(self.render_header(cx))
            .child(self.render_button_grid(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(columns: u32, rows: u32) -> Grid {
        Grid { columns, rows }
    }

    #[test]
    fn uses_the_configured_columns_when_they_fit() {
        let (columns, height) = grid_layout(grid(4, 4), size(px(1000.), px(400.)), px(0.));
        assert_eq!(columns, 4);
        assert_eq!(height, px(100.));
    }

    #[test]
    fn uses_fewer_columns_when_too_narrow_but_at_least_one() {
        let gap = px(8.);
        // 3 × 96 + 2 × 8 = 304.
        assert_eq!(grid_layout(grid(12, 4), size(px(304.), px(400.)), gap).0, 3);
        assert_eq!(grid_layout(grid(12, 4), size(px(303.), px(400.)), gap).0, 2);
        assert_eq!(grid_layout(grid(12, 4), size(px(10.), px(400.)), gap).0, 1);
    }

    #[test]
    fn buttons_are_at_least_44_high() {
        let (_, height) = grid_layout(grid(4, 12), size(px(1000.), px(200.)), px(8.));
        assert_eq!(height, MIN_BUTTON_HEIGHT);
    }
}
