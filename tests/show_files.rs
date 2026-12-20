//! UI integration tests for new, open, save, and restoring the last show
//! (E4 F1 S1, S2, S3, S5).

extern crate lz_ui as gpui;

mod common;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use lz_ui::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, VisualTestContext};

use lasergraph_show_control::model::{CommandButton, Dsp, DspStatus, Settings, Show};
use lasergraph_show_control::ui::{self, MainWindow, MessageKind, ToggleEditMode};

use common::{SMALL, menu_action, open};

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
