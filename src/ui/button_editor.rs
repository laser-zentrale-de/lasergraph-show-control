//! The button editor (E3 F2 S1–S3, `specs/E3-Command_Buttons/ViewStructure.md`).

use lz_ui::component::button::{Button, ButtonVariant, ButtonVariants as _};
use lz_ui::component::color_picker::{ColorPicker, ColorPickerState};
use lz_ui::component::dialog::{DialogClose, DialogFooter, DialogId};
use lz_ui::component::form::{field, v_form};
use lz_ui::component::input::{Input, InputEvent, InputState};
use lz_ui::component::select::{Select, SelectState};
use lz_ui::component::{
    ActiveTheme as _, Colorize as _, Disableable as _, IconName, IndexPath, Sizable as _,
    WindowExt as _, h_flex, v_flex,
};
use lz_ui::prelude::*;
use lz_ui::{
    App, Context, ElementId, Entity, Hsla, Subscription, TestSupportExt as _, WeakEntity, Window,
    div, px,
};

use super::main_window::MainWindow;
use crate::model::{
    ALL_GROUP, ButtonFieldErrors, CommandButton, MAX_COMMAND_LINES, check_button_fields,
};

/// Opens the button editor for the cell at `row` and `column` of the show of
/// `main_window`: for its button, or for a new button if the cell is empty.
pub fn open_button_editor(
    main_window: Entity<MainWindow>,
    row: u32,
    column: u32,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cx.new(|cx| ButtonEditor::new(main_window.downgrade(), row, column, window, cx));
    let existing = view.read(cx).existing;
    let id = window.open_dialog(cx, {
        let view = view.clone();
        move |dialog, _, cx| {
            let valid = view.read(cx).errors(cx).is_empty();
            let delete = existing.then(|| {
                let view = view.clone();
                Button::new("delete")
                    .label("Delete")
                    .with_variant(ButtonVariant::Danger)
                    .on_click(move |_, window, cx| {
                        view.update(cx, |view, cx| view.confirm_delete(window, cx))
                    })
            });
            let save = {
                let view = view.clone();
                Button::new("save")
                    .primary()
                    .label("Save")
                    .disabled(!valid)
                    .on_click(move |_, window, cx| {
                        view.update(cx, |view, cx| view.save(window, cx))
                    })
            };
            dialog
                .title(if existing {
                    "Edit Button"
                } else {
                    "New Button"
                })
                .width(px(480.))
                .close_button(false)
                .child(view.clone())
                .footer(
                    DialogFooter::new()
                        .child(h_flex().flex_1().children(delete))
                        .child(
                            div()
                                .flex_none()
                                .child(DialogClose::new().trigger(|button| button.label("Cancel"))),
                        )
                        .child(div().flex_none().child(save)),
                )
                // `enter` adds a command line; it must not close the editor.
                .on_ok(|_, _, _| false)
        }
    });
    view.update(cx, |view, _| view.dialog = Some(id));
}

/// Asks to delete the button in the cell at `row` and `column` (E3 F2 S3).
/// Confirming also closes the button editor `editor`, if given.
pub fn confirm_delete_button(
    main_window: WeakEntity<MainWindow>,
    row: u32,
    column: u32,
    editor: Option<DialogId>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(label) = main_window
        .read_with(cx, |main_window, _| {
            main_window
                .show()
                .button_at(row, column)
                .map(|button| button.label.clone())
        })
        .ok()
        .flatten()
    else {
        return;
    };
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let main_window = main_window.clone();
        dialog
            .confirm()
            .title(format!("Delete button \u{201c}{label}\u{201d}?"))
            .ok_text("Delete")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, window, cx| {
                main_window
                    .update(cx, |main_window, cx| {
                        main_window.remove_button(row, column, cx)
                    })
                    .ok();
                if let Some(editor) = editor {
                    window.close_dialog_by_id(editor, cx);
                }
                true
            })
    });
}

/// One line of the `commands` field.
struct CommandLine {
    input: Entity<InputState>,
    _subscription: Subscription,
}

/// The fields of the button editor.
pub struct ButtonEditor {
    main_window: WeakEntity<MainWindow>,
    row: u32,
    column: u32,
    /// Whether the cell has a button (otherwise a new one is created).
    existing: bool,
    dialog: Option<DialogId>,
    label: Entity<InputState>,
    /// The `commands`, one text field per line.
    commands: Vec<CommandLine>,
    color: Entity<ColorPickerState>,
    group: Entity<SelectState<Vec<String>>>,
    /// Problems are shown only for fields that have been changed.
    label_changed: bool,
    commands_changed: bool,
    _subscriptions: Vec<Subscription>,
}

