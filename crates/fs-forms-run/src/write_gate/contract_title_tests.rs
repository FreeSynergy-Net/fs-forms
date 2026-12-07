//! Tests: the title of a dialog and the refusal of a create without a required value.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};

use super::WriteGate;
use super::contract_tests::{cmd, gate_of, typed};
use super::fire_tests::{PLACE, action};
use crate::command_params::Param;

#[test]
fn the_title_is_the_word_of_the_module_and_the_message_of_the_description_overrides_it() {
    let mut decl = cmd("x.edit", vec![typed("a", None)]);
    decl.label = Some("m.cmd.edit".into());
    let (g, _) = gate_of(vec![decl.clone()], &[], "menu", "x.edit");
    assert_eq!(
        g.ask_of(Gesture::menu_entry("x.edit"), Some("k"))
            .unwrap()
            .unwrap()
            .title,
        "Edit contact"
    );
    assert_eq!(g.menu_lines(Some("k"))[0].label, "Edit contact");
    // the description has its own message for the command
    let mut a = action(Some(PLACE), "menu", "x.edit");
    a.label = "Bearbeiten".into();
    let g = WriteGate {
        source: crate::SourceId::UNSAID,
        actions: Arc::new(vec![a]),
        ..gate_of(vec![decl], &[], "menu", "x.edit").0
    };
    assert_eq!(g.menu_lines(Some("k"))[0].label, "Bearbeiten");
}

#[test]
fn a_create_without_a_required_value_is_refused_at_the_field_and_an_edit_may_leave_it_to_the_row() {
    let decl = cmd(
        "x.create",
        vec![{
            let mut p = Param::new("name");
            p.required = true;
            p
        }],
    );
    // create: no record, nothing sent for the required `name`: refused, nothing called
    let (g, records) = gate_of(
        vec![decl.clone()],
        &[("name", "from-row")],
        "activate",
        "x.create",
    );
    let why = g
        .fire(Gesture::new("activate").answered(), None, &[])
        .unwrap_err();
    assert_eq!(why.code, "form-write-missing");
    assert!(
        why.params
            .contains(&("field".to_owned(), "name".to_owned()))
    );
    assert!(records.calls.lock().unwrap().is_empty());
    // an edit that sends nothing for it keeps what the row has
    g.fire(Gesture::new("activate").answered(), Some("k"), &[])
        .expect("the row has a name");
    assert_eq!(records.calls.lock().unwrap().len(), 1);
}
