//! UI integration tests for new, open, save, and restoring the last show
//! (E4 F1 S1, S2, S3, S5), auto-save (S4), and unsaved changes (S6).

extern crate lz_ui as gpui;

mod common;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use lz_ui::component::WindowExt as _;
use lz_ui::test::TestWindowExt as _;
use lz_ui::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, VisualTestContext};

use lasergraph_show_control::model::{CommandButton, Dsp, DspStatus, Settings, Show};
use lasergraph_show_control::ui::{self, AUTO_SAVE_DELAY, MainWindow, MessageKind, ToggleEditMode};

use common::{SMALL, menu_action, menu_entry, open};

fn example() -> Show {
    let mut show = Show::default();
    show.name = "Summer Show".into();
    show.dsps = vec![Dsp::new("Stage", "10.0.0.1")];
    show.buttons = vec![CommandButton::new("Intro", vec!["root".into()], "#03a9f4")];
    show
}

fn errors(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> Vec<String> {
    view.read_with(cx, |view, cx| {
        view.messages()
            .read(cx)
            .messages()
            .iter()
            .filter(|message| *message.kind() == MessageKind::Error)
            .map(|message| message.text().to_string())
            .collect()
    })
}

fn menu(handle: AnyWindowHandle, entry: &str, cx: &mut TestAppContext) {
    let action = cx.update(|cx| menu_action(cx, "File", entry));
    cx.update_window(handle, |_, window, cx| window.dispatch_action(action, cx))
        .unwrap();
    cx.run_until_parked();
}

fn keys(handle: AnyWindowHandle, keystrokes: &str, cx: &mut TestAppContext) {
    VisualTestContext::from_window(handle, cx).simulate_keystrokes(keystrokes);
    cx.run_until_parked();
}

fn select_file(path: &Path, cx: &mut TestAppContext) {
    let path = path.to_path_buf();
    cx.simulate_path_prompt_response(|_| Some(vec![path]));
    cx.run_until_parked();
}

fn select_new_file(path: &Path, cx: &mut TestAppContext) {
    let path = path.to_path_buf();
    cx.simulate_new_path_selection(|_| Some(path));
    cx.run_until_parked();
}

fn change_show(handle: AnyWindowHandle, view: &Entity<MainWindow>, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| {
            let mut show = view.show().clone();
            show.name = "Changed".into();
            view.set_show(show, window, cx);
        })
    })
    .unwrap();
}

/// Opens the main window with `example()` loaded from a file.
async fn with_file(
    cx: &mut TestAppContext,
) -> (
    tempfile::TempDir,
    PathBuf,
    AnyWindowHandle,
    Entity<MainWindow>,
) {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("summer.lgshow");
    example().save(&path).unwrap();
    let (handle, view) = open(cx, SMALL).await;
    let opening = cx
        .update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.open_file(path.clone(), window, cx))
        })
        .unwrap();
    opening.await;
    cx.run_until_parked();
    (dir, path, handle, view)
}

// E4 F1 S1 — New Show

#[lz_ui::test]
async fn new_creates_an_empty_show_without_a_file_in_play_mode(cx: &mut TestAppContext) {
    for trigger in ["menu", "key"] {
        let (_dir, _, handle, view) = with_file(cx).await;
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_action(Box::new(ToggleEditMode), cx)
        })
        .unwrap();
        assert!(view.read_with(cx, |view, _| view.is_edit_mode()));
        match trigger {
            "menu" => menu(handle, "New", cx),
            _ => keys(handle, "secondary-n", cx),
        }
        view.read_with(cx, |view, _| {
            assert_eq!(view.show(), &Show::default(), "{trigger}");
            assert_eq!(view.show().name, "Untitled Show");
            assert!(view.show().dsps.is_empty());
            assert!(view.show().groups.is_empty());
            assert!(view.show().buttons.is_empty());
            assert_eq!((view.show().grid.columns, view.show().grid.rows), (4, 4));
            assert_eq!(view.show_path(), None);
            assert!(!view.is_edit_mode());
        });
    }
}

// E4 F1 S2 — Open Show

