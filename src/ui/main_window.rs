//! The main window (E1 F1 S1), the operating mode (E1 F2 S1), and the button
//! grid (E3 F1).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use lz_ui::component::menu::{AppMenuBar, ContextMenuExt as _, PopupMenuItem};
use lz_ui::component::switch::Switch;
use lz_ui::component::{ActiveTheme as _, Colorize as _, Theme, ThemeMode, h_flex, v_flex};
use lz_ui::prelude::*;
use lz_ui::{
    AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight, Hsla,
    PathPromptOptions, Pixels, Point, Render, Role, SharedString, Size, Subscription,
    TITLE_FONT_FAMILY, Task, TestSupportExt as _, TitlebarOptions, Window, WindowAppearance,
    WindowBounds, WindowOptions, canvas, div, logo_mark, px, size,
};

use super::about::{APP_NAME, open_about_dialog};
use super::actions::{
    About, AddButton, NewShow, OpenGridSize, OpenSettings, OpenShow, Quit, SaveShow, SaveShowAs,
    ToggleAutoSave, ToggleEditMode, UseAutoTheme, UseDarkTheme, UseLightTheme,
};
use super::button_editor::{confirm_delete_button, open_button_editor};
use super::dsp_status::DspStatuses;
use super::grid_size::open_grid_size_dialog;
use super::menus;
use super::messages::Messages;
use super::settings::open_settings_dialog;
use super::unsaved::confirm_unsaved_changes;
use crate::model::{
    CommandButton, Dsp, Grid, SHOW_FILE_EXTENSION, Settings, Show, ThemePreference,
};

/// The main window cannot be made smaller than this.
pub const MIN_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(640.),
    height: px(480.),
};

/// How to add buttons, shown in an empty grid (E3 F1 S1).
const HINT: &str = "Turn on Edit Mode, then click an empty cell.";

/// A grid cell is never lower than this (E3 F1 S1).
pub const MIN_CELL_HEIGHT: Pixels = px(44.);

/// A grid cell is never narrower than this (E3 F1 S1).
pub const MIN_CELL_WIDTH: Pixels = px(96.);

/// Preferred size of a new main window; never larger than the display.
const DEFAULT_WINDOW_SIZE: Size<Pixels> = Size {
    width: px(1280.),
    height: px(800.),
};

/// Shows the theme for `theme`; `Auto` follows the system appearance.
fn apply_theme(theme: ThemePreference, window: &mut Window, cx: &mut App) {
    // A forced appearance also colors the native window chrome (macOS).
    let forced = match theme {
        ThemePreference::Auto => None,
        ThemePreference::Dark => Some(WindowAppearance::Dark),
        ThemePreference::Light => Some(WindowAppearance::Light),
    };
    cx.set_window_appearance(forced);
    let mode = ThemeMode::from(forced.unwrap_or_else(|| window.appearance()));
    if cx.theme().mode != mode {
        Theme::change(mode, Some(window), cx);
    }
}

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
    /// The show as it was last opened or saved (E4 F1 S3).
    saved_show: Show,
    /// The file of the show; `None` until it is saved (E4 F1 S1).
    show_path: Option<PathBuf>,
    show_name: SharedString,
    edit_mode: bool,
    /// Per-user application settings (E1 F4 S1).
    settings: Settings,
    /// Where `settings` are saved; `None` keeps them in memory only.
    settings_path: Option<PathBuf>,
    menu_bar: Entity<AppMenuBar>,
    messages: Entity<Messages>,
    dsp_statuses: Entity<DspStatuses>,
    /// Cells (`row`, `column`) of the buttons whose send has not finished.
    sending: HashSet<(u32, u32)>,
    /// Size of the visible grid area, measured in the last frame.
    grid_area: Size<Pixels>,
    focus_handle: FocusHandle,
    /// The window title shown last; updated when the show changes.
    title: String,
    /// The pending automatic save; replacing it cancels it (E4 F1 S4).
    auto_save: Option<Task<()>>,
    _appearance: Subscription,
}

/// Changes made within this time are written together (E4 F1 S4).
pub const AUTO_SAVE_DELAY: std::time::Duration = std::time::Duration::from_secs(1);

