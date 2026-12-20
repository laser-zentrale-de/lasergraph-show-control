//! The unsaved changes dialog (E4 F1 S6).

use std::cell::RefCell;
use std::rc::Rc;

use lz_ui::component::WindowExt as _;
use lz_ui::component::button::{Button, ButtonVariants as _};
use lz_ui::component::dialog::DialogFooter;
use lz_ui::prelude::*;
use lz_ui::{App, Entity, SharedString, TestSupportExt as _, Window, div};

use super::main_window::MainWindow;

type Continue = Box<dyn FnOnce(&mut Window, &mut App)>;

/// Runs `then` right away if the show of `main_window` has no unsaved
/// changes; otherwise asks first whether to save them. `Save` continues only
/// if saving succeeds, `Don't Save` continues without saving, and `Cancel`
/// does not continue.
pub fn confirm_unsaved_changes(
    main_window: Entity<MainWindow>,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    if !main_window.read(cx).has_unsaved_changes() {
        then(window, cx);
        return;
    }
    let title = SharedString::from(format!(
        "Save changes to \u{201c}{}\u{201d}?",
        main_window.read(cx).show().name
    ));
    let then: Rc<RefCell<Option<Continue>>> = Rc::new(RefCell::new(Some(Box::new(then))));
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let save = {
            let (main_window, then) = (main_window.clone(), then.clone());
            move |_: &_, window: &mut Window, cx: &mut App| {
                window.close_dialog(cx);
                let save = main_window.update(cx, |main_window, cx| main_window.save(cx));
                let (main_window, then) = (main_window.clone(), then.clone());
                window
                    .spawn(cx, async move |cx| {
                        save.await;
                        cx.update(|window, cx| {
                            if !main_window.read(cx).has_unsaved_changes()
                                && let Some(then) = then.borrow_mut().take()
                            {
                                then(window, cx);
                            }
                        })
                        .ok();
                    })
                    .detach();
            }
        };
        let discard = {
            let then = then.clone();
            move |_: &_, window: &mut Window, cx: &mut App| {
                window.close_dialog(cx);
                if let Some(then) = then.borrow_mut().take() {
                    then(window, cx);
                }
            }
        };
        dialog
            .title(
                div()
                    .id("unsaved-title")
                    .test_support()
                    .aria_label(title.clone())
                    .child(title.clone()),
            )
            .description("Your changes will be lost if you don’t save them.")
            .footer(
                DialogFooter::new()
                    .child(
                        div().flex_none().child(
                            Button::new("unsaved-dont-save")
                                .label("Don’t Save")
                                .on_click(discard),
                        ),
                    )
                    .child(
                        div().flex_none().child(
                            Button::new("unsaved-cancel")
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        ),
                    )
                    .child(
                        div().flex_none().child(
                            Button::new("unsaved-save")
                                .primary()
                                .label("Save")
                                .on_click(save),
                        ),
                    ),
            )
    });
}