#[lz_ui::test]
async fn open_shows_the_selected_file_and_remembers_it(cx: &mut TestAppContext) {
    for trigger in ["menu", "key"] {
        cx.executor().allow_parking();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("summer.lgshow");
        example().save(&path).unwrap();
        let (handle, view) = open(cx, SMALL).await;
        match trigger {
            "menu" => menu(handle, "Open…", cx),
            _ => keys(handle, "secondary-o", cx),
        }
        assert!(cx.did_prompt_for_paths(), "{trigger}");
        select_file(&path, cx);
        view.read_with(cx, |view, _| {
            assert_eq!(view.show(), &example());
            assert_eq!(view.show_path(), Some(path.as_path()));
            assert_eq!(view.settings().last_show_path.as_ref(), Some(&path));
            assert!(!view.has_unsaved_changes());
            assert!(!view.is_edit_mode());
        });
    }
}

#[lz_ui::test]
async fn opening_checks_the_dsps_of_the_opened_show(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut dsp = Dsp::new("Stage", "127.0.0.1");
    dsp.port = listener.local_addr().unwrap().port();
    let mut show = Show::default();
    show.dsps = vec![dsp];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.lgshow");
    show.save(&path).unwrap();
    let (handle, view) = open(cx, SMALL).await;

    let opening = cx
        .update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.open_file(path, window, cx))
        })
        .unwrap();
    opening.await;
    cx.run_until_parked();

    let status = view.read_with(cx, |view, cx| view.dsp_statuses().read(cx).status("Stage"));
    assert_eq!(status, DspStatus::Ok);
}

#[lz_ui::test]
async fn cancelling_open_keeps_the_current_show(cx: &mut TestAppContext) {
    let (_dir, path, handle, view) = with_file(cx).await;
    menu(handle, "Open…", cx);
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.show(), &example());
        assert_eq!(view.show_path(), Some(path.as_path()));
    });
}

#[lz_ui::test]
async fn an_invalid_file_is_not_opened_and_names_the_file_and_cause(cx: &mut TestAppContext) {
    let (dir, path, handle, view) = with_file(cx).await;
    let cases = [
        ("broken.lgshow", "version = = 1\n", "invalid file"),
        (
            "newer.lgshow",
            "version = 99\nname = \"A\"\n[grid]\ncolumns = 4\nrows = 4\n",
            "newer",
        ),
        (
            "group.lgshow",
            "version = 1\nname = \"A\"\n[grid]\ncolumns = 4\nrows = 4\n\
             [[groups]]\nname = \"G\"\ndsps = [\"Missing\"]\n",
            "invalid file",
        ),
    ];
    for (name, text, cause) in cases {
        let bad = dir.path().join(name);
        fs::write(&bad, text).unwrap();
        menu(handle, "Open…", cx);
        select_file(&bad, cx);
        let errors = errors(&view, cx);
        let last = errors.last().unwrap();
        assert!(last.contains(&bad.display().to_string()), "{last}");
        assert!(last.contains(cause), "{last}");
        view.read_with(cx, |view, _| {
            assert_eq!(view.show(), &example());
            assert_eq!(view.show_path(), Some(path.as_path()));
        });
    }
}

// E4 F1 S3 — Save Show

#[lz_ui::test]
async fn save_without_a_file_asks_and_appends_the_extension(cx: &mut TestAppContext) {
    for trigger in ["save", "save as", "key"] {
        cx.executor().allow_parking();
        let dir = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, SMALL).await;
        change_show(handle, &view, cx);
        match trigger {
            "save" => menu(handle, "Save", cx),
            "save as" => menu(handle, "Save As…", cx),
            _ => keys(handle, "secondary-shift-s", cx),
        }
        assert!(cx.did_prompt_for_new_path(), "{trigger}");
        select_new_file(&dir.path().join("mine"), cx);
        let path = dir.path().join("mine.lgshow");
        let saved = Show::load(&path).unwrap();
        view.read_with(cx, |view, _| {
            assert_eq!(&saved, view.show());
            assert_eq!(view.show_path(), Some(path.as_path()));
            assert_eq!(view.settings().last_show_path.as_ref(), Some(&path));
            assert!(!view.has_unsaved_changes());
        });
    }
}

#[lz_ui::test]
async fn save_writes_the_show_to_its_file(cx: &mut TestAppContext) {
    for trigger in ["menu", "key"] {
        let (_dir, path, handle, view) = with_file(cx).await;
        change_show(handle, &view, cx);
        assert!(view.read_with(cx, |view, _| view.has_unsaved_changes()));
        match trigger {
            "menu" => menu(handle, "Save", cx),
            _ => keys(handle, "secondary-s", cx),
        }
        assert!(!cx.did_prompt_for_new_path());
        assert_eq!(Show::load(&path).unwrap().name, "Changed", "{trigger}");
        assert!(!view.read_with(cx, |view, _| view.has_unsaved_changes()));
    }
}

