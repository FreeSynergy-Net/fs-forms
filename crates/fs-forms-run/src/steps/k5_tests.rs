//! K-5 (acceptance round 4, C1): the select of boards of the REAL description of fs-tasks (`forms/tasks/board.toml` of this repo), the REAL
//! commands of planning (fixture b8), a real window on the graphics adapter of the machine, a writer that is a spy. What is measured:
//! with ONE board the choice reaches the page scope (the `board` of `task.create` is hidden and the call carries the IRI of the board),
//! also when the board is made by the select itself (`board.create`, the module then answers one board), and what the select DRAWS.
//!
//! Finding (a): the options are not lost on the way to the select (the choice is made: the scope holds it, see the call). The
//! description set `suggest` (the copy of fs-tasks 0.0.15 r4 does not any more), and `Plain` of `fs-components-widgets` draws `Mode::Suggest` as ONE text field (select/inner.rs, `draw`),
//! never a list, and a choice made by `settle` leaves the field empty ("Type a name"). That is the toolkit, not this host.
//!
//! Pattern: none (tests). Where the machine has no graphics adapter the test says so and ends green.

use std::path::Path;
use std::sync::Arc;

use fs_components_app::replay::parse;
use fs_module::CommandKind;

use super::play;
use crate::file::FileLink;
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::link::LayoutLink;
use crate::write::fixture::{FakeWriter, data};

const TEXT: &str = include_str!("../../../../forms/tasks/board.toml");
const COMMANDS: &str = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");
const BOARD: &str = "board-1";

fn boards(rows: bool) -> FormData {
    boards_of(if rows { &[(BOARD, "Work")] } else { &[] })
}

fn boards_of(list: &[(&str, &str)]) -> FormData {
    let mut d = data();
    "rows".clone_into(&mut d.declared.form.name);
    d.source = 2;
    d.data_type = "Board".to_owned();
    d.rows = list
        .iter()
        .map(|(k, l)| FormRow::of(k, &[("label", l)]))
        .collect();
    d.may = vec!["board.create".to_owned()];
    d.commands = vec!["board.create".to_owned()];
    d
}

fn tasks() -> FormData {
    let mut d = data();
    d.rows.clear();
    d.may.push("task.create".to_owned());
    d
}

/// `after`: what the module answers when it is asked for the forms again (after the `board.create`: one board).
fn window(writer: &Arc<FakeWriter>, dir: &Path, start_rows: bool) -> fs_components_app::AppWidget {
    window_of(writer, dir, TEXT, boards(start_rows))
}

fn window_of(
    writer: &Arc<FakeWriter>,
    dir: &Path,
    text: &str,
    start: FormData,
) -> fs_components_app::AppWidget {
    // one file per window: the tests run in parallel and share the folder of the pictures
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let file = dir.join(format!("board-{n}-{}.toml", std::process::id()));
    std::fs::write(&file, text).unwrap();
    let declared = fs_module::read_commands(COMMANDS, |_| CommandKind::Set).unwrap();
    *writer.after.lock().unwrap() = vec![tasks(), boards(true)];
    let records = FormRecords {
        provider: "planning".into(),
        forms: vec![tasks(), start],
        writer: Some(writer.clone()),
        declared,
        ..FormRecords::default()
    };
    let locale = crate::words::session_locale();
    let texts = crate::words::words(&locale);
    let view = FileLink::new(file, "en").resolve("", "").unwrap();
    let comp = crate::compose::compose(&view, &crate::blocks::Blocks);
    crate::window::app_styled(
        &texts,
        &locale,
        &view,
        &comp,
        Arc::new(records),
        Arc::new(crate::style::StyleCell::default()),
    )
    .unwrap()
}

/// One pointer source and one key source, tick by tick (index = tick): `(pointer step or None, key or None, pause)`.
type Row<'a> = (Option<&'a str>, Option<char>, u32);

