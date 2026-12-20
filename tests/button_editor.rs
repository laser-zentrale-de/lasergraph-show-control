//! UI integration tests for the button editor (E3 F2 S1–S3) and its entries
//! in the grid context menu (E3 F1 S3).

extern crate lz_ui as gpui;

mod common;

use lz_ui::component::WindowExt as _;
use lz_ui::test::{TestQueryExt as _, TestWindowExt as _};
use lz_ui::{AnyWindowHandle, AppContext as _, ElementId, Entity, TestAppContext, Window};

use lasergraph_show_control::model::{CommandButton, DspGroup, Show};
use lasergraph_show_control::ui::MainWindow;

use common::{SMALL, menu_action, menu_entry, open};

fn button(label: &str, row: u32, column: u32) -> CommandButton {
    CommandButton::new(label, vec!["root".into(), "film1".into()], "#ff0000").at(row, column)
}

/// A 4 × 4 grid with `buttons` and the group `Stage`.
fn example(buttons: Vec<CommandButton>) -> Show {
    let mut show = Show::default();
    show.groups = vec![DspGroup::new("Stage")];
    show.buttons = buttons;
    show
}

/// Opens the main window with `show`.
async fn opened(
    cx: &mut TestAppContext,
    show: Show,
    edit_mode: bool,
) -> (AnyWindowHandle, Entity<MainWindow>) {
    let (handle, view) = open(cx, SMALL).await;
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| view.set_show(show, window, cx))
    })
    .unwrap();
    frames(handle, cx);
    if edit_mode {
        press(handle, cx, "secondary-e");
    }
    (handle, view)
}

/// Renders twice: the grid lays out with the size measured in the first.
fn frames(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.run_until_parked();
    act(handle, cx, |window, cx| window.render_frame(cx));
    act(handle, cx, |window, cx| window.render_frame(cx));
}

fn act<R>(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut lz_ui::App) -> R,
) -> R {
    cx.update_window(handle, |_, window, cx| f(window, cx))
        .unwrap()
}

/// Runs `f` and lets the window settle.
fn run(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut lz_ui::App),
) {
    act(handle, cx, f);
    frames(handle, cx);
}

fn press(handle: AnyWindowHandle, cx: &mut TestAppContext, key: &str) {
    run(handle, cx, |window, cx| window.press(key, cx));
}

fn click(handle: AnyWindowHandle, cx: &mut TestAppContext, id: &str) {
    let id = id.to_string();
    run(handle, cx, |window, cx| window.click(id, cx));
}

fn click_cell(handle: AnyWindowHandle, cx: &mut TestAppContext, row: u32, column: u32) {
    run(handle, cx, |window, cx| {
        window.click(format!("cell-{row}-{column}"), cx)
    });
}

fn editor_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    act(handle, cx, |window, _| {
        window.try_find("button-editor").is_some()
    })
}

fn any_dialog_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    act(handle, cx, |window, cx| window.has_active_dialog(cx))
}

/// Replaces the text of the editor field `id`.
fn fill(handle: AnyWindowHandle, cx: &mut TestAppContext, id: &'static str, text: &str) {
    run(handle, cx, |window, cx| {
        window.within("button-editor").click(id, cx);
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        window.input(text, cx);
    });
}

fn value(handle: AnyWindowHandle, cx: &mut TestAppContext, id: &'static str) -> String {
    act(handle, cx, |window, _| {
        let field = window.within("button-editor").find(id);
        field.value().unwrap_or_default().to_string()
    })
}