#[lz_ui::test]
async fn a_failed_save_names_the_file_and_keeps_the_changes(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let (handle, view) = open(cx, SMALL).await;
    change_show(handle, &view, cx);
    menu(handle, "Save As…", cx);
    let path = dir.path().join("missing").join("a.lgshow");
    select_new_file(&path, cx);

    let errors = errors(&view, cx);
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains(&path.display().to_string()),
        "{errors:?}"
    );
    view.read_with(cx, |view, _| {
        assert!(view.has_unsaved_changes());
        assert_eq!(view.show_path(), None);
    });
}

// E4 F1 S5 — Restore Last Show

async fn start(cx: &mut TestAppContext, settings_path: PathBuf) -> Entity<MainWindow> {
    cx.executor().allow_parking();
    cx.update(|cx| {
        lz_ui::init(cx);
        ui::init(cx);
    });
    let (_, view) = cx
        .update(|cx| {
            let options = ui::main_window_options(cx);
            lz_ui::open_window(options, cx, move |window, cx| {
                cx.new(|cx| MainWindow::start(Some(settings_path), window, cx))
            })
        })
        .await
        .unwrap();
    // Reading the show and checking its DSPs run in the background.
    for _ in 0..50 {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    cx.run_until_parked();
    view
}

fn settings_with(dir: &Path, last_show_path: Option<PathBuf>) -> PathBuf {
    let path = dir.join("settings.toml");
    let mut settings = Settings::default();
    settings.last_show_path = last_show_path;
    settings.save(&path).unwrap();
    path
}

#[lz_ui::test]
async fn start_opens_the_last_show_and_checks_its_dsps(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut show = example();
    show.dsps[0].ip_address = "127.0.0.1".into();
    show.dsps[0].port = listener.local_addr().unwrap().port();
    let show_path = dir.path().join("summer.lgshow");
    show.save(&show_path).unwrap();

    let view = start(cx, settings_with(dir.path(), Some(show_path.clone()))).await;

    view.read_with(cx, |view, cx| {
        assert_eq!(view.show(), &show);
        assert_eq!(view.show_path(), Some(show_path.as_path()));
        assert_eq!(view.dsp_statuses().read(cx).status("Stage"), DspStatus::Ok);
        assert!(!view.is_edit_mode());
    });
    assert!(errors(&view, cx).is_empty());
}

#[lz_ui::test]
async fn start_without_a_last_show_starts_with_a_new_show(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let view = start(cx, settings_with(dir.path(), None)).await;
    view.read_with(cx, |view, _| {
        assert_eq!(view.show(), &Show::default());
        assert_eq!(view.show_path(), None);
        assert!(!view.is_edit_mode());
    });
    assert!(errors(&view, cx).is_empty());
}

#[lz_ui::test]
async fn an_unreadable_last_show_starts_a_new_show_and_names_file_and_cause(
    cx: &mut TestAppContext,
) {
    let dir = tempfile::tempdir().unwrap();
    let show_path = dir.path().join("gone.lgshow");
    let view = start(cx, settings_with(dir.path(), Some(show_path.clone()))).await;

    view.read_with(cx, |view, _| {
        assert_eq!(view.show(), &Show::default());
        assert_eq!(view.show_path(), None);
    });
    let errors = errors(&view, cx);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains(&show_path.display().to_string()));
    assert!(errors[0].contains("No such file"), "{errors:?}");
}

#[lz_ui::test]
async fn unreadable_settings_use_the_defaults_and_name_the_cause(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    fs::write(&path, "auto_save = \"yes\"\n").unwrap();
    let view = start(cx, path).await;

    view.read_with(cx, |view, _| {
        assert_eq!(view.settings(), &Settings::default());
        assert_eq!(view.show(), &Show::default());
    });
    let errors = errors(&view, cx);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("Couldn’t read the settings: invalid file"));
}

// E4 F1 S4 — Auto-Save

fn successes(view: &Entity<MainWindow>, cx: &mut TestAppContext) -> usize {
    view.read_with(cx, |view, cx| {
        view.messages()
            .read(cx)
            .messages()
            .iter()
            .filter(|message| matches!(message.kind(), MessageKind::Success { .. }))
            .count()
    })
}

