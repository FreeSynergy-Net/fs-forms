//! Tests: `gesture-unbound` says WHICH place refused (`why`): no action of the place for the trigger, a block without that slot, or a
//! command the module binds to no channel of the form (the status line shows the same sentence for all three, so the cause is read
//! here and in the log).
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};

use super::WriteGate;
use super::fire_tests::{PLACE, action, gate, text};
use crate::write::fixture::{FakeWriter, first};

fn why(g: &WriteGate, gesture: Gesture<'_>) -> (String, String) {
    let refused = g
        .fire(gesture, Some(&first()), &[text("column", "x")])
        .unwrap_err();
    let why = refused
        .params
        .iter()
        .find(|(k, _)| k == "why")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    (refused.code, why)
}

#[test]
fn each_of_the_three_refusals_names_its_cause() {
    let w = Arc::new(FakeWriter::default());
    // no action at this place for `drop`
    let g = gate(
        vec![action(Some("block:other/main"), "drop", "card.move")],
        &w,
    );
    assert_eq!(
        why(&g, Gesture::new("drop")),
        ("gesture-unbound".into(), "no-action".into())
    );
    // an action for a trigger the block has no slot for
    let g = gate(vec![action(Some(PLACE), "nonsense", "card.move")], &w);
    assert_eq!(
        why(&g, Gesture::new("nonsense")),
        ("gesture-unbound".into(), "no-slot".into())
    );
    // the command is bound by the module to no channel of the form
    let g = gate(vec![action(Some(PLACE), "drop", "x.unbound")], &w);
    assert_eq!(
        why(&g, Gesture::new("drop")),
        ("gesture-unbound".into(), "no-channel".into())
    );
}
