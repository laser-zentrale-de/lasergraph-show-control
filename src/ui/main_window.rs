//! The main window (E1 F1 S1) and the operating mode (E1 F2 S1).

use lz_ui::component::menu::AppMenuBar;
use lz_ui::component::switch::Switch;
use lz_ui::component::{ActiveTheme as _, h_flex, v_flex};
use lz_ui::prelude::*;
use lz_ui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, FontWeight, Pixels, Role, SharedString,
    Size, TITLE_FONT_FAMILY, Task, TestSupportExt as _, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, logo_mark, px, size,
};

use super::about::{APP_NAME, open_about_dialog};
use super::actions::{About, OpenSettings, ToggleEditMode};
use super::dsp_status::DspStatuses;
use super::menus;
use super::messages::Messages;
use super::settings::open_settings_dialog;
use crate::model::{CommandButton, Dsp, Show};

/// The main window cannot be made smaller than this.
pub const MIN_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(640.),
    height: px(480.),
};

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

    fn render_button_grid(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // The frame is always drawn, transparent in play mode, so switching
        // the mode does not move the grid.
        let frame_color = if self.edit_mode {
            theme.primary
        } else {
            theme.transparent
        };
        div().flex_1().min_h_0().p_4().child(
            v_flex()
                .id("button-grid")
                .test_support()
                .relative()
                .size_full()
                .items_center()
                .justify_center()
                .gap_1()
                .border_2()
                .border_color(frame_color)
                .rounded(theme.radius_lg)
                .child(div().text_color(theme.foreground).child("No buttons"))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("Buttons you add appear here."),
                )
                .child(self.messages.clone()),
        )
    }
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MainWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(self.render_button_grid(cx))
    }
}
