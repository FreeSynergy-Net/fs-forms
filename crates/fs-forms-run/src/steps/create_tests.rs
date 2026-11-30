//! The empty state with its action, in a real window: records without a row and a `may` of the page that names the command give the
//! button "New" (label from the message of the description), a click opens the question for the line (the picture differs from the one
//! before the click); without the `may` of the page the button is not there. Where the machine has no graphics adapter the test says so
//! and ends green. `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: none (tests).

use std::path::Path;
use std::sync::Arc;

use fs_components_app::replay::parse;

use super::play;
use crate::file::FileLink;
use crate::link::LayoutLink;
use crate::write::fixture::{FakeWriter, data, records};

const MAKE: &str = "x.make";
const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";

/// The number of the next description file.
static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn description(dir: &Path) -> std::path::PathBuf {
    let message = |lang: &str, word: &str| {
        format!(
            "[[message]]\nelem = \"message:x-make/{lang}\"\nkey = \"x-make\"\nlang = \"{lang}\"\ntext = \"{word}\"\n\n"
        )
    };
    let text = format!(
        "{}\n[[action]]\nelem = \"action:make\"\nat = \"block:board/empty\"\ntrigger = \"activate\"\nsource = 1\ncommand = \"{MAKE}\"\n\n{}{}",
        include_str!("../../tests/fixtures/board.toml"),
        message("de", "Neu anlegen"),
        message("en", "New"),
    );
    // one file per call: the tests run side by side and may share the picture folder
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = dir.join(format!("board-{n}.toml"));
    std::fs::write(&file, text).unwrap();
    file
}

/// The window on records without a row; `page_may` = the page offers the command.
fn widget(writer: &Arc<FakeWriter>, dir: &Path, page_may: bool) -> fs_components_app::AppWidget {
    widget_with(writer, dir, page_may, true)
}

/// `named` = the module maps the channel that names a record (`title`).
fn widget_with(
    writer: &Arc<FakeWriter>,
    dir: &Path,
    page_may: bool,
    named: bool,
) -> fs_components_app::AppWidget {
    let mut d = data();
    if !named {
        d.declared.map.retain(|(c, _)| c != "title");
    }
    d.rows.clear();
    d.commands.push(MAKE.to_owned());
    if page_may {
        d.may.push(MAKE.to_owned());
    }
    let locale = crate::words::session_locale();
    let texts = crate::words::words(&locale);
    let view = FileLink::new(description(dir), "en")
        .resolve("", "")
        .unwrap();
    let comp = crate::compose::compose(&view, &crate::blocks::Blocks);
    crate::window::app_styled(
        &texts,
        &locale,
        &view,
        &comp,
        Arc::new(records(writer, d)),
        Arc::new(crate::style::StyleCell::default()),
    )
    .unwrap()
}

fn plan(actions: &str) -> fs_components_app::replay::Plan {
    parse(&format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{actions}]}}]}}"#
    ))
    .unwrap()
}

fn out_dir() -> (Option<tempfile::TempDir>, std::path::PathBuf) {
    if let Ok(dir) = std::env::var("FS_PICTURE_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        return (None, dir.into());
    }
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    std::fs::create_dir_all(&target).unwrap();
    let keep = tempfile::tempdir_in(target).unwrap();
    let path = keep.path().to_path_buf();
    (Some(keep), path)
}

/// A picture of the window after `actions`; `None` = no graphics adapter here.
fn draw(w: &fs_components_app::AppWidget, actions: &str, out: &Path) -> Option<Vec<u8>> {
    match play(w, &plan(actions), (1000, 600), out, 2, 1) {
        Ok(()) => Some(std::fs::read(out).unwrap()),
        Err((message, _)) if message.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({message})");
            None
        }
        Err((message, code)) => panic!("{message} ({code})"),
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_empty_state_offers_new_only_when_the_page_may_and_a_click_asks_for_the_line() {
    let (_keep, dir) = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let click = format!(
        r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"empty-state-action"}},"x":0,"y":0}},{{"type":"pointerDown","button":0}},{{"type":"pointerUp","button":0}},{{"type":"pause","duration":800}}"#
    );
    let w = widget(&writer, &dir, true);
    let Some(before) = draw(
        &w,
        r#"{"type":"pause","duration":50}"#,
        &dir.join("empty-new.png"),
    ) else {
        return;
    };
    let after = draw(
        &widget(&writer, &dir, true),
        &click,
        &dir.join("empty-new-asking.png"),
    )
    .unwrap();
    assert_ne!(before, after, "the question is drawn after the click");
    assert!(
        writer.calls.lock().unwrap().is_empty(),
        "nothing is written before the line is typed"
    );
    // without the may of the page there is no button to click: the element is not there (exit code 2 of the plan)
    let locked = widget(&writer, &dir, false);
    let refused = play(
        &locked,
        &plan(&click),
        (1000, 600),
        &dir.join("empty-locked.png"),
        2,
        1,
    );
    assert_eq!(refused.unwrap_err().1, 2);
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn without_a_field_that_names_a_record_there_is_no_button_but_the_page_says_so() {
    let (_keep, dir) = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let click = format!(
        r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"empty-state-action"}},"x":0,"y":0}},{{"type":"pointerDown","button":0}},{{"type":"pointerUp","button":0}}"#
    );
    let w = widget_with(&writer, &dir, true, false);
    // the picture shows the code the page says instead of the button (looked at by hand: `empty-no-field.png`)
    if draw(
        &w,
        r#"{"type":"pause","duration":50}"#,
        &dir.join("empty-no-field.png"),
    )
    .is_none()
    {
        return;
    }
    let refused = play(
        &w,
        &plan(&click),
        (1000, 600),
        &dir.join("empty-no-field.png"),
        2,
        1,
    );
    match refused {
        Err((message, _)) if message.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({message})");
        }
        other => assert_eq!(other.unwrap_err().1, 2, "no button to click"),
    }
}
