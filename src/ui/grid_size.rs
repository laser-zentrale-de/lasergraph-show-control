//! The grid size dialog (E3 F1 S1, `specs/E3-Command_Buttons/ViewStructure.md`).

use lz_ui::component::WindowExt as _;
use lz_ui::component::dialog::{DialogClose, DialogFooter};
use lz_ui::component::form::{field, v_form};
use lz_ui::component::input::{Input, InputEvent, InputState};
use lz_ui::prelude::*;
use lz_ui::{App, Context, Entity, Subscription, TestSupportExt as _, WeakEntity, Window, div, px};

use super::main_window::MainWindow;
use crate::model::parse_grid_size;

/// Opens the grid size dialog for the show of `main_window`.
pub fn open_grid_size_dialog(main_window: Entity<MainWindow>, window: &mut Window, cx: &mut App) {
    let weak = main_window.downgrade();
    let view = cx.new(|cx| GridSizeView::new(weak, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Grid Size")
            .width(px(360.))
            .close_button(false)
            .child(view.clone())
            .footer(
                DialogFooter::new().child(
                    div()
                        .flex_none()
                        .child(DialogClose::new().trigger(|button| button.label("Close"))),
                ),
            )
    });
}

/// The content of the grid size dialog. Hands every valid size to the main
/// window right away.
pub struct GridSizeView {
    main_window: WeakEntity<MainWindow>,
    columns: Entity<InputState>,
    columns_error: Option<String>,
    rows: Entity<InputState>,
    rows_error: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl GridSizeView {
    fn new(
        main_window: WeakEntity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let grid = main_window
            .read_with(cx, |main_window, _| main_window.show().grid)
            .unwrap_or_default();
        let columns = grid.columns.to_string();
        let rows = grid.rows.to_string();
        let columns = cx.new(|cx| InputState::new(window, cx).default_value(columns));
        let rows = cx.new(|cx| InputState::new(window, cx).default_value(rows));
        let subscriptions = vec![
            cx.subscribe_in(&columns, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();
                    this.set_columns(&value, cx);
                }
            }),
            cx.subscribe_in(&rows, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();
                    this.set_rows(&value, cx);
                }
            }),
        ];
        Self {
            main_window,
            columns,
            columns_error: None,
            rows,
            rows_error: None,
            _subscriptions: subscriptions,
        }
    }

    fn set_columns(&mut self, value: &str, cx: &mut Context<Self>) {
        self.columns_error = parse_grid_size("Columns", value)
            .and_then(|columns| {
                self.update_show(cx, |main_window, cx| {
                    main_window.set_grid_columns(columns, cx)
                })
            })
            .err();
        cx.notify();
    }

    fn set_rows(&mut self, value: &str, cx: &mut Context<Self>) {
        self.rows_error = parse_grid_size("Rows", value)
            .and_then(|rows| {
                self.update_show(cx, |main_window, cx| main_window.set_grid_rows(rows, cx))
            })
            .err();
        cx.notify();
    }

    fn update_show(
        &self,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut MainWindow, &mut Context<MainWindow>) -> Result<(), String>,
    ) -> Result<(), String> {
        self.main_window
            .update(cx, |main_window, cx| {
                let result = update(main_window, cx);
                cx.notify();
                result
            })
            .unwrap_or(Ok(()))
    }
}

impl Render for GridSizeView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().id("grid-size").test_support().child(
            v_form()
                .child(
                    field()
                        .label("Columns")
                        .required(true)
                        .when_some(self.columns_error.clone(), |field, error| {
                            field.error(error)
                        })
                        .child(Input::new(&self.columns).id("grid-columns")),
                )
                .child(
                    field()
                        .label("Rows")
                        .required(true)
                        .when_some(self.rows_error.clone(), |field, error| field.error(error))
                        .child(Input::new(&self.rows).id("grid-rows")),
                ),
        )
    }
}
