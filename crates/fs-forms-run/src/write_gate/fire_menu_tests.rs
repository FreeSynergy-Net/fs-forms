//! Tests: the entries of a context menu (`menu` with an entry: the name of the action is its command), several actions on one gesture
//! without an entry, an unknown entry or an entry at another slot, and a drop through the catalog slot that knows no channel name.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};

use super::fire_tests::{PLACE, action, gate, text};
use crate::view::ActionView;
use crate::write::fixture::{FakeWriter, MOVE as MOVE_KEY, REMOVE, first};

#[test]
fn several_actions_on_one_gesture_without_an_entry_are_ambiguous() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(two_menu(), &w);
    let refused = g
        .fire(Gesture::new("menu"), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(refused.code, "gesture-ambiguous");
    assert_eq!(refused.params, [("trigger".to_owned(), "menu".to_owned())]);
    assert!(g.may_fire(Gesture::new("menu"), Some(&first())).is_err());
    assert!(w.calls.lock().unwrap().is_empty());
}

#[test]
fn the_entry_of_the_menu_is_the_name_of_the_action_and_runs_only_that_one() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(two_menu(), &w);
    g.may_fire(Gesture::menu_entry(REMOVE), Some(&first()))
        .expect("the entry is allowed");
    g.fire(Gesture::menu_entry(REMOVE), Some(&first()), &[])
        .expect("fires");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, REMOVE, "the entry names which one runs");
}

#[test]
fn an_unknown_entry_is_unbound_and_an_entry_at_another_slot_too() {
    let w = Arc::new(FakeWriter::default());
    let mut all = two_menu();
    all.push(action(Some(PLACE), "drop", MOVE_KEY));
    let g = gate(all, &w);
    let unknown = g
        .fire(Gesture::menu_entry("nobody"), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(unknown.code, "gesture-unbound");
    assert!(
        g.may_fire(Gesture::menu_entry("nobody"), Some(&first()))
            .is_err()
    );
    let at_drop = Gesture {
        trigger: "drop",
        entry: Some(MOVE_KEY),
        answered: false,
    };
    assert_eq!(
        g.fire(at_drop, Some(&first()), &[]).unwrap_err().code,
        "gesture-unbound"
    );
    assert!(w.calls.lock().unwrap().is_empty());
}

fn two_menu() -> Vec<ActionView> {
    vec![
        action(Some(PLACE), "menu", REMOVE),
        action(Some(PLACE), "menu", "card.claim"),
    ]
}

#[test]
fn a_drop_through_the_catalog_slot_knows_no_channel_name() {
    // the module binds `card.move` to a channel; an action for a command the module binds to no channel is unbound (no fallback
    // "the name of the channel is the command")
    let w = Arc::new(FakeWriter::default());
    let g = gate(vec![action(Some(PLACE), "drop", "move")], &w);
    let refused = g
        .fire(Gesture::new("drop"), Some(&first()), &[text("column", "x")])
        .unwrap_err();
    assert_eq!(refused.code, "gesture-unbound");
}
