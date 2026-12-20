//! The settings dialog (`specs/E2-DSP_Connection/ViewStructure.md`): the show
//! name (E4 F1 S7), the grid size (E3 F1 S1), the DSPs (E2 F1 S1), and the groups (E2 F1 S2).

use lz_ui::component::button::{Button, ButtonVariant, ButtonVariants as _};
use lz_ui::component::checkbox::Checkbox;
use lz_ui::component::dialog::{DialogClose, DialogFooter};
use lz_ui::component::form::{field, v_form};
use lz_ui::component::input::{Input, InputEvent, InputState};
use lz_ui::component::tab::{Tab, TabBar};
use lz_ui::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use lz_ui::prelude::*;
use lz_ui::{
    AnyElement, App, Context, ElementId, Entity, FontWeight, SharedString, Subscription,
    TestSupportExt as _, WeakEntity, Window, div, px,
};

use super::main_window::MainWindow;
use crate::model::{
    ALL_GROUP, DEFAULT_PORT, DspFieldErrors, DspGroup, Show, parse_grid_size, show_name_error,
};

const TABS: [&str; 3] = ["Show", "DSPs", "Groups"];
const SHOW_TAB: usize = 0;
const DSPS_TAB: usize = 1;
const GROUPS_TAB: usize = 2;

/// Opens the settings dialog for the show of `main_window`. Closing it checks
/// the DSPs (E2 F3 S1).
pub fn open_settings_dialog(main_window: Entity<MainWindow>, window: &mut Window, cx: &mut App) {
    let show = main_window.read(cx).show().clone();
    let weak = main_window.downgrade();
    let view = cx.new(|cx| SettingsView::new(weak, show, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        let main_window = main_window.clone();
        dialog
            .title("Settings")
            .width(px(560.))
            .close_button(false)
            .child(view.clone())
            .footer(
                DialogFooter::new().child(
                    div()
                        .flex_none()
                        .child(DialogClose::new().trigger(|button| button.label("Close"))),
                ),
            )
            // `enter` saves a DSP or group form; it must not close the dialog.
            .on_ok(|_, _, _| false)
            .on_close(move |_, _, cx| {
                main_window.update(cx, |main_window, cx| main_window.check_dsps(cx).detach());
            })
    });
}

/// A DSP being added (`index` is `None`) or edited.
struct DspForm {
    index: Option<usize>,
    errors: DspFieldErrors,
}

/// A group being added (`index` is `None`) or edited.
struct GroupForm {
    index: Option<usize>,
    members: Vec<String>,
    error: Option<String>,
}