/// The ids of the command line rows, top to bottom.
fn line_rows(handle: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<ElementId> {
    act(handle, cx, |window, _| {
        let mut rows: Vec<_> = window
            .within("button-commands")
            .find_all("line")
            .into_iter()
            .map(|input| {
                let row = input
                    .path()
                    .iter()
                    .find(|id| matches!(id, ElementId::Name(name) if name.starts_with("command-line-")))
                    .cloned()
                    .expect("line row");
                (input.bounds().top(), row)
            })
            .collect();
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        rows.into_iter().map(|(_, row)| row).collect()
    })
}

/// The text of every command line, top to bottom.
fn lines(handle: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    line_rows(handle, cx)
        .into_iter()
        .map(|row| {
            act(handle, cx, |window, _| {
                let line = window.within(row).find("line");
                line.value().unwrap_or_default().to_string()
            })
        })
        .collect()
}

/// Clicks `id` (`line`, `add-line`, or `remove-line`) in command line `index`.
fn click_line(handle: AnyWindowHandle, cx: &mut TestAppContext, index: usize, id: &'static str) {
    let row = line_rows(handle, cx)[index].clone();
    run(handle, cx, |window, cx| window.within(row).click(id, cx));
}

fn line_button_disabled(
    handle: AnyWindowHandle,
    cx: &mut TestAppContext,
    index: usize,
    id: &'static str,
) -> bool {
    let row = line_rows(handle, cx)[index].clone();
    act(handle, cx, |window, _| {
        window.within(row).find(id).disabled() == Some(true)
    })
}

/// Replaces the text of command line `index`.
fn fill_line(handle: AnyWindowHandle, cx: &mut TestAppContext, index: usize, text: &str) {
    click_line(handle, cx, index, "line");
    run(handle, cx, |window, cx| {
        window.press("secondary-a", cx);
        window.press("backspace", cx);
        window.input(text, cx);
    });
}

fn group(handle: AnyWindowHandle, cx: &mut TestAppContext) -> String {
    act(handle, cx, |window, _| {
        let group = window.within("button-editor").find("button-group");
        group.value().unwrap_or_default().to_string()
    })
}

fn has_text(handle: AnyWindowHandle, cx: &mut TestAppContext, text: &str) -> bool {
    act(handle, cx, |window, _| {
        !window.find_all_by_label(text).is_empty()
            || lz_ui::base::test_support::texts(window)
                .iter()
                .any(|candidate| candidate.text().contains(text))
    })
}

fn save_disabled(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    act(handle, cx, |window, _| {
        window.find("save").disabled() == Some(true)
    })
}

fn show(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Show {
    view.read_with(cx, |view, _| view.show().clone())
}

fn right_click(handle: AnyWindowHandle, cx: &mut TestAppContext, id: String) {
    run(handle, cx, |window, cx| window.right_click(id, cx));
}

/// Clicks the context menu entry `label`.
fn menu_click(handle: AnyWindowHandle, cx: &mut TestAppContext, label: &str) {
    let label = label.to_string();
    run(handle, cx, |window, cx| {
        let menu = window.within("popup-menu");
        let index = (0usize..)
            .map_while(|i| menu.try_find(i).map(|item| (i, item)))
            .find(|(_, item)| item.label() == Some(label.as_str()))
            .map(|(i, _)| i)
            .expect("menu entry");
        window.within("popup-menu").click(index, cx);
    });
}

// E3 F2 S1 — Create Button

#[lz_ui::test]
async fn clicking_an_empty_cell_creates_a_button_in_that_cell(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![button("A", 1, 1)]), true).await;

    click_cell(handle, cx, 2, 3);
    assert!(editor_open(handle, cx));
    fill(handle, cx, "button-label", "Intro");
    fill_line(handle, cx, 0, "root");
    press(handle, cx, "enter");
    act(handle, cx, |window, cx| window.input("film1", cx));
    press(handle, cx, "enter");
    click(handle, cx, "save");

    assert!(!editor_open(handle, cx));
    let show = show(&view, cx);
    let new = show.button_at(2, 3).expect("created in its cell");
    assert_eq!(new.label, "Intro");
    assert_eq!(new.commands, ["root", "film1", ""], "empty lines are kept");
    assert_eq!(new.group, "All", "preset group");
    assert_eq!(new.color, "#03a9f4", "preset to the theme's primary color");
    assert_eq!(show.button_at(1, 1), Some(&button("A", 1, 1)), "not moved");
    assert_eq!(show.buttons.len(), 2);
}

