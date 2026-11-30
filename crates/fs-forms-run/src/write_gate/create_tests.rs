//! Tests: a command WITHOUT a record is a command of the page (create): it goes through the gate with the `activate` of the place when
//! the `may` of the PAGE names it (a `may` of a row never lets it through), with the arguments the gesture carries; without that `may`
//! the gesture is `locked` and the module is not asked.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::write::fixture::{FakeWriter, data, first, records};

const MAKE: &str = "x.make";

fn gate(page_may: bool, row_may: bool, w: &Arc<FakeWriter>) -> WriteGate {
    let mut d = data();
    d.commands.push(MAKE.to_owned());
    if page_may {
        d.may.push(MAKE.to_owned());
    }
    if row_may {
        let key = first();
        d.rows
            .iter_mut()
            .find(|r| r.key == key)
            .expect("the first card")
            .may
            .push(MAKE.to_owned());
    }
    WriteGate {
        records: Arc::new(records(w, d)),
        actions: Arc::new(vec![action(Some(PLACE), "activate", MAKE)]),
        form: "cards-in-columns".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
    }
}

#[test]
fn the_page_may_lets_a_create_through_with_the_line_the_gesture_carries() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(true, false, &w);
    g.may_fire(Gesture::new("activate"), None).expect("may");
    g.fire(
        Gesture::new("activate"),
        None,
        &[WriteArg::text("name", "Ann")],
    )
    .expect("accepted");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, MAKE);
    assert_eq!(calls[0].record, None);
    assert_eq!(calls[0].args, [("name".to_owned(), "Ann".to_owned())]);
}

#[test]
fn a_row_may_never_lets_a_create_without_a_record_through() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(false, true, &w);
    let refused = g.may_fire(Gesture::new("activate"), None).unwrap_err();
    assert_eq!(refused.code, "locked");
    assert!(
        g.fire(
            Gesture::new("activate"),
            None,
            &[WriteArg::text("name", "Ann")]
        )
        .is_err()
    );
    assert!(
        w.calls.lock().unwrap().is_empty(),
        "the module is not asked"
    );
}

#[test]
fn the_line_a_person_types_is_the_field_the_module_maps_to_the_naming_channel() {
    // the cards need a column and a title; the title names the card
    let d = data();
    assert_eq!(
        crate::write::naming_field(&d),
        Some(crate::write::fixture::field(&d, "title"))
    );
}
