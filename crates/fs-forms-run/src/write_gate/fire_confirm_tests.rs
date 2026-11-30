//! An action with `confirm` is carried out only after the reader answered (`Gesture::answered`): before that `confirm-needed`.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};

use super::fire_tests::{PLACE, action, gate};
use crate::write::fixture::{FakeWriter, REMOVE, first};

#[test]
fn an_action_with_confirm_waits_for_the_answer_and_runs_once_after_it() {
    let w = Arc::new(FakeWriter::default());
    let mut delete = action(Some(PLACE), "menu", REMOVE);
    delete.confirm = true;
    let g = gate(vec![delete], &w);
    g.may_fire(Gesture::menu_entry(REMOVE), Some(&first()))
        .expect("the menu may offer it");
    // no answer yet: refused `confirm-needed`, the module is not asked
    let refused = g
        .fire(Gesture::menu_entry(REMOVE), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(refused.code, "confirm-needed");
    assert!(w.calls.lock().unwrap().is_empty());
    // the reader confirmed: one call
    g.fire(Gesture::menu_entry(REMOVE).answered(), Some(&first()), &[])
        .expect("fires after the answer");
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}

#[test]
fn an_action_without_confirm_still_runs() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(vec![action(Some(PLACE), "menu", REMOVE)], &w);
    g.fire(Gesture::menu_entry(REMOVE), Some(&first()), &[])
        .expect("fires");
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}
