//! Tests: the answer of a dialog is named as the module DECLARES the parameters of the command (`commands.json`), not as the channels of
//! the gesture slot. The calendar bug: `quick-add` of `calendar-grid` carries `label,start,end,all-day` (channels of the slot), the
//! dialog of `event.create` answers `title,start,end,all-day,location,note`; the answer went through the channels and ended as
//! `form-write-missing` (no `label`), the module `event` was never asked. Now the answered gesture is ONE call of the command with
//! the values as they are; no name (`label`, `title`) is known to the host, the names come from the declaration.
//!
//! The parameters are those of `catalog/commands.json` of fs-module-event main (ff814d68), as `event_ask_tests` has them.
//!
//! Pattern: none (tests). Mutants (by hand, red): the answered gesture on the channel way (the old code: `form-write-missing`); a
//! name the module does not declare passes.

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};

use super::WriteGate;
use super::fire_tests::{PLACE, action, text};
use crate::command_params::{declared, param};
use crate::write::fixture::{CREATE, FakeWriter, data, records};

fn gate(w: &Arc<FakeWriter>) -> WriteGate {
    let mut r = records(w, data());
    r.declared = vec![declared(
        CREATE,
        ["title", "start", "end", "all-day", "location", "note"]
            .iter()
            .map(|n| param(n, matches!(*n, "title" | "start" | "end")))
            .collect(),
    )];
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(r),
        actions: Arc::new(vec![action(Some(PLACE), "quick-add", CREATE)]),
        form: "cards-in-columns".into(),
        block: "calendar-grid".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

fn answer() -> Vec<WriteArg> {
    vec![
        text("title", "Plakat abholen"),
        text("start", "2026-11-27T09:00:00"),
        text("end", "2026-11-27T10:00:00"),
        text("all-day", "false"),
    ]
}

#[test]
fn the_answer_of_the_dialog_is_one_call_of_the_command_with_the_declared_names() {
    let w = Arc::new(FakeWriter::default());
    gate(&w)
        .fire(Gesture::new("quick-add").answered(), None, &answer())
        .expect("accepted, not form-write-missing");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "exactly one call");
    assert_eq!(calls[0].command, CREATE);
    assert_eq!(calls[0].record, None);
    let names: Vec<_> = calls[0].args.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["title", "start", "end", "all-day"]);
}

#[test]
fn a_name_the_module_does_not_declare_is_refused_before_the_module_is_asked() {
    let w = Arc::new(FakeWriter::default());
    let mut args = answer();
    args.push(text("label", "x"));
    let why = gate(&w)
        .fire(Gesture::new("quick-add").answered(), None, &args)
        .unwrap_err();
    assert_eq!(why.code, "form-write-unknown");
    assert!(w.calls.lock().unwrap().is_empty());
}

#[test]
fn a_missing_title_is_said_with_its_field_not_as_a_channel() {
    let w = Arc::new(FakeWriter::default());
    let args: Vec<_> = answer().into_iter().filter(|a| a.name != "title").collect();
    let why = gate(&w)
        .fire(Gesture::new("quick-add").answered(), None, &args)
        .unwrap_err();
    assert_eq!(why.code, "form-write-missing");
    assert_eq!(why.params, [("field".to_owned(), "title".to_owned())]);
    assert!(w.calls.lock().unwrap().is_empty());
}
