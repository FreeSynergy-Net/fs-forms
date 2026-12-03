//! K-1 / K-4 of the acceptance (C1, round 3): the select of boards of the REAL description of fs-tasks (`tests/fixtures/b7`), the REAL
//! commands of planning 0.1.2, a click on the select opens "New board", a name is typed, Save. The writer is a spy.
//!
//! Finding: the recorded plans (`r-create.json`, `r-typed.json`) are NOT the input they look like. The sources of a `WebDriver` body are
//! played tick by tick (index k of every source is ONE tick), and all pointer sources share ONE pointer. `r-typed`: the first key
//! (`W`) stands in tick 1 beside the `pointerDown` that opens the dialog: it is typed before the dialog exists. `r-create`: the second
//! pointer source moves the shared pointer to Save in tick 0, so the `pointerDown` of the first source lands there and the dialog is
//! never opened. The test plays the same input the way the harness meant it (one source per kind, ticks padded) and the writer gets
//! exactly one `board.create`.
//!
//! Pattern: none (tests). Where the machine has no graphics adapter the test says so and ends green.

use std::path::Path;
use std::sync::Arc;

use fs_components_app::replay::parse;
use fs_module::CommandKind;

use super::play;
use crate::file::FileLink;
use crate::form_data::{FormData, FormRecords};
use crate::link::LayoutLink;
use crate::write::fixture::{FakeWriter, data};

const TEXT: &str = include_str!("../../tests/fixtures/b7/tasks-board-4ad14bd.toml");
const COMMANDS: &str = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");

fn boards() -> FormData {
    let mut d = data();
    "rows".clone_into(&mut d.declared.form.name);
    d.source = 2;
    d.data_type = "Board".to_owned();
    d.rows.clear();
    d.may = vec!["board.create".to_owned()];
    d.commands = vec!["board.create".to_owned()];
    d
}

/// The window and the private directory that holds its `board.toml` (one per test: the tests run in parallel; the directory goes away when the guard drops).
fn window(
    writer: &Arc<FakeWriter>,
    dir: &Path,
) -> (fs_components_app::AppWidget, tempfile::TempDir) {
    let own = tempfile::Builder::new()
        .prefix("k1-")
        .tempdir_in(dir)
        .unwrap();
    let file = own.path().join("board.toml");
    std::fs::write(&file, TEXT).unwrap();
    let declared = fs_module::read_commands(COMMANDS, |_| CommandKind::Set).unwrap();
    let mut tasks = data();
    tasks.rows.clear();
    let records = FormRecords {
        provider: "planning".into(),
        forms: vec![tasks, boards()],
        writer: Some(writer.clone()),
        declared,
        ..FormRecords::default()
    };
    let locale = crate::words::session_locale();
    let texts = crate::words::words(&locale);
    let view = FileLink::new(file, "en").resolve("", "").unwrap();
    let comp = crate::compose::compose(&view, &crate::blocks::Blocks);
    let widget = crate::window::app_styled(
        &texts,
        &locale,
        &view,
        &comp,
        Arc::new(records),
        Arc::new(crate::style::StyleCell::default()),
    )
    .unwrap();
    (widget, own)
}

/// One pointer source and one key source, tick by tick: `(pointer step or None, key or None, pause)`.
fn aligned(rows: &[(Option<&str>, Option<char>, u32)]) -> String {
    let (mut ptr, mut key) = (Vec::new(), Vec::new());
    for (p, k, pause) in rows {
        ptr.push(p.map_or_else(
            || format!(r#"{{"type":"pause","duration":{pause}}}"#),
            str::to_owned,
        ));
        key.push(k.map_or_else(
            || format!(r#"{{"type":"pause","duration":{pause}}}"#),
            |c| format!(r#"{{"type":"keyDown","value":"{c}"}}"#),
        ));
    }
    format!(
        r#"{{"actions":[{{"type":"pointer","id":"m","parameters":{{"pointerType":"mouse"}},"actions":[{}]}},{{"type":"key","id":"k","actions":[{}]}}]}}"#,
        ptr.join(","),
        key.join(",")
    )
}

fn mv(x: i32, y: i32) -> String {
    format!(r#"{{"type":"pointerMove","x":{x},"y":{y}}}"#)
}
const DOWN: &str = r#"{"type":"pointerDown","button":0}"#;
const UP: &str = r#"{"type":"pointerUp","button":0}"#;

fn run(w: &fs_components_app::AppWidget, body: &str, out: &Path) -> Option<()> {
    let plan = parse(body).unwrap();
    match play(w, &plan, (1300, 760), out, 2, 1) {
        Ok(()) => Some(()),
        Err((m, _)) if m.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({m})");
            None
        }
        Err((m, c)) => panic!("{m} ({c})"),
    }
}

fn out_dir() -> std::path::PathBuf {
    let dir = std::env::var("FS_PICTURE_OUT").map_or_else(
        |_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/k1"),
        Into::into,
    );
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Ticks: open the select, wait, click the name field, type, wait, [Save].
fn plan(text: &str, save: bool) -> String {
    let (a, b, c) = (mv(120, 82), mv(650, 360), mv(953, 525));
    let mut rows: Vec<(Option<&str>, Option<char>, u32)> = vec![
        (Some(a.as_str()), None, 0),
        (Some(DOWN), None, 0),
        (Some(UP), None, 0),
        (None, None, 800),
        (Some(b.as_str()), None, 0),
        (Some(DOWN), None, 0),
        (Some(UP), None, 0),
    ];
    for ch in text.chars() {
        rows.push((None, Some(ch), 250));
    }
    rows.push((None, None, 400));
    if save {
        rows.push((Some(c.as_str()), None, 0));
        rows.push((Some(DOWN), None, 0));
        rows.push((Some(UP), None, 600));
    }
    aligned(&rows)
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_aligned_input_types_every_letter_and_save_sends_one_board_create() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let (w, _own) = window(&writer, &dir);
    if run(&w, &plan("Work", true), &dir.join("aligned.png")).is_none() {
        return;
    }
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].command, "board.create");
    assert_eq!(calls[0].args, [("name".to_owned(), "Work".to_owned())]);
}

/// The recorded plan of the acceptance, byte for byte (`r-create.json`: three sources): the dialog is never opened, nothing is sent.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_recorded_plan_with_two_pointer_sources_never_opens_the_dialog_so_nothing_is_sent() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let (w, _own) = window(&writer, &dir);
    let body = include_str!("../../tests/fixtures/k1/r-create.json");
    if run(&w, body, &dir.join("recorded-create.png")).is_none() {
        return;
    }
    assert!(writer.calls.lock().unwrap().is_empty());
}

/// The recorded `r-typed.json`: the first key stands beside the `pointerDown` that opens the dialog, so it is typed into nothing; the
/// later letters arrive. The test reads the field back through a Save: the call carries `ork`, not `Work`.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_recorded_typing_loses_the_first_letter_because_it_is_typed_before_the_dialog_exists() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let (w, _own) = window(&writer, &dir);
    // r-typed.json + a Save at the end in the same pointer source (the field click is tick 5-6, the last key tick 7)
    let body = include_str!("../../tests/fixtures/k1/r-typed.json")
        .replace(
            r#"{"type": "pause", "duration": 800}]}"#,
            r#"{"type": "pause", "duration": 800},{"type":"pointerMove","x":953,"y":525},{"type":"pointerDown","button":0},{"type":"pointerUp","button":0},{"type":"pause","duration":600}]}"#,
        );
    if run(&w, &body, &dir.join("recorded-typed.png")).is_none() {
        return;
    }
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, [("name".to_owned(), "ork".to_owned())]);
}