fn rename(handle: AnyWindowHandle, view: &Entity<MainWindow>, name: &str, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |view, cx| {
            let mut show = view.show().clone();
            show.name = name.into();
            view.set_show(show, window, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
}

fn wait(duration: std::time::Duration, cx: &mut TestAppContext) {
    cx.executor().advance_clock(duration);
    cx.run_until_parked();
}

#[lz_ui::test]
async fn auto_save_menu_toggles_and_is_restored_after_restart(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let settings_path = settings_with(dir.path(), None);
    let view = start(cx, settings_path.clone()).await;
    assert!(cx.update(|cx| menu_entry(cx, "File", "Auto-Save")).0);

    let handle = cx.windows()[0];
    menu(handle, "Auto-Save", cx);

    assert!(!view.read_with(cx, |view, _| view.auto_save()));
    assert!(!cx.update(|cx| menu_entry(cx, "File", "Auto-Save")).0);
    assert!(!Settings::load(&settings_path).unwrap().auto_save);
}

#[lz_ui::test]
async fn auto_save_writes_changes_within_1_second_together(cx: &mut TestAppContext) {
    let (_dir, path, handle, view) = with_file(cx).await;

    rename(handle, &view, "First", cx);
    wait(AUTO_SAVE_DELAY / 2, cx);
    rename(handle, &view, "Second", cx);
    assert_eq!(Show::load(&path).unwrap().name, "Summer Show");
    wait(AUTO_SAVE_DELAY / 2, cx);

    assert_eq!(Show::load(&path).unwrap().name, "Second");
    assert!(!view.read_with(cx, |view, _| view.has_unsaved_changes()));
    assert_eq!(successes(&view, cx), 1);
}

#[lz_ui::test]
async fn several_auto_saves_within_2_seconds_show_a_single_message(cx: &mut TestAppContext) {
    let (_dir, path, handle, view) = with_file(cx).await;

    rename(handle, &view, "First", cx);
    wait(AUTO_SAVE_DELAY, cx);
    rename(handle, &view, "Second", cx);
    wait(AUTO_SAVE_DELAY, cx);

    assert_eq!(Show::load(&path).unwrap().name, "Second");
    assert_eq!(successes(&view, cx), 1);
}

#[lz_ui::test]
async fn auto_save_does_not_write_a_show_without_a_file(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, SMALL).await;
    rename(handle, &view, "Changed", cx);
    wait(AUTO_SAVE_DELAY * 2, cx);

    assert!(!cx.did_prompt_for_new_path());
    assert!(view.read_with(cx, |view, _| view.has_unsaved_changes()));
    assert_eq!(successes(&view, cx), 0);
}

#[lz_ui::test]
async fn with_auto_save_off_changes_wait_for_a_manual_save(cx: &mut TestAppContext) {
    let (_dir, path, handle, view) = with_file(cx).await;
    menu(handle, "Auto-Save", cx);

    rename(handle, &view, "Changed", cx);
    wait(AUTO_SAVE_DELAY * 2, cx);
    assert_eq!(Show::load(&path).unwrap().name, "Summer Show");

    menu(handle, "Save", cx);
    assert_eq!(Show::load(&path).unwrap().name, "Changed");
}

#[lz_ui::test]
async fn a_failed_auto_save_names_the_file_and_keeps_the_changes(cx: &mut TestAppContext) {
    let (dir, path, handle, view) = with_file(cx).await;
    fs::remove_dir_all(dir.path()).unwrap();

    rename(handle, &view, "Changed", cx);
    wait(AUTO_SAVE_DELAY, cx);

    // The example DSP is not reachable; only the save error matters here.
    let errors: Vec<_> = errors(&view, cx)
        .into_iter()
        .filter(|error| error.starts_with("Couldn’t save"))
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains(&path.display().to_string()),
        "{errors:?}"
    );
    assert!(view.read_with(cx, |view, _| view.has_unsaved_changes()));
}

// E4 F1 S6 — Unsaved Changes

fn dialog_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(handle, |_, window, cx| window.has_active_dialog(cx))
        .unwrap()
}