/// The content of the settings dialog. Edits a copy of the show and hands
/// every valid change to the main window right away.
pub struct SettingsView {
    main_window: WeakEntity<MainWindow>,
    show: Show,
    tab: usize,
    show_name: Entity<InputState>,
    show_name_error: Option<String>,
    grid_columns: Entity<InputState>,
    grid_columns_error: Option<String>,
    grid_rows: Entity<InputState>,
    grid_rows_error: Option<String>,
    dsp_form: Option<DspForm>,
    dsp_name: Entity<InputState>,
    dsp_ip_address: Entity<InputState>,
    dsp_port: Entity<InputState>,
    group_form: Option<GroupForm>,
    group_name: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    fn new(
        main_window: WeakEntity<MainWindow>,
        show: Show,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = show.name.clone();
        let show_name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let (columns, rows) = (show.grid.columns.to_string(), show.grid.rows.to_string());
        let grid_columns = cx.new(|cx| InputState::new(window, cx).default_value(columns));
        let grid_rows = cx.new(|cx| InputState::new(window, cx).default_value(rows));
        let dsp_name = cx.new(|cx| InputState::new(window, cx));
        let dsp_ip_address = cx.new(|cx| InputState::new(window, cx));
        let dsp_port = cx.new(|cx| InputState::new(window, cx));
        let group_name = cx.new(|cx| InputState::new(window, cx));
        let mut subscriptions = vec![
            cx.subscribe_in(&show_name, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let name = state.read(cx).value().to_string();
                    this.rename_show(name, window, cx);
                }
            }),
            cx.subscribe_in(&grid_columns, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();
                    this.set_grid_columns(&value, window, cx);
                }
            }),
            cx.subscribe_in(&grid_rows, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();
                    this.set_grid_rows(&value, window, cx);
                }
            }),
        ];
        for input in [&dsp_name, &dsp_ip_address, &dsp_port] {
            subscriptions.push(
                cx.subscribe_in(input, window, |this, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.save_dsp(window, cx);
                    }
                }),
            );
        }
        subscriptions.push(
            cx.subscribe_in(&group_name, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.save_group(window, cx);
                }
            }),
        );
        Self {
            main_window,
            show,
            tab: SHOW_TAB,
            show_name,
            show_name_error: None,
            grid_columns,
            grid_columns_error: None,
            grid_rows,
            grid_rows_error: None,
            dsp_form: None,
            dsp_name,
            dsp_ip_address,
            dsp_port,
            group_form: None,
            group_name,
            _subscriptions: subscriptions,
        }
    }

    /// Hands the show to the main window.
    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let show = self.show.clone();
        self.main_window
            .update(cx, |main_window, cx| main_window.set_show(show, window, cx))
            .ok();
        cx.notify();
    }

    fn select_tab(&mut self, tab: usize, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.notify();
    }

    // Show (E4 F1 S7)

    fn rename_show(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        self.show_name_error = show_name_error(&name);
        if self.show_name_error.is_none() {
            self.show.name = name;
            self.commit(window, cx);
        }
        cx.notify();
    }

    // Grid size (E3 F1 S1)

    fn set_grid_columns(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        match parse_grid_size("Columns", value) {
            Ok(columns) => {
                self.grid_columns_error = None;
                self.show.grid.columns = columns;
                self.commit(window, cx);
            }
            Err(error) => self.grid_columns_error = Some(error),
        }
        cx.notify();
    }

    fn set_grid_rows(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        match parse_grid_size("Rows", value) {
            Ok(rows) => {
                self.grid_rows_error = None;
                self.show.grid.rows = rows;
                self.commit(window, cx);
            }
            Err(error) => self.grid_rows_error = Some(error),
        }
        cx.notify();
    }

    // DSPs (E2 F1 S1)

    fn edit_dsp(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let dsp = index.and_then(|index| self.show.dsps.get(index));
        let (name, ip_address, port) = match dsp {
            Some(dsp) => (dsp.name.clone(), dsp.ip_address.clone(), dsp.port),
            None => (String::new(), String::new(), DEFAULT_PORT),
        };
        self.dsp_name.update(cx, |state, cx| {
            state.set_value(name, window, cx);
            state.focus(window, cx);
        });
        self.dsp_ip_address
            .update(cx, |state, cx| state.set_value(ip_address, window, cx));
        self.dsp_port.update(cx, |state, cx| {
            state.set_value(port.to_string(), window, cx)
        });
        self.dsp_form = Some(DspForm {
            index,
            errors: DspFieldErrors::default(),
        });
        cx.notify();
    }

    fn save_dsp(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &mut self.dsp_form else {
            return;
        };
        let value = |input: &Entity<InputState>| input.read(cx).value().to_string();
        let (name, ip_address, port) = (
            value(&self.dsp_name),
            value(&self.dsp_ip_address),
            value(&self.dsp_port),
        );
        match self.show.check_dsp(form.index, &name, &ip_address, &port) {
            Ok(dsp) => {
                self.show.put_dsp(form.index, dsp);
                self.dsp_form = None;
                self.commit(window, cx);
            }
            Err(errors) => form.errors = errors,
        }
        cx.notify();
    }

    fn cancel_dsp(&mut self, cx: &mut Context<Self>) {
        self.dsp_form = None;
        cx.notify();
    }

    fn confirm_delete_dsp(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let this = this.clone();
            let name = name.clone();
            dialog
                .confirm()
                .title(format!("Delete DSP \u{201c}{name}\u{201d}?"))
                .description("It is also removed from every group.")
                .ok_text("Delete")
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    this.update(cx, |this, cx| {
                        this.show.remove_dsp(&name);
                        this.commit(window, cx);
                    })
                    .ok();
                    true
                })
        });
    }

    // Groups (E2 F1 S2)

    fn edit_group(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let group = index.and_then(|index| self.show.groups.get(index));
        let (name, members) = match group {
            Some(group) => (group.name.clone(), group.dsps.clone()),
            None => (String::new(), Vec::new()),
        };
        self.group_name.update(cx, |state, cx| {
            state.set_value(name, window, cx);
            state.focus(window, cx);
        });
        self.group_form = Some(GroupForm {
            index,
            members,
            error: None,
        });
        cx.notify();
    }

    fn toggle_member(&mut self, dsp: &str, member: bool, cx: &mut Context<Self>) {
        let Some(form) = &mut self.group_form else {
            return;
        };
        form.members.retain(|name| name != dsp);
        if member {
            form.members.push(dsp.to_string());
        }
        cx.notify();
    }

    fn save_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &mut self.group_form else {
            return;
        };
        let name = self.group_name.read(cx).value().to_string();
        form.error = self.show.group_name_error(form.index, &name);
        if form.error.is_none() {
            let mut group = DspGroup::new(name);
            // Members in the order of the DSPs of the show.
            group.dsps = self
                .show
                .dsps
                .iter()
                .filter(|dsp| form.members.contains(&dsp.name))
                .map(|dsp| dsp.name.clone())
                .collect();
            self.show.put_group(form.index, group);
            self.group_form = None;
            self.commit(window, cx);
        }
        cx.notify();
    }

    fn cancel_group(&mut self, cx: &mut Context<Self>) {
        self.group_form = None;
        cx.notify();
    }

    fn confirm_delete_group(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let this = this.clone();
            let name = name.clone();
            dialog
                .confirm()
                .title(format!("Delete group \u{201c}{name}\u{201d}?"))
                .ok_text("Delete")
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    this.update(cx, |this, cx| {
                        this.show.remove_group(&name);
                        this.commit(window, cx);
                    })
                    .ok();
                    true
                })
        });
    }

    // Rendering

    fn render_show_tab(&self) -> AnyElement {
        v_form()
            .child(
                field()
                    .label("Name")
                    .required(true)
                    .when_some(self.show_name_error.clone(), |field, error| {
                        field.error(error)
                    })
                    .child(Input::new(&self.show_name).id("show-name-input")),
            )
            .child(input_field(
                "Columns",
                "grid-columns",
                &self.grid_columns,
                &self.grid_columns_error,
            ))
            .child(input_field(
                "Rows",
                "grid-rows",
                &self.grid_rows,
                &self.grid_rows_error,
            ))
            .into_any_element()
    }

    fn render_dsps_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(form) = &self.dsp_form {
            let title = if form.index.is_some() {
                "Edit DSP"
            } else {
                "New DSP"
            };
            return v_flex()
                .id("dsp-form")
                .test_support()
                .gap_3()
                .child(form_header(
                    title,
                    cx.listener(|this, _, _, cx| this.cancel_dsp(cx)),
                    cx.listener(|this, _, window, cx| this.save_dsp(window, cx)),
                ))
                .child(
                    v_form()
                        .child(input_field(
                            "Name",
                            "dsp-name",
                            &self.dsp_name,
                            &form.errors.name,
                        ))
                        .child(input_field(
                            "IP Address",
                            "dsp-ip-address",
                            &self.dsp_ip_address,
                            &form.errors.ip_address,
                        ))
                        .child(input_field(
                            "Port",
                            "dsp-port",
                            &self.dsp_port,
                            &form.errors.port,
                        )),
                )
                .into_any_element();
        }
        let rows = self.show.dsps.iter().enumerate().map(|(index, dsp)| {
            let name = dsp.name.clone();
            list_row(
                ElementId::Name(format!("dsp-{}", dsp.name).into()),
                dsp.name.clone(),
                format!("{}:{}", dsp.ip_address, dsp.port),
                cx,
            )
            .child(Button::new("edit").small().label("Edit").on_click(
                cx.listener(move |this, _, window, cx| this.edit_dsp(Some(index), window, cx)),
            ))
            .child(
                Button::new("delete")
                    .small()
                    .label("Delete")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_delete_dsp(name.clone(), window, cx)
                    })),
            )
            .into_any_element()
        });
        list(
            "dsp-list",
            "DSPs",
            "This show has no DSPs.",
            rows.collect(),
            cx.listener(|this, _, window, cx| this.edit_dsp(None, window, cx)),
            cx,
        )
    }

    fn render_groups_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(form) = &self.group_form {
            let title = if form.index.is_some() {
                "Edit Group"
            } else {
                "New Group"
            };
            let members = if self.show.dsps.is_empty() {
                muted("This show has no DSPs.", cx).into_any_element()
            } else {
                v_flex()
                    .gap_2()
                    .children(self.show.dsps.iter().map(|dsp| {
                        let name = dsp.name.clone();
                        Checkbox::new(ElementId::Name(format!("member-{name}").into()))
                            .label(dsp.name.clone())
                            .checked(form.members.contains(&dsp.name))
                            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                this.toggle_member(&name, *checked, cx)
                            }))
                    }))
                    .into_any_element()
            };
            return v_flex()
                .id("group-form")
                .test_support()
                .gap_3()
                .child(form_header(
                    title,
                    cx.listener(|this, _, _, cx| this.cancel_group(cx)),
                    cx.listener(|this, _, window, cx| this.save_group(window, cx)),
                ))
                .child(
                    v_form()
                        .child(input_field(
                            "Name",
                            "group-name",
                            &self.group_name,
                            &form.error,
                        ))
                        .child(field().label("DSPs").child(members)),
                )
                .into_any_element();
        }
        let all = list_row(
            ElementId::Name(format!("group-{ALL_GROUP}").into()),
            ALL_GROUP,
            members_text(self.show.dsps.iter().map(|dsp| dsp.name.as_str())),
            cx,
        )
        .into_any_element();
        let rows = self.show.groups.iter().enumerate().map(|(index, group)| {
            let name = group.name.clone();
            let users: Vec<&str> = self
                .show
                .buttons_using_group(&group.name)
                .iter()
                .map(|button| button.label.as_str())
                .collect();
            let used_by = (!users.is_empty()).then(|| format!("Used by {}", users.join(", ")));
            let row = list_row(
                ElementId::Name(format!("group-{}", group.name).into()),
                group.name.clone(),
                members_text(group.dsps.iter().map(String::as_str)),
                cx,
            )
            .child(Button::new("edit").small().label("Edit").on_click(
                cx.listener(move |this, _, window, cx| this.edit_group(Some(index), window, cx)),
            ))
            .child(
                Button::new("delete")
                    .small()
                    .label("Delete")
                    .disabled(used_by.is_some())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_delete_group(name.clone(), window, cx)
                    })),
            );
            v_flex()
                .gap_1()
                .child(row)
                .when_some(used_by, |this, used_by| {
                    this.child(
                        text("used-by", used_by)
                            .text_sm()
                            .text_color(cx.theme().muted_foreground),
                    )
                })
                .into_any_element()
        });
        list(
            "group-list",
            "Groups",
            "",
            std::iter::once(all).chain(rows).collect(),
            cx.listener(|this, _, window, cx| this.edit_group(None, window, cx)),
            cx,
        )
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.tab {
            DSPS_TAB => self.render_dsps_tab(cx),
            GROUPS_TAB => self.render_groups_tab(cx),
            _ => self.render_show_tab(),
        };
        v_flex()
            .id("settings")
            .test_support()
            .gap_4()
            .child(
                TabBar::new("settings-tabs")
                    .underline()
                    .selected_index(self.tab)
                    .children(TABS.map(|label| Tab::new().label(label)))
                    .on_click(cx.listener(|this, tab: &usize, _, cx| this.select_tab(*tab, cx))),
            )
            .child(content)
    }
}