fn aligned(rows: &[Row]) -> String {
    let (mut ptr, mut key) = (Vec::new(), Vec::new());
    for (p, k, pause) in rows {
        let wait = format!(r#"{{"type":"pause","duration":{pause}}}"#);
        ptr.push(p.map_or_else(|| wait.clone(), str::to_owned));
        key.push(k.map_or_else(
            || wait.clone(),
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

/// A click at `(x, y)` as three ticks, then a wait of one tick.
fn click(rows: &mut Vec<Row<'static>>, at: (i32, i32)) {
    rows.push((Some(Box::leak(mv(at.0, at.1).into_boxed_str())), None, 0));
    rows.push((Some(DOWN), None, 0));
    rows.push((Some(UP), None, 0));
    rows.push((None, None, 800));
}

fn typed(rows: &mut Vec<Row<'static>>, text: &str) {
    for ch in text.chars() {
        rows.push((None, Some(ch), 250));
    }
    rows.push((None, None, 400));
}

/// Menu `Task`, line `New task`, the title and the column typed, Save (coordinates of the pictures of the acceptance, 1300x760).
fn new_task(rows: &mut Vec<Row<'static>>) {
    click(rows, (207, 22)); // the standard menu "Program" stands before it
    click(rows, (222, 59));
    click(rows, (650, 193));
    typed(rows, "Card1");
    click(rows, (650, 288));
    typed(rows, "todo");
    click(rows, (953, 693));
}

fn run(w: &fs_components_app::AppWidget, rows: &[Row], out: &Path) -> Option<()> {
    let plan = parse(&aligned(rows)).unwrap();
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
        |_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/k5"),
        Into::into,
    );
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn arg<'a>(args: &'a [(String, String)], name: &str) -> Option<&'a str> {
    args.iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// ONE board from the start: the select takes it as the choice (the only option), the page scope holds it, so `task.create` carries it.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn one_board_is_chosen_for_the_page_and_task_create_carries_its_iri() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let w = window(&writer, &dir, true);
    let mut rows = Vec::new();
    new_task(&mut rows);
    if run(&w, &rows, &dir.join("one-board-task.png")).is_none() {
        return;
    }
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].command, "task.create");
    assert_eq!(arg(&calls[0].args, "board"), Some(BOARD), "{calls:?}");
}

/// NO board: the select makes one (`board.create`, the module then answers one board); the same window then creates a task: the choice
/// made by the new options reaches the scope too.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_board_the_select_made_is_the_choice_of_the_page() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    let w = window(&writer, &dir, false);
    let mut rows = Vec::new();
    click(&mut rows, (120, 82)); // the select: "New board"
    click(&mut rows, (650, 360)); // the name field of the dialog
    typed(&mut rows, "Work");
    click(&mut rows, (953, 525)); // Save
    rows.push((None, None, 1500));
    new_task(&mut rows);
    if run(&w, &rows, &dir.join("made-board-task.png")).is_none() {
        return;
    }
    let calls = writer.calls.lock().unwrap();
    let names: Vec<_> = calls.iter().map(|c| c.command.as_str()).collect();
    assert_eq!(names, ["board.create", "task.create"], "{calls:?}");
    assert_eq!(arg(&calls[1].args, "board"), Some(BOARD), "{calls:?}");
}

/// TWO boards, the description WITHOUT `suggest` (a dropdown; the copy of fs-tasks has none): the options are the boards of the source (picture `two-open.png`), a pick of
/// the second is the choice of the page: `task.create` carries ITS iri. (With `suggest` the toolkit draws a text field, see the head.)
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_options_of_the_select_are_the_boards_and_a_pick_is_the_choice_of_the_page() {
    let dir = out_dir();
    let writer = Arc::new(FakeWriter::default());
    // since fs-tasks 0.0.15 r4 the description itself sets no `suggest`: the select is a dropdown as it stands
    let text = TEXT.to_owned();
    assert!(!text.contains("suggest = "), "the description sets suggest");
    let two = boards_of(&[(BOARD, "Work"), ("board-2", "Home")]);
    let w = window_of(&writer, &dir, &text, two);
    let mut rows = Vec::new();
    click(&mut rows, (120, 82)); // open the select
    click(&mut rows, (60, 148)); // the option "Home"
    new_task(&mut rows);
    if run(&w, &rows, &dir.join("two-pick-task.png")).is_none() {
        return;
    }
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(arg(&calls[0].args, "board"), Some("board-2"), "{calls:?}");
}