impl ButtonEditor {
    fn new(
        main_window: WeakEntity<MainWindow>,
        row: u32,
        column: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (button, mut groups) = main_window
            .read_with(cx, |main_window, _| {
                let show = main_window.show();
                let groups: Vec<String> = show.groups.iter().map(|g| g.name.clone()).collect();
                (show.button_at(row, column).cloned(), groups)
            })
            .unwrap_or_default();
        groups.insert(0, ALL_GROUP.into());
        let primary = cx.theme().primary;
        let (label, commands, color, group) = match &button {
            Some(button) => (
                button.label.clone(),
                button.commands.clone(),
                Hsla::parse_hex(&button.color).unwrap_or(primary),
                button.group.clone(),
            ),
            None => (
                String::new(),
                vec![String::new()],
                primary,
                ALL_GROUP.into(),
            ),
        };
        let selected = groups.iter().position(|name| *name == group).unwrap_or(0);
        let label = cx.new(|cx| InputState::new(window, cx).default_value(label));
        let color = cx.new(|cx| ColorPickerState::new(window, cx).default_value(color));
        let group =
            cx.new(|cx| SelectState::new(groups, Some(IndexPath::new(selected)), window, cx));
        let subscriptions = vec![cx.subscribe(&label, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.label_changed = true;
                cx.notify();
            }
        })];
        let mut this = Self {
            main_window,
            row,
            column,
            existing: button.is_some(),
            dialog: None,
            label,
            commands: Vec::new(),
            color,
            group,
            label_changed: false,
            commands_changed: false,
            _subscriptions: subscriptions,
        };
        for (index, line) in commands.into_iter().enumerate() {
            this.insert_line(index, line, window, cx);
        }
        this
    }

    /// Inserts a command line with `text` at `index`.
    fn insert_line(
        &mut self,
        index: usize,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let subscription =
            cx.subscribe_in(
                &input,
                window,
                |this, input, event, window, cx| match event {
                    InputEvent::Change => {
                        this.commands_changed = true;
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => this.add_line_after(input, window, cx),
                    _ => {}
                },
            );
        self.commands.insert(
            index,
            CommandLine {
                input: input.clone(),
                _subscription: subscription,
            },
        );
        input
    }

    fn line_index(&self, input: &Entity<InputState>) -> Option<usize> {
        self.commands.iter().position(|line| line.input == *input)
    }

    /// Adds an empty command line below `input` and focuses it.
    fn add_line_after(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.commands.len() >= MAX_COMMAND_LINES {
            return;
        }
        let Some(index) = self.line_index(input) else {
            return;
        };
        let new = self.insert_line(index + 1, String::new(), window, cx);
        new.update(cx, |state, cx| state.focus(window, cx));
        self.commands_changed = true;
        cx.notify();
    }

    /// Removes the command line `input`; the last line is kept.
    fn remove_line(&mut self, input: &Entity<InputState>, cx: &mut Context<Self>) {
        if self.commands.len() <= 1 {
            return;
        }
        if let Some(index) = self.line_index(input) {
            self.commands.remove(index);
            self.commands_changed = true;
            cx.notify();
        }
    }

    fn lines(&self, cx: &App) -> Vec<String> {
        self.commands
            .iter()
            .map(|line| line.input.read(cx).value().to_string())
            .collect()
    }

    fn errors(&self, cx: &App) -> ButtonFieldErrors {
        check_button_fields(&self.label.read(cx).value(), &self.lines(cx))
    }

    fn render_line(&self, line: &CommandLine, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let input = line.input.clone();
        let remove = line.input.clone();
        h_flex()
            .id(ElementId::Name(
                format!("command-line-{}", line.input.entity_id()).into(),
            ))
            .test_support()
            .gap_1()
            .child(
                Input::new(&line.input)
                    .id("line")
                    .font_family(cx.theme().mono_font_family.clone()),
            )
            .child(
                Button::new("add-line")
                    .icon(IconName::Plus)
                    .ghost()
                    .small()
                    .tooltip("Add Line Below")
                    .disabled(self.commands.len() >= MAX_COMMAND_LINES)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.add_line_after(&input, window, cx)
                    })),
            )
            .child(
                Button::new("remove-line")
                    .icon(IconName::Minus)
                    .ghost()
                    .small()
                    .tooltip("Remove Line")
                    .disabled(self.commands.len() <= 1)
                    .on_click(cx.listener(move |this, _, _, cx| this.remove_line(&remove, cx))),
            )
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.errors(cx).is_empty() {
            return;
        }
        let color = self
            .color
            .read(cx)
            .value()
            .unwrap_or(cx.theme().primary)
            .to_hex()
            .to_lowercase();
        let mut button = CommandButton::new(
            self.label.read(cx).value().to_string(),
            self.lines(cx),
            color,
        )
        .at(self.row, self.column);
        if let Some(group) = self.group.read(cx).selected_value() {
            button.group.clone_from(group);
        }
        self.main_window
            .update(cx, |main_window, cx| main_window.put_button(button, cx))
            .ok();
        if let Some(dialog) = self.dialog {
            window.close_dialog_by_id(dialog, cx);
        }
    }

    fn confirm_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        confirm_delete_button(
            self.main_window.clone(),
            self.row,
            self.column,
            self.dialog,
            window,
            cx,
        );
    }
}

impl Render for ButtonEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let errors = self.errors(cx);
        let label_error = errors.label.filter(|_| self.label_changed);
        let commands_error = errors.commands.filter(|_| self.commands_changed);
        let lines: Vec<_> = self
            .commands
            .iter()
            .map(|line| self.render_line(line, cx).into_any_element())
            .collect();
        div().id("button-editor").test_support().child(
            v_form()
                .child(
                    field()
                        .label("Label")
                        .required(true)
                        .when_some(label_error, |field, error| field.error(error))
                        .child(Input::new(&self.label).id("button-label")),
                )
                .child(
                    field()
                        .label("Commands")
                        .required(true)
                        .when_some(commands_error, |field, error| field.error(error))
                        .child(
                            v_flex()
                                .id("button-commands")
                                .test_support()
                                .gap_1()
                                .children(lines),
                        ),
                )
                .child(
                    field().label("Color").child(
                        div()
                            .id("button-color")
                            .test_support()
                            .child(ColorPicker::new(&self.color).accessibility_label("Color")),
                    ),
                )
                .child(
                    field().label("Group").child(
                        Select::new(&self.group)
                            .id("button-group")
                            .accessibility_label("Group"),
                    ),
                ),
        )
    }
}
