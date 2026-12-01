//! Tests: the dialogs of the select of boards ("New board" at the slot `create`) and of the board menu (rename), built from the real
//! `catalog/commands.json` of the module planning 0.1.0 (`tests/fixtures/b7/planning-0.1.0-commands.json`, a copy of
//! unreviewed/planning-registry-0-1-0 cf70ee3): `board.create` asks the name (required) and the optional label in ONE group, `board.rename`
//! asks only the new name, and an answered `create` reaches the module with exactly those values. The fixture is read by the reader of
//! the module itself, nothing is written by hand.
//!
//! Pattern: none (tests). Mutants (by hand, red): `create` not a gesture of the select (`gesture-unbound`); `required` dropped on `name`;
//! the label put in a group of its own; the answered values sent under other names.

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_module::CommandKind;

use super::contract_tests::{fields, gate_in};
use crate::command_params::DeclaredCommand;

fn planning() -> Vec<DeclaredCommand> {
    let text = include_str!("../../tests/fixtures/b7/planning-0.1.0-commands.json");
    fs_module::read_commands(text, |_| CommandKind::Set).expect("the commands.json of planning")
}

#[test]
fn board_create_at_the_slot_create_asks_name_and_label_in_one_group() {
    let (g, _) = gate_in("select", planning(), &[], "create", "board.create");
    assert!(g.may_fire(Gesture::new("create"), None).is_ok());
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let got: Vec<_> = fields(&ask)
        .iter()
        .map(|f| (f.name.clone(), f.required, f.context.clone()))
        .collect();
    assert_eq!(
        got,
        [("name".into(), true, None), ("label".into(), false, None)]
    );
    assert_eq!(ask.items.len(), 1, "one group: {:?}", ask.items.len());
}

#[test]
fn an_answered_create_reaches_the_module_with_the_declared_names() {
    let (g, records) = gate_in("select", planning(), &[], "create", "board.create");
    let args = [super::fire_tests::text("name", "Home")];
    g.fire(Gesture::new("create").answered(), None, &args)
        .expect("accepted");
    let calls = records.calls.lock().unwrap();
    assert_eq!(
        *calls,
        [(
            "board.create".to_owned(),
            None,
            vec![("name".to_owned(), "Home".to_owned())]
        )]
    );
}

#[test]
fn board_rename_asks_only_the_new_name() {
    let (g, _) = gate_in("board", planning(), &[], "menu", "board.rename");
    let ask = g
        .ask_of(Gesture::menu_entry("board.rename"), Some("b1"))
        .unwrap()
        .unwrap();
    let got: Vec<_> = fields(&ask)
        .iter()
        .map(|f| (f.name.clone(), f.required))
        .collect();
    assert_eq!(got, [("name".to_owned(), true)]);
}

#[test]
fn a_place_that_binds_no_create_refuses_the_gesture() {
    let (g, _) = gate_in("select", planning(), &[], "menu", "board.create");
    assert!(g.may_fire(Gesture::new("create"), None).is_err());
}
