//! Tests: the answered `create` of the select of boards goes through the REAL records of a module (`FormRecords` with a writer, the
//! commands of planning 0.1.1 from `tests/fixtures/b8`), not a fake `Records` that allows everything: the gate asks `can_command` of the
//! form the select draws, the answer of the dialog is ONE call `board.create` with the declared names, a module that refuses is
//! given back as a code (the dialog stays open and says it, never closes silently), and a page that may not create is locked.
//!
//! Pattern: none (tests). Mutants (by hand, red): the answered gesture not carried to the writer; the refusal of the writer swallowed.

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_module::CommandKind;

use super::WriteGate;
use super::fire_tests::text;
use crate::form_data::{FormData, FormRecords};
use crate::view::ActionView;
use crate::write::fixture::{FakeWriter, data};

const PLACE: &str = "block:board/boards";
const BOARD_CREATE: &str = "board.create";

/// The page of the module: the select draws the form `rows` of the type Board; the page may create a board.
fn boards(may: &[&str]) -> FormData {
    let mut d = data();
    "rows".clone_into(&mut d.declared.form.name);
    d.source = 2;
    d.data_type = "Board".to_owned();
    d.rows.clear();
    d.may = may.iter().map(|k| (*k).to_owned()).collect();
    d.commands = vec![BOARD_CREATE.to_owned()];
    d
}

fn gate(may: &[&str], writer: &Arc<FakeWriter>) -> WriteGate {
    let text = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");
    let declared = fs_module::read_commands(text, |_| CommandKind::Set).expect("planning commands");
    let records = FormRecords {
        provider: "planning".into(),
        forms: vec![boards(may)],
        writer: Some(writer.clone()),
        declared,
        ..FormRecords::default()
    };
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(records),
        actions: Arc::new(vec![ActionView {
            source: crate::SourceId::UNSAID,
            trigger: "create".into(),
            at: Some(PLACE.into()),
            command: BOARD_CREATE.into(),
            open: None,
            confirm: false,
            label: "New board".into(),
            hint: String::new(),
        }]),
        form: "rows".into(),
        block: "select".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

#[test]
fn the_dialog_of_new_board_asks_and_its_answer_is_one_call_board_create() {
    let writer = Arc::new(FakeWriter::default());
    let g = gate(&[BOARD_CREATE], &writer);
    assert!(g.may_fire(Gesture::new("create"), None).is_ok());
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    assert!(!ask.items.is_empty(), "the dialog has its fields");
    g.fire(
        Gesture::new("create").answered(),
        None,
        &[text("name", "Work")],
    )
    .expect("accepted");
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].command, BOARD_CREATE);
    assert_eq!(calls[0].record, None);
    assert_eq!(calls[0].args, [("name".to_owned(), "Work".to_owned())]);
}

#[test]
fn a_refusal_of_the_module_comes_back_as_its_code_for_the_dialog() {
    let writer = Arc::new(FakeWriter::default());
    *writer.refuse.lock().unwrap() = Some("form-source-conflict".to_owned());
    let g = gate(&[BOARD_CREATE], &writer);
    let why = g
        .fire(
            Gesture::new("create").answered(),
            None,
            &[text("name", "Work")],
        )
        .expect_err("refused, never a silent close");
    assert_eq!(why.code, "form-source-conflict");
}

/// K-1 (r2): a refusal AFTER the call reached the module leaves exactly ONE line (the module's) and never a false `not sent` line.
/// Mutant (by hand, red): `gesture` logs every refusal.
#[test]
fn a_refusal_of_the_module_leaves_one_line_and_no_not_sent_line() {
    let writer = Arc::new(FakeWriter::default());
    *writer.refuse.lock().unwrap() = Some("form-source-conflict".to_owned());
    let g = gate(&[BOARD_CREATE], &writer);
    crate::write::log::SAID.with(|s| s.borrow_mut().clear());
    let _ = g.fire(
        Gesture::new("create").answered(),
        None,
        &[text("name", "Work")],
    );
    let said = crate::write::log::SAID.with(|s| s.borrow().clone());
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("refused form-source-conflict"), "{said:?}");
    assert!(!said.iter().any(|l| l.contains("not sent")), "{said:?}");
}

#[test]
fn a_page_that_may_not_create_a_board_is_locked_and_the_module_is_not_asked() {
    let writer = Arc::new(FakeWriter::default());
    let g = gate(&[], &writer);
    assert!(g.may_fire(Gesture::new("create"), None).is_err());
    assert!(
        g.fire(
            Gesture::new("create").answered(),
            None,
            &[text("name", "x")]
        )
        .is_err()
    );
    assert!(writer.calls.lock().unwrap().is_empty());
}

/// K-1: a save that stops before the module (here: the required `name` is empty) is refused with the field AND leaves a log line that
/// names the command; the module is not asked. Mutant (by hand, red): `gesture` without the line.
#[test]
fn a_save_that_never_reaches_the_module_is_logged_as_refused_and_names_board_create() {
    let writer = Arc::new(FakeWriter::default());
    let g = gate(&[BOARD_CREATE], &writer);
    crate::write::log::SAID.with(|s| s.borrow_mut().clear());
    let why = g
        .fire(Gesture::new("create").answered(), None, &[text("name", "")])
        .expect_err("a required name without a value");
    assert_eq!(why.code, "form-write-missing");
    assert!(writer.calls.lock().unwrap().is_empty());
    let said = crate::write::log::SAID.with(|s| s.borrow().clone());
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("command board.create place=block:board/boards trigger=create")
            && said[0].contains("refused form-write-missing [field=name]"),
        "{said:?}"
    );
}

/// The gate that may not create: the log line says `locked` (the older silence of a missing button).
#[test]
fn a_locked_create_is_logged_too() {
    let writer = Arc::new(FakeWriter::default());
    let g = gate(&[], &writer);
    crate::write::log::SAID.with(|s| s.borrow_mut().clear());
    let _ = g.fire(
        Gesture::new("create").answered(),
        None,
        &[text("name", "x")],
    );
    let said = crate::write::log::SAID.with(|s| s.borrow().clone());
    assert!(
        said.iter().any(|l| l.contains("refused locked")),
        "{said:?}"
    );
}