impl MainWindow {
    /// A main window with default settings that are not saved.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_settings(Settings::default(), None, window, cx)
    }

    /// A main window with the user's `settings`, saved to `settings_path`.
    pub fn with_settings(
        settings: Settings,
        settings_path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let show = Show::default();
        let show_name = SharedString::from(show.name.clone());
        let title = format!("{show_name} – {APP_NAME}");
        window.set_window_title(&title);
        // Closing the window with unsaved changes asks first (E4 F1 S6).
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(this) = this.upgrade() else {
                return true;
            };
            if !this.read(cx).has_unsaved_changes() {
                return true;
            }
            confirm_unsaved_changes(this, window, cx, |window, _| window.remove_window());
            false
        });
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        let messages = cx.new(|_| Messages::new());
        let dsp_statuses = cx.new(|_| DspStatuses::new(messages.clone()));
        // Follow the system while the theme is `Auto` (E1 F4 S1).
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            if this.settings.theme == ThemePreference::Auto {
                this.apply_theme(window, cx);
            }
        });
        apply_theme(settings.theme, window, cx);
        menus::set_app_menus(false, settings.theme, settings.auto_save, cx);
        Self {
            saved_show: show.clone(),
            show,
            show_path: None,
            show_name,
            edit_mode: false,
            settings,
            settings_path,
            menu_bar: AppMenuBar::new(cx),
            messages,
            dsp_statuses,
            sending: HashSet::new(),
            grid_area: Size::default(),
            focus_handle,
            title,
            auto_save: None,
            _appearance: appearance,
        }
    }

    /// Starts the application: reads the settings at `settings_path` (the
    /// defaults if they are unreadable) and restores the last show (E4 F1 S5).
    pub fn start(
        settings_path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (settings, error) = match settings_path.as_deref().map(Settings::load) {
            Some(Ok(settings)) => (settings, None),
            Some(Err(error)) => (Settings::default(), Some(error)),
            None => (Settings::default(), None),
        };
        let mut this = Self::with_settings(settings, settings_path, window, cx);
        if let Some(error) = error {
            this.show_error(format!("Couldn’t read the settings: {error}"), cx);
        }
        this.restore_last_show(window, cx).detach();
        this
    }

    /// The open show.
    pub fn show(&self) -> &Show {
        &self.show
    }

    /// The file of the open show; `None` until it is saved.
    pub fn show_path(&self) -> Option<&Path> {
        self.show_path.as_deref()
    }

    /// Whether the show has changed since it was last opened or saved.
    pub fn has_unsaved_changes(&self) -> bool {
        self.show != self.saved_show
    }

    /// The application settings.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Replaces the open show and checks its DSPs (E2 F3 S1). The task
    /// finishes when every check has finished.
    pub fn open_show(
        &mut self,
        show: Show,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        self.saved_show = show.clone();
        self.set_edit_mode(false, cx);
        self.set_show(show, window, cx);
        self.check_dsps(cx)
    }

    /// Replaces the open show with an empty show without a file (E4 F1 S1).
    pub fn new_show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_path = None;
        // The new show has no DSPs, so nothing is sent.
        self.open_show(Show::default(), window, cx).detach();
    }

    /// Reads the show file at `path` in the background, opens it, and checks
    /// its DSPs (E4 F1 S2). An unreadable file keeps the current show. The
    /// task finishes when every check has finished.
    pub fn open_file(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let load = cx.background_spawn({
            let path = path.clone();
            async move { Show::load(&path) }
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = load.await;
            let checks = this.update_in(cx, |this, window, cx| match result {
                Ok(show) => {
                    this.show_path = Some(path.clone());
                    this.remember_show_path(path, cx);
                    Some(this.open_show(show, window, cx))
                }
                Err(error) => {
                    this.show_error(format!("Couldn’t open “{}”: {error}", path.display()), cx);
                    None
                }
            });
            if let Ok(Some(checks)) = checks {
                checks.await;
            }
        })
    }

    /// Opens the show at `last_show_path`, if any (E4 F1 S5).
    pub fn restore_last_show(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        match self.settings.last_show_path.clone() {
            Some(path) => self.open_file(path, window, cx),
            None => Task::ready(()),
        }
    }

    /// Writes the show to its file, or asks for one if it has none (E4 F1
    /// S3). The task finishes when the show is written.
    pub fn save(&mut self, cx: &mut Context<Self>) -> Task<()> {
        match self.show_path.clone() {
            Some(path) => self.write_show(path, false, cx),
            None => self.save_as(cx),
        }
    }

    /// Asks for a new file and writes the show there (E4 F1 S3). The task
    /// finishes when the show is written or the dialog is cancelled.
    pub fn save_as(&mut self, cx: &mut Context<Self>) -> Task<()> {
        let directory = self
            .show_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(dirs::document_dir)
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let name = self.show.name.replace(['/', '\\'], "-");
        let prompt =
            cx.prompt_for_new_path(&directory, Some(&format!("{name}.{SHOW_FILE_EXTENSION}")));
        cx.spawn(async move |this, cx| {
            let path = match prompt.await {
                Ok(Ok(Some(path))) => with_show_extension(path),
                Ok(Err(error)) => {
                    this.update(cx, |this, cx| {
                        this.show_error(format!("Couldn’t open the file dialog: {error}"), cx)
                    })
                    .ok();
                    return;
                }
                _ => return,
            };
            if let Ok(write) = this.update(cx, |this, cx| this.write_show(path, false, cx)) {
                write.await;
            }
        })
    }

    /// Writes the show to `path` in the background and makes it the show's
    /// file (E4 F1 S3); `auto` confirms an automatic save (E4 F1 S4).
    fn write_show(&mut self, path: PathBuf, auto: bool, cx: &mut Context<Self>) -> Task<()> {
        let show = self.show.clone();
        let write = cx.background_spawn({
            let (show, path) = (show.clone(), path.clone());
            async move { show.save(&path) }
        });
        cx.spawn(async move |this, cx| {
            let result = write.await;
            this.update(cx, |this, cx| match result {
                Ok(()) => {
                    this.saved_show = show;
                    this.show_path = Some(path.clone());
                    this.remember_show_path(path, cx);
                    if auto {
                        this.messages.update(cx, |messages, cx| {
                            messages.show_success("auto-save", "Saved.", cx);
                        });
                    }
                    cx.notify();
                }
                Err(error) => {
                    this.show_error(format!("Couldn’t save “{}”: {error}", path.display()), cx)
                }
            })
            .ok();
        })
    }

    /// Stores `path` as `last_show_path` (E4 F1 S2, S3).
    fn remember_show_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.settings.last_show_path.as_ref() != Some(&path) {
            self.settings.last_show_path = Some(path);
            self.save_settings(cx).detach();
        }
    }

    fn new_show_action(&mut self, _: &NewShow, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        window.defer(cx, move |window, cx| {
            confirm_unsaved_changes(this.clone(), window, cx, move |window, cx| {
                this.update(cx, |this, cx| this.new_show(window, cx));
            });
        });
    }

    fn open_show_action(&mut self, _: &OpenShow, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        window.defer(cx, move |window, cx| {
            confirm_unsaved_changes(this.clone(), window, cx, move |window, cx| {
                this.update(cx, |this, cx| this.prompt_open(window, cx));
            });
        });
    }

    /// Asks for a show file and opens it (E4 F1 S2).
    fn prompt_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let path = match paths.await {
                Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                    Some(path) => path,
                    None => return,
                },
                Ok(Err(error)) => {
                    this.update(cx, |this, cx| {
                        this.show_error(format!("Couldn’t open the file dialog: {error}"), cx)
                    })
                    .ok();
                    return;
                }
                _ => return,
            };
            if let Ok(open) =
                this.update_in(cx, |this, window, cx| this.open_file(path, window, cx))
            {
                open.await;
            }
        })
        .detach();
    }

    fn save_show_action(&mut self, _: &SaveShow, _: &mut Window, cx: &mut Context<Self>) {
        self.save(cx).detach();
    }

    fn save_show_as_action(&mut self, _: &SaveShowAs, _: &mut Window, cx: &mut Context<Self>) {
        self.save_as(cx).detach();
    }

    /// Replaces the open show without checking its DSPs, e.g. after a change
    /// in the settings dialog (E2 F1, E4 F1 S7).
    pub fn set_show(&mut self, show: Show, _window: &mut Window, cx: &mut Context<Self>) {
        self.show_name = show.name.clone().into();
        self.show = show;
        // The cells refer to the old buttons.
        self.sending.clear();
        self.show_changed(cx);
    }

    /// Redraws after a change to the show and saves it automatically if
    /// `auto_save` is on and the show has a file (E4 F1 S4).
    fn show_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if !self.settings.auto_save
            || self.show_path.is_none()
            || !self.has_unsaved_changes()
            || self.auto_save.is_some()
        {
            return;
        }
        self.auto_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AUTO_SAVE_DELAY).await;
            this.update(cx, |this, cx| {
                // Detach instead of dropping: dropping would cancel this task.
                if let Some(task) = this.auto_save.take() {
                    task.detach();
                }
                if let Some(path) = this.show_path.clone()
                    && this.settings.auto_save
                    && this.has_unsaved_changes()
                {
                    this.write_show(path, true, cx).detach();
                }
            })
            .ok();
        }));
    }

    /// Whether `auto_save` is on (E4 F1 S4).
    pub fn auto_save(&self) -> bool {
        self.settings.auto_save
    }

    /// Turns `auto_save` on or off and saves it in the settings (E4 F1 S4).
    /// The task finishes when the settings are saved.
    pub fn set_auto_save(&mut self, auto_save: bool, cx: &mut Context<Self>) -> Task<()> {
        self.settings.auto_save = auto_save;
        if !auto_save {
            self.auto_save = None;
        }
        self.reload_menus(cx);
        self.save_settings(cx)
    }

    fn toggle_auto_save(&mut self, _: &ToggleAutoSave, _: &mut Window, cx: &mut Context<Self>) {
        self.set_auto_save(!self.settings.auto_save, cx).detach();
    }

    /// Quits the application, asking first if there are unsaved changes
    /// (E4 F1 S6).
    fn quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        window.defer(cx, move |window, cx| {
            // Closing the only window quits the application (see `crate::run`).
            confirm_unsaved_changes(this, window, cx, |window, _| window.remove_window());
        });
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

    /// Sets the number of grid `columns` unless a button would lose its cell
    /// (E3 F1 S1); the error is a sentence for the UI.
    pub fn set_grid_columns(&mut self, columns: u32, cx: &mut Context<Self>) -> Result<(), String> {
        self.show.set_grid_columns(columns)?;
        self.show_changed(cx);
        Ok(())
    }

    /// Sets the number of grid `rows` unless a button would lose its cell
    /// (E3 F1 S1); the error is a sentence for the UI.
    pub fn set_grid_rows(&mut self, rows: u32, cx: &mut Context<Self>) -> Result<(), String> {
        self.show.set_grid_rows(rows)?;
        self.show_changed(cx);
        Ok(())
    }

    /// Puts `button` in its cell, replacing the button there (E3 F2 S1, S2).
    pub fn put_button(&mut self, button: CommandButton, cx: &mut Context<Self>) {
        self.show.put_button(button);
        self.show_changed(cx);
    }

    /// Moves the button in cell `from` to cell `to`, swapping with a button
    /// there (E3 F2 S4). Cells are (`row`, `column`).
    pub fn move_button(&mut self, from: (u32, u32), to: (u32, u32), cx: &mut Context<Self>) {
        if from == to {
            return;
        }
        self.show.move_button(from, to);
        self.show_changed(cx);
    }

    /// Deletes the button in the cell at `row` and `column` (E3 F2 S3).
    pub fn remove_button(&mut self, row: u32, column: u32, cx: &mut Context<Self>) {
        self.show.remove_button_at(row, column);
        self.show_changed(cx);
    }

    /// Opens the button editor for the cell at `row` and `column` in edit
    /// mode (E3 F2 S1, S2).
    fn edit_cell(&mut self, row: u32, column: u32, window: &mut Window, cx: &mut Context<Self>) {
        if !self.edit_mode {
            return;
        }
        // Like About: open after a menu has restored the focus.
        let main_window = cx.entity();
        window.defer(cx, move |window, cx| {
            open_button_editor(main_window, row, column, window, cx);
        });
    }

    /// Opens the button editor for a new button in the first empty cell
    /// (E3 F2 S1).
    fn add_button(&mut self, _: &AddButton, window: &mut Window, cx: &mut Context<Self>) {
        if !self.edit_mode {
            return;
        }
        match self.show.first_empty_cell() {
            Some((row, column)) => self.edit_cell(row, column, window, cx),
            None => self.show_error(
                "The grid is full. Make it larger to add a button.".into(),
                cx,
            ),
        }
    }

    /// Triggers the button in the cell at `row` and `column` in play mode
    /// (E3 F1 S2): sends its command unless its previous send is still
    /// running.
    pub fn trigger(&mut self, row: u32, column: u32, cx: &mut Context<Self>) {
        let cell = (row, column);
        if self.edit_mode || self.sending.contains(&cell) {
            return;
        }
        let Some(button) = self.show.button_at(row, column).cloned() else {
            return;
        };
        self.sending.insert(cell);
        cx.notify();
        let send = self.send_command(&button, cx);
        cx.spawn(async move |this, cx| {
            send.await;
            this.update(cx, |this, cx| {
                this.sending.remove(&cell);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the send of the button in the cell at `row` and `column` has
    /// not finished.
    pub fn is_sending(&self, row: u32, column: u32) -> bool {
        self.sending.contains(&(row, column))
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
        self.reload_menus(cx);
        cx.notify();
    }

    fn reload_menus(&mut self, cx: &mut Context<Self>) {
        menus::set_app_menus(
            self.edit_mode,
            self.settings.theme,
            self.settings.auto_save,
            cx,
        );
        self.menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
    }

    /// The chosen theme (E1 F4 S1).
    pub fn theme_preference(&self) -> ThemePreference {
        self.settings.theme
    }

    /// Shows the `theme` and saves it in the settings (E1 F4 S1). The task
    /// finishes when the settings are saved.
    pub fn set_theme_preference(
        &mut self,
        theme: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        self.settings.theme = theme;
        self.apply_theme(window, cx);
        self.reload_menus(cx);
        self.save_settings(cx)
    }

    /// Writes the settings in the background; the task finishes when they
    /// are written.
    fn save_settings(&mut self, cx: &mut Context<Self>) -> Task<()> {
        let Some(path) = self.settings_path.clone() else {
            return Task::ready(());
        };
        let settings = self.settings.clone();
        let save = cx.background_spawn(async move { settings.save(&path) });
        cx.spawn(async move |this, cx| {
            if let Err(error) = save.await {
                this.update(cx, |this, cx| {
                    this.show_error(format!("Couldn’t save the settings: {error}"), cx);
                })
                .ok();
            }
        })
    }

    fn apply_theme(&self, window: &mut Window, cx: &mut Context<Self>) {
        apply_theme(self.settings.theme, window, cx);
    }

    fn use_auto_theme(&mut self, _: &UseAutoTheme, window: &mut Window, cx: &mut Context<Self>) {
        self.set_theme_preference(ThemePreference::Auto, window, cx)
            .detach();
    }

    fn use_dark_theme(&mut self, _: &UseDarkTheme, window: &mut Window, cx: &mut Context<Self>) {
        self.set_theme_preference(ThemePreference::Dark, window, cx)
            .detach();
    }

    fn use_light_theme(&mut self, _: &UseLightTheme, window: &mut Window, cx: &mut Context<Self>) {
        self.set_theme_preference(ThemePreference::Light, window, cx)
            .detach();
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

    fn open_grid_size(&mut self, _: &OpenGridSize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.edit_mode {
            return;
        }
        // Like About: open after a menu has restored the focus.
        let main_window = cx.entity();
        window.defer(cx, move |window, cx| {
            open_grid_size_dialog(main_window, window, cx);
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

    /// The show name, followed by `•` while there are unsaved changes.
    fn header_name(&self) -> SharedString {
        if self.has_unsaved_changes() {
            format!("{} •", self.show_name).into()
        } else {
            self.show_name.clone()
        }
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
                            .aria_label(self.header_name())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(TITLE_FONT_FAMILY)
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.header_name()),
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
        let cells = (self.edit_mode || !self.show.buttons.is_empty())
            .then(|| self.render_cells(window, cx));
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
            move |bounds, window, cx| {
                let changed = this.update(cx, |this, _| {
                    let changed = this.grid_area != bounds.size;
                    this.grid_area = bounds.size;
                    changed
                });
                // A notify while drawing is dropped, so the grid would keep
                // the stale size until the next input event.
                if changed {
                    let this = this.clone();
                    window.defer(cx, move |_, cx| this.update(cx, |_, cx| cx.notify()));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let content = match cells {
            Some(cells) => cells,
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

    fn render_cells(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let gap = window.rem_size() * 0.5;
        let grid = self.show.grid;
        let cell = cell_size(grid, self.grid_area, gap);
        let label_size = lz_ui::fitting_label_size(
            self.show.buttons.iter().map(|button| button.label.as_str()),
            cell,
            window,
        );
        div()
            .id("button-grid-scroll")
            .test_support()
            .absolute()
            .size_full()
            .overflow_scroll()
            .child(
                // As wide as its cells, so the grid also scrolls horizontally.
                v_flex()
                    .w(cell.width * grid.columns as f32 + gap * (grid.columns as f32 - 1.))
                    .gap_2()
                    .children((1..=grid.rows).map(|row| {
                        h_flex().flex_none().gap_2().children(
                            (1..=grid.columns)
                                .map(|column| self.render_cell(row, column, cell, label_size, cx)),
                        )
                    })),
            )
            .into_any_element()
    }

    /// The cell at `row` and `column`: its button, a placeholder in edit
    /// mode, or nothing.
    fn render_cell(
        &self,
        row: u32,
        column: u32,
        cell: Size<Pixels>,
        label_size: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let button = self.show.button_at(row, column);
        let content = match button {
            Some(button) => {
                let color = Hsla::parse_hex(&button.color).unwrap_or(theme.primary);
                lz_ui::CommandButton::new(
                    ElementId::Name(format!("command-button-{row}-{column}").into()),
                    button.label.clone(),
                    color,
                )
                .label_size(label_size)
                .sending(self.sending.contains(&(row, column)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.edit_mode {
                        this.edit_cell(row, column, window, cx);
                    } else {
                        this.trigger(row, column, cx);
                    }
                }))
                .into_any_element()
            }
            None if self.edit_mode => div()
                .id("placeholder")
                .test_support()
                .size_full()
                .rounded(theme.radius_lg)
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.3))
                .cursor_pointer()
                .hover(|style| style.border_color(theme.primary))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.edit_cell(row, column, window, cx)),
                )
                .into_any_element(),
            None => div().into_any_element(),
        };
        let cell_size = cell;
        let primary = theme.primary;
        let cell = div()
            .id(ElementId::Name(format!("cell-{row}-{column}").into()))
            .test_support()
            .flex_none()
            .w(cell.width)
            .h(cell.height)
            .child(content);
        if !self.edit_mode {
            return cell.into_any_element();
        }
        // Moving buttons (E3 F2 S4): a frame over the cell marks the drop
        // target without changing the size of its content.
        let radius = theme.radius_lg;
        let drop_frame = div()
            .id("drop-frame")
            .absolute()
            .inset_0()
            .rounded(radius)
            .border_2()
            .border_color(theme.transparent)
            .drag_over::<DraggedButton>(move |style, _, _, _| style.border_color(primary));
        let cell = cell.relative().child(drop_frame).on_drop(cx.listener(
            move |this, dragged: &DraggedButton, _, cx| {
                this.move_button(dragged.cell, (row, column), cx);
            },
        ));
        let cell = match button {
            Some(button) => {
                let dragged = DraggedButton {
                    cell: (row, column),
                    label: button.label.clone().into(),
                    color: Hsla::parse_hex(&button.color).unwrap_or(primary),
                    size: cell_size,
                };
                cell.on_drag(dragged, |dragged, _: Point<Pixels>, _, cx| {
                    cx.new(|_| dragged.clone())
                })
            }
            None => cell,
        };
        // Edit mode (E3 F1 S3).
        let on_button = button.is_some();
        let focus_handle = self.focus_handle.clone();
        let this = cx.entity();
        cell.context_menu(move |menu, _, _| {
            let edit = this.clone();
            let delete = this.downgrade();
            let add = this.clone();
            menu.action_context(focus_handle.clone())
                .when(on_button, |menu| {
                    menu.item(PopupMenuItem::new("Edit…").on_click(move |_, window, cx| {
                        open_button_editor(edit.clone(), row, column, window, cx)
                    }))
                    .item(
                        PopupMenuItem::new("Delete…").on_click(move |_, window, cx| {
                            confirm_delete_button(delete.clone(), row, column, None, window, cx)
                        }),
                    )
                })
                .item(
                    PopupMenuItem::new("Add Button…").on_click(move |_, window, cx| {
                        if on_button {
                            window.dispatch_action(Box::new(AddButton), cx);
                        } else {
                            open_button_editor(add.clone(), row, column, window, cx);
                        }
                    }),
                )
                .menu("Grid Size…", Box::new(OpenGridSize))
        })
        .into_any_element()
    }
}

/// A button being dragged to another cell in edit mode (E3 F2 S4); it also
/// renders the preview under the pointer.
#[derive(Clone)]
struct DraggedButton {
    /// The cell (`row`, `column`) the button is dragged from.
    cell: (u32, u32),
    label: SharedString,
    color: Hsla,
    size: Size<Pixels>,
}

impl Render for DraggedButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .w(self.size.width)
            .h(self.size.height)
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme.radius_lg)
            .bg(self.color)
            .opacity(0.7)
            .text_color(theme.primary_foreground)
            .child(self.label.clone())
    }
}

/// `path` with `.lgshow` appended unless it already ends with it (E4 F1 S3).
fn with_show_extension(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|ext| ext == SHOW_FILE_EXTENSION)
    {
        return path;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{SHOW_FILE_EXTENSION}"));
    path.with_file_name(name)
}

/// The size of a grid cell for a visible grid area of `area` with `gap`
/// between cells (E3 F1 S1).
fn cell_size(grid: Grid, area: Size<Pixels>, gap: Pixels) -> Size<Pixels> {
    let columns = grid.columns.max(1) as f32;
    let rows = grid.rows.max(1) as f32;
    size(
        ((area.width - gap * (columns - 1.)) / columns).max(MIN_CELL_WIDTH),
        ((area.height - gap * (rows - 1.)) / rows).max(MIN_CELL_HEIGHT),
    )
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = format!("{} – {APP_NAME}", self.header_name());
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
        v_flex()
            .id("main-window")
            .key_context("MainWindow")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::new_show_action))
            .on_action(cx.listener(Self::open_show_action))
            .on_action(cx.listener(Self::save_show_action))
            .on_action(cx.listener(Self::save_show_as_action))
            .on_action(cx.listener(Self::toggle_auto_save))
            .on_action(cx.listener(Self::quit))
            .on_action(cx.listener(Self::toggle_edit_mode))
            .on_action(cx.listener(Self::use_auto_theme))
            .on_action(cx.listener(Self::use_dark_theme))
            .on_action(cx.listener(Self::use_light_theme))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::open_grid_size))
            .on_action(cx.listener(Self::add_button))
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
    fn save_as_appends_the_show_extension_only_when_missing() {
        let cases = [
            ("/shows/summer", "/shows/summer.lgshow"),
            ("/shows/summer.lgshow", "/shows/summer.lgshow"),
            ("/shows/summer.v2", "/shows/summer.v2.lgshow"),
        ];
        for (input, expected) in cases {
            assert_eq!(with_show_extension(input.into()), PathBuf::from(expected));
        }
    }

    #[test]
    fn cells_divide_the_visible_grid_area() {
        let cell = cell_size(grid(4, 4), size(px(1000.), px(400.)), px(0.));
        assert_eq!(cell, size(px(250.), px(100.)));
        // 4 × 244 + 3 × 8 = 1000.
        let cell = cell_size(grid(4, 4), size(px(1000.), px(400.)), px(8.));
        assert_eq!(cell.width, px(244.));
    }

    #[test]
    fn cells_are_at_least_96_wide_and_44_high() {
        let cell = cell_size(grid(12, 12), size(px(300.), px(200.)), px(8.));
        assert_eq!(cell, size(MIN_CELL_WIDTH, MIN_CELL_HEIGHT));
    }
}