#[lz_ui::test]
async fn add_button_uses_the_first_empty_cell(cx: &mut TestAppContext) {
    let (handle, view) = opened(
        cx,
        example(vec![
            button("A", 1, 1),
            button("B", 1, 2),
            button("C", 2, 1),
        ]),
        true,
    )
    .await;
    assert!(
        !cx.update(|cx| menu_entry(cx, "Edit", "Add Button")).1,
        "enabled"
    );

    let action = cx.update(|cx| menu_action(cx, "Edit", "Add Button"));
    run(handle, cx, |window, cx| window.dispatch_action(action, cx));
    fill(handle, cx, "button-label", "D");
    fill_line(handle, cx, 0, "x");
    click(handle, cx, "save");
    assert_eq!(show(&view, cx).button_at(1, 3).unwrap().label, "D");

    press(handle, cx, "secondary-b");
    fill(handle, cx, "button-label", "E");
    fill_line(handle, cx, 0, "x");
    click(handle, cx, "save");
    assert_eq!(show(&view, cx).button_at(1, 4).unwrap().label, "E");
}

#[lz_ui::test]
async fn a_full_grid_shows_a_message_and_opens_no_editor(cx: &mut TestAppContext) {
    let mut show = example(vec![button("A", 1, 1)]);
    show.grid.columns = 1;
    show.grid.rows = 1;
    let (handle, view) = opened(cx, show, true).await;

    press(handle, cx, "secondary-b");

    assert!(!editor_open(handle, cx));
    let messages = view.read_with(cx, |view, cx| {
        let messages = view.messages().read(cx).messages();
        messages
            .iter()
            .map(|m| m.text().to_string())
            .collect::<Vec<_>>()
    });
    assert_eq!(
        messages,
        ["The grid is full. Make it larger to add a button."]
    );
}

#[lz_ui::test]
async fn add_button_does_nothing_in_play_mode(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![button("A", 1, 1)]), false).await;
    assert!(
        cx.update(|cx| menu_entry(cx, "Edit", "Add Button")).1,
        "disabled"
    );

    press(handle, cx, "secondary-b");
    assert!(!editor_open(handle, cx));
    let action = cx.update(|cx| menu_action(cx, "Edit", "Add Button"));
    run(handle, cx, |window, cx| window.dispatch_action(action, cx));
    assert!(!editor_open(handle, cx));
    assert_eq!(show(&view, cx).buttons.len(), 1);
}

#[lz_ui::test]
async fn the_group_offers_all_and_every_group(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![]), true).await;
    click_cell(handle, cx, 1, 1);
    assert_eq!(group(handle, cx), "All", "preset");

    run(handle, cx, |window, cx| {
        window.within("button-editor").click("button-group", cx)
    });
    assert!(has_text(handle, cx, "Stage"));
    run(handle, cx, |window, cx| {
        let stage = window.find_all_by_label("Stage");
        let id = stage.last().unwrap().path().last().cloned().unwrap();
        window.click(id, cx);
    });
    fill(handle, cx, "button-label", "A");
    fill_line(handle, cx, 0, "x");
    click(handle, cx, "save");

    assert_eq!(show(&view, cx).button_at(1, 1).unwrap().group, "Stage");
}

#[lz_ui::test]
async fn invalid_fields_show_their_problem_and_disable_save(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![]), true).await;
    click_cell(handle, cx, 1, 1);
    assert!(save_disabled(handle, cx), "a new button has no label");

    fill(handle, cx, "button-label", "A");
    fill_line(handle, cx, 0, "x");
    assert!(!save_disabled(handle, cx));

    fill(handle, cx, "button-label", "");
    assert!(has_text(handle, cx, "Label is required."));
    assert!(save_disabled(handle, cx));
    fill(handle, cx, "button-label", &"x".repeat(41));
    assert!(has_text(
        handle,
        cx,
        "Label can have at most 40 characters."
    ));
    assert!(save_disabled(handle, cx));
    fill(handle, cx, "button-label", &"x".repeat(40));
    assert!(!save_disabled(handle, cx));

    fill_line(handle, cx, 0, &"x".repeat(256));
    assert!(has_text(
        handle,
        cx,
        "Line 1 is longer than 255 characters."
    ));
    assert!(save_disabled(handle, cx));

    click(handle, cx, "save");
    assert!(editor_open(handle, cx));
    assert!(show(&view, cx).buttons.is_empty());
}