fn click(handle: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn window_open(handle: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update(|cx| cx.windows().contains(&handle))
}

/// A main window with an unsaved show without a file and auto-save off.
async fn unsaved(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<MainWindow>) {
    let (handle, view) = open(cx, SMALL).await;
    rename(handle, &view, "Mine", cx);
    (handle, view)
}

#[lz_ui::test]
async fn title_and_header_show_a_dot_while_there_are_unsaved_changes(cx: &mut TestAppContext) {
    let (_dir, _, handle, view) = with_file(cx).await;
    menu(handle, "Auto-Save", cx);
    let header = |cx: &mut TestAppContext| {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.find("show-name").label().unwrap().to_string()
        })
        .unwrap()
    };
    let title = |cx: &mut TestAppContext| {
        VisualTestContext::from_window(handle, cx)
            .window_title()
            .unwrap()
    };
    assert_eq!(header(cx), "Summer Show");
    assert!(title(cx).starts_with("Summer Show –"));

    rename(handle, &view, "Changed", cx);
    assert_eq!(header(cx), "Changed •");
    assert!(title(cx).starts_with("Changed • –"), "{}", title(cx));

    menu(handle, "Save", cx);
    assert_eq!(header(cx), "Changed");
    assert!(title(cx).starts_with("Changed –"));
}

#[lz_ui::test]
async fn quit_without_unsaved_changes_quits_without_asking(cx: &mut TestAppContext) {
    for trigger in ["menu", "key"] {
        let (handle, _) = open(cx, SMALL).await;
        match trigger {
            "menu" => menu(handle, "Quit", cx),
            _ => keys(handle, "secondary-q", cx),
        }
        assert!(!window_open(handle, cx), "{trigger}");
    }
}

#[lz_ui::test]
async fn new_open_and_save_do_not_ask_without_unsaved_changes(cx: &mut TestAppContext) {
    let (_dir, _, handle, view) = with_file(cx).await;
    menu(handle, "Open…", cx);
    assert!(!dialog_open(handle, cx));
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    menu(handle, "New", cx);
    assert!(!dialog_open(handle, cx));
    assert!(view.read_with(cx, |view, _| view.show_path().is_none()));
}

#[lz_ui::test]
async fn unsaved_changes_ask_before_new_open_quit_and_closing(cx: &mut TestAppContext) {
    for trigger in ["new", "open", "quit", "close"] {
        let (handle, _) = unsaved(cx).await;
        match trigger {
            "new" => menu(handle, "New", cx),
            "open" => menu(handle, "Open…", cx),
            "quit" => menu(handle, "Quit", cx),
            _ => {
                let closed = VisualTestContext::from_window(handle, cx).simulate_close();
                assert!(!closed);
                cx.run_until_parked();
            }
        }
        assert!(dialog_open(handle, cx), "{trigger}");
        assert!(!cx.did_prompt_for_paths(), "{trigger}");
        let title = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.find("unsaved-title").label().unwrap().to_string()
            })
            .unwrap();
        assert!(title.contains("Mine"), "{title}");
        assert!(window_open(handle, cx));
    }
}

#[lz_ui::test]
async fn cancel_does_not_continue(cx: &mut TestAppContext) {
    let (handle, view) = unsaved(cx).await;
    menu(handle, "New", cx);
    click(handle, "unsaved-cancel", cx);

    assert!(!dialog_open(handle, cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.show().name.clone()),
        "Mine"
    );
}

#[lz_ui::test]
async fn dont_save_continues_without_saving(cx: &mut TestAppContext) {
    let (handle, view) = unsaved(cx).await;
    menu(handle, "New", cx);
    click(handle, "unsaved-dont-save", cx);

    assert!(!cx.did_prompt_for_new_path());
    assert_eq!(
        view.read_with(cx, |view, _| view.show().clone()),
        Show::default()
    );

    rename(handle, &view, "Mine", cx);
    menu(handle, "Quit", cx);
    click(handle, "unsaved-dont-save", cx);
    assert!(!window_open(handle, cx));
}

#[lz_ui::test]
async fn save_saves_and_then_continues(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    let (handle, view) = unsaved(cx).await;
    menu(handle, "New", cx);
    click(handle, "unsaved-save", cx);
    select_new_file(&dir.path().join("mine"), cx);

    assert_eq!(
        Show::load(&dir.path().join("mine.lgshow")).unwrap().name,
        "Mine"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.show().clone()),
        Show::default()
    );
}

#[lz_ui::test]
async fn a_cancelled_or_failed_save_does_not_continue(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().unwrap();
    for target in [None, Some(dir.path().join("missing").join("a.lgshow"))] {
        let (handle, view) = unsaved(cx).await;
        menu(handle, "Quit", cx);
        click(handle, "unsaved-save", cx);
        cx.simulate_new_path_selection(|_| target.clone());
        cx.run_until_parked();

        assert!(window_open(handle, cx), "{target:?}");
        assert_eq!(
            view.read_with(cx, |view, _| view.show().name.clone()),
            "Mine"
        );
    }
}