/// Text in an observed element whose accessible label is the text itself.
fn text(id: impl Into<ElementId>, text: impl Into<SharedString>) -> impl IntoElement + Styled {
    let text = text.into();
    div()
        .id(id)
        .test_support()
        .aria_label(text.clone())
        .child(text)
}

fn muted(content: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(content.into())
}

/// `name, name, …`, or a note that there are none.
fn members_text<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    if names.is_empty() {
        "No DSPs".into()
    } else {
        names.join(", ")
    }
}

/// A labeled text field with its problem next to it.
fn input_field(
    label: &'static str,
    id: &'static str,
    state: &Entity<InputState>,
    error: &Option<String>,
) -> lz_ui::component::form::Field {
    field()
        .label(label)
        .required(true)
        .when_some(error.clone(), |field, error| field.error(error))
        .child(Input::new(state).id(id))
}

/// The title of a form with its `Cancel` and `Save` buttons, kept above the
/// fields so they stay visible in a small window.
fn form_header(
    title: &'static str,
    on_cancel: impl Fn(&lz_ui::ClickEvent, &mut Window, &mut App) + 'static,
    on_save: impl Fn(&lz_ui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(Button::new("cancel").label("Cancel").on_click(on_cancel))
        .child(
            Button::new("save")
                .primary()
                .label("Save")
                .on_click(on_save),
        )
}

/// A row with a name and a detail line; actions are added as children.
fn list_row(
    id: ElementId,
    name: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    cx: &App,
) -> impl IntoElement + ParentElement {
    h_flex()
        .id(id)
        .test_support()
        .gap_2()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    text("name", name)
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    text("detail", detail)
                        .truncate()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground),
                ),
        )
}

/// A list with an `Add` button, or the `empty` note when it has no rows.
fn list(
    id: &'static str,
    label: &'static str,
    empty: &'static str,
    rows: Vec<AnyElement>,
    on_add: impl Fn(&lz_ui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    v_flex()
        .gap_3()
        .child(
            v_flex()
                .id(id)
                .test_support()
                .aria_label(label)
                .when(rows.is_empty(), |this| this.child(muted(empty, cx)))
                .children(rows),
        )
        .child(h_flex().child(Button::new("add").label("Add").on_click(on_add)))
        .into_any_element()
}