#[lz_ui::test]
async fn cancel_and_escape_add_no_button(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![]), true).await;

    click_cell(handle, cx, 1, 1);
    fill(handle, cx, "button-label", "A");
    fill_line(handle, cx, 0, "x");
    run(handle, cx, |window, cx| {
        let cancel = window.find_all_by_label("Cancel");
        let id = cancel[0].path().last().cloned().unwrap();
        window.click(id, cx);
    });
    assert!(!editor_open(handle, cx));

    click_cell(handle, cx, 1, 1);
    fill(handle, cx, "button-label", "A");
    press(handle, cx, "escape");
    assert!(!editor_open(handle, cx));

    assert!(show(&view, cx).buttons.is_empty());
}

#[lz_ui::test]
async fn commands_have_one_text_field_per_line(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![]), true).await;
    click_cell(handle, cx, 1, 1);

    assert_eq!(lines(handle, cx), [""], "a new button has one empty line");
    assert!(line_button_disabled(handle, cx, 0, "remove-line"));

    fill(handle, cx, "button-label", "A");
    fill_line(handle, cx, 0, "root");
    press(handle, cx, "enter");
    act(handle, cx, |window, cx| window.input("film2", cx));
    frames(handle, cx);
    assert_eq!(
        lines(handle, cx),
        ["root", "film2"],
        "enter adds a line below"
    );

    click_line(handle, cx, 0, "add-line");
    assert_eq!(
        lines(handle, cx),
        ["root", "", "film2"],
        "+ adds a line below"
    );
    act(handle, cx, |window, cx| window.input("film1", cx));
    frames(handle, cx);
    assert_eq!(lines(handle, cx), ["root", "film1", "film2"], "focused");

    assert!(!line_button_disabled(handle, cx, 0, "remove-line"));
    click_line(handle, cx, 2, "remove-line");
    assert_eq!(lines(handle, cx), ["root", "film1"]);

    click(handle, cx, "save");
    assert_eq!(show(&view, cx).buttons[0].commands, ["root", "film1"]);
}

#[lz_ui::test]
async fn add_line_is_disabled_at_100_lines(cx: &mut TestAppContext) {
    let mut full = button("A", 1, 1);
    full.commands = vec!["x".into(); 100];
    let (handle, _) = opened(cx, example(vec![full]), true).await;
    run(handle, cx, |window, cx| {
        window.click("command-button-1-1", cx)
    });

    assert_eq!(lines(handle, cx).len(), 100);
    assert!(line_button_disabled(handle, cx, 0, "add-line"));
    click_line(handle, cx, 0, "line");
    press(handle, cx, "enter");
    assert_eq!(lines(handle, cx).len(), 100);

    click_line(handle, cx, 0, "remove-line");
    assert!(!line_button_disabled(handle, cx, 0, "add-line"));
}

// E3 F2 S2 — Edit Button

#[lz_ui::test]
async fn clicking_a_button_edits_it_in_its_cell(cx: &mut TestAppContext) {
    let mut intro = button("Intro", 2, 2);
    intro.group = "Stage".into();
    let (handle, view) = opened(cx, example(vec![intro, button("B", 1, 1)]), true).await;

    run(handle, cx, |window, cx| {
        window.click("command-button-2-2", cx)
    });
    assert!(editor_open(handle, cx));
    assert_eq!(value(handle, cx, "button-label"), "Intro");
    assert_eq!(lines(handle, cx), ["root", "film1"]);
    assert_eq!(group(handle, cx), "Stage");

    fill(handle, cx, "button-label", "Outro");
    click(handle, cx, "save");

    assert!(!editor_open(handle, cx));
    let show = show(&view, cx);
    let edited = show.button_at(2, 2).expect("kept in its cell");
    assert_eq!(edited.label, "Outro");
    assert_eq!(edited.commands, ["root", "film1"]);
    assert_eq!(edited.color, "#ff0000");
    assert_eq!(edited.group, "Stage");
    assert_eq!(show.buttons.len(), 2);
    assert_eq!(show.button_at(1, 1), Some(&button("B", 1, 1)));
}

