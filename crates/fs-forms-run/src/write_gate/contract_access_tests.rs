//! Tests: what the declaration says of the ACCESS of a command (`delete` asks first with danger unless the module can take it back),
//! of its `revert` (a line that runs at once and is undoable) and of its `one_of` alternatives (record OR id), at the gate.
//!
//! Pattern: none (tests). Mutants (by hand, red): `delete` not asking; `revert` not making a line undoable; `one_of` not asked.

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};
use fs_components_core::menu::Asks;

use super::contract_tests::{cmd, gate_of};
use super::fire_tests::text;
use crate::command_params::{Access, DeclaredCommand, Param};

#[test]
fn what_deletes_asks_with_danger_unless_the_module_can_take_it_back() {
    let delete = |revert: Option<&str>| DeclaredCommand {
        access: Some(Access::Delete),
        revert: revert.map(str::to_owned),
        ..cmd("x.delete", Vec::new())
    };
    // no revert: a line that asks, marked danger; the gesture waits for the answer
    let (g, records) = gate_of(vec![delete(None)], &[], "menu", "x.delete");
    assert_eq!(
        g.menu_lines(Some("k"))[0].asks,
        Asks::Confirm { danger: true }
    );
    let ask = g
        .ask_of(Gesture::menu_entry("x.delete"), Some("k"))
        .unwrap()
        .unwrap();
    assert_eq!(ask.confirm.as_ref().map(|c| c.danger), Some(true));
    assert_eq!(
        g.fire(Gesture::menu_entry("x.delete"), Some("k"), &[])
            .unwrap_err()
            .code,
        "confirm-needed"
    );
    assert!(records.calls.lock().unwrap().is_empty());
    g.fire(Gesture::menu_entry("x.delete").answered(), Some("k"), &[])
        .expect("answered");
    assert_eq!(records.calls.lock().unwrap().len(), 1);
    // with a revert: no question, undoable, runs at once
    let (g, records) = gate_of(vec![delete(Some("x.restore"))], &[], "menu", "x.delete");
    assert_eq!(g.menu_lines(Some("k"))[0].asks, Asks::Undoable);
    assert!(
        g.ask_of(Gesture::menu_entry("x.delete"), Some("k"))
            .unwrap()
            .is_none()
    );
    g.fire(Gesture::menu_entry("x.delete"), Some("k"), &[])
        .expect("runs at once");
    assert_eq!(records.calls.lock().unwrap().len(), 1);
}

#[test]
fn one_of_wants_at_least_one_of_each_list_and_counts_none_as_required_one_by_one() {
    let decl = DeclaredCommand {
        one_of: vec![vec!["record".into(), "id".into()]],
        params: vec![
            Param {
                name: "id".into(),
                required: true,
                ..Param::default()
            },
            Param {
                name: "name".into(),
                ..Param::default()
            },
        ],
        ..cmd("x.update", Vec::new())
    };
    let (g, records) = gate_of(vec![decl], &[], "activate", "x.update");
    let act = Gesture::new("activate");
    // neither the record nor the id: refused at the first name
    let why = g.fire(act, None, &[text("name", "N")]).unwrap_err();
    assert_eq!(why.code, "form-write-missing");
    assert!(
        why.params
            .contains(&("field".to_owned(), "record".to_owned()))
    );
    assert!(records.calls.lock().unwrap().is_empty());
    // the record is enough (the declared `id` is not required one by one)
    g.fire(act.answered(), Some("k"), &[text("name", "N")])
        .expect("record");
    // the id is enough without a record
    g.fire(act.answered(), None, &[WriteArg::text("id", "urn:x")])
        .expect("id");
    assert_eq!(records.calls.lock().unwrap().len(), 2);
}