#[lz_ui::test]
async fn cancel_and_escape_keep_the_button(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![button("A", 1, 1)]), true).await;

    run(handle, cx, |window, cx| {
        window.click("command-button-1-1", cx)
    });
    fill(handle, cx, "button-label", "Changed");
    press(handle, cx, "escape");
    assert!(!editor_open(handle, cx));

    run(handle, cx, |window, cx| {
        window.click("command-button-1-1", cx)
    });
    fill(handle, cx, "button-label", "Changed");
    run(handle, cx, |window, cx| {
        let cancel = window.find_all_by_label("Cancel");
        let id = cancel[0].path().last().cloned().unwrap();
        window.click(id, cx);
    });
    assert!(!editor_open(handle, cx));

    assert_eq!(show(&view, cx).buttons, [button("A", 1, 1)]);
}

// E3 F2 S3 — Delete Button

#[lz_ui::test]
async fn delete_is_shown_for_existing_buttons_only(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, example(vec![button("A", 1, 1)]), true).await;

    click_cell(handle, cx, 2, 2);
    assert!(act(handle, cx, |window, _| window
        .try_find("delete")
        .is_none()));
    press(handle, cx, "escape");

    run(handle, cx, |window, cx| {
        window.click("command-button-1-1", cx)
    });
    assert!(act(handle, cx, |window, _| window
        .try_find("delete")
        .is_some()));
}

#[lz_ui::test]
async fn delete_asks_and_empties_the_cell(cx: &mut TestAppContext) {
    let (handle, view) = opened(
        cx,
        example(vec![button("Intro", 1, 1), button("B", 2, 2)]),
        true,
    )
    .await;
    run(handle, cx, |window, cx| {
        window.click("command-button-1-1", cx)
    });

    click(handle, cx, "delete");
    assert!(has_text(handle, cx, "Delete button \u{201c}Intro\u{201d}?"));
    run(handle, cx, |window, cx| {
        window.within("dialog-1").click("cancel", cx)
    });
    assert!(editor_open(handle, cx), "declining keeps the editor open");
    assert_eq!(show(&view, cx).buttons.len(), 2);

    click(handle, cx, "delete");
    run(handle, cx, |window, cx| window.click("ok", cx));

    assert!(!editor_open(handle, cx));
    assert!(!any_dialog_open(handle, cx));
    let show = show(&view, cx);
    assert!(show.button_at(1, 1).is_none());
    assert_eq!(show.buttons, [button("B", 2, 2)]);
}

// E3 F1 S3 — Grid Context Menu: entries of E3 F2

#[lz_ui::test]
async fn edit_in_the_context_menu_opens_the_editor(cx: &mut TestAppContext) {
    let (handle, _) = opened(cx, example(vec![button("Intro", 1, 2)]), true).await;

    right_click(handle, cx, "command-button-1-2".into());
    menu_click(handle, cx, "Edit…");

    assert!(editor_open(handle, cx));
    assert_eq!(value(handle, cx, "button-label"), "Intro");
}

#[lz_ui::test]
async fn delete_in_the_context_menu_asks_to_delete(cx: &mut TestAppContext) {
    let (handle, view) = opened(cx, example(vec![button("Intro", 1, 2)]), true).await;

    right_click(handle, cx, "command-button-1-2".into());
    menu_click(handle, cx, "Delete…");
    assert!(has_text(handle, cx, "Delete button \u{201c}Intro\u{201d}?"));
    assert_eq!(show(&view, cx).buttons.len(), 1, "asks first");
    run(handle, cx, |window, cx| window.click("ok", cx));

    assert!(show(&view, cx).buttons.is_empty());
}

#[lz_ui::test]
async fn add_button_in_the_context_menu_uses_the_cell_or_the_first_empty_one(
    cx: &mut TestAppContext,
) {
    let (handle, view) = opened(cx, example(vec![button("A", 1, 1)]), true).await;

    right_click(handle, cx, "cell-3-2".into());
    menu_click(handle, cx, "Add Button…");
    fill(handle, cx, "button-label", "B");
    fill_line(handle, cx, 0, "x");
    click(handle, cx, "save");
    assert_eq!(show(&view, cx).button_at(3, 2).unwrap().label, "B");

    right_click(handle, cx, "command-button-1-1".into());
    menu_click(handle, cx, "Add Button…");
    fill(handle, cx, "button-label", "C");
    fill_line(handle, cx, 0, "x");
    click(handle, cx, "save");
    assert_eq!(show(&view, cx).button_at(1, 2).unwrap().label, "C");
}
