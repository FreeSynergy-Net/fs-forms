//! The expectation after a conflict and around it: (d) the dialog opened again shows the NEW record and the next save carries the new pin;
//! a delete confirm uses the revision seen when it was chosen; a background reload does not change the sent expect; the declaration.
//!
//! Pattern: Fake (a module with a CAS store behind the port `Writer`), Spy (the calls it was sent).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture, WriteValue};
use fs_module::Expect;

use super::Expectation;
use super::expect_support::{
    Cas, DELETE, OldPort, TOUCH, UPDATE, commands, expects, gate, gate_over, now_at, records_of,
    save, shown_title,
};
use crate::command_params::declared;
use crate::write::fixture::first;

#[test]
fn c_a_command_that_declares_none_never_sends_the_revision_the_record_has() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(TOUCH), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
}

#[test]
fn c_a_port_without_invoke_command_expecting_refuses_a_required_command_instead_of_sending_it() {
    let cas = Cas::new(Some(7));
    let g = gate_over(Arc::new(OldPort(records_of(&cas))));
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    assert!(save(&g, UPDATE, "Mine").is_err(), "refused, never sent");
    assert!(
        cas.calls.lock().unwrap().is_empty(),
        "the module saw no call: the expectation was not dropped silently"
    );
    assert_eq!(cas.store.lock().unwrap().title, "Old");
    // the command that wants none still goes through the old way
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
}

#[test]
fn d_after_the_conflict_the_dialog_shows_the_new_record_and_the_next_save_carries_the_new_pin() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    assert!(save(&g, UPDATE, "Mine").is_err());
    // the old dialog is spent: its input belongs to the old record and is never sent with the new revision
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    assert_eq!(
        expects(&cas).len(),
        1,
        "the second try never reached the module"
    );
    // the dialog opened again shows the NEW record, not the old input
    assert_eq!(
        shown_title(&g, UPDATE),
        [WriteValue::Text("Other".to_owned())]
    );
    assert_eq!(save(&g, UPDATE, "Mine"), Ok(()));
    assert_eq!(expects(&cas), [Some("7".to_owned()), Some("8".to_owned())]);
    assert_eq!(
        (cas.rev(), cas.store.lock().unwrap().title.clone()),
        (Some(9), "Mine".to_owned())
    );
}

#[test]
fn a_delete_confirm_sends_the_revision_of_the_record_seen_when_it_was_chosen() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    let ask = g
        .ask_of(Gesture::menu_entry(DELETE), Some(&first()))
        .unwrap()
        .expect("a delete asks");
    assert!(
        ask.fields().is_empty(),
        "no field, the revision is not asked"
    );
    cas.other_writer("Other");
    let refused = g
        .fire(Gesture::menu_entry(DELETE).answered(), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(refused.code, "form-source-conflict");
    assert_eq!(expects(&cas), [Some("7".to_owned())]);
    assert!(
        !cas.store.lock().unwrap().gone,
        "the changed record was not deleted"
    );
    // chosen again on the new record: accepted with the new revision
    g.ask_of(Gesture::menu_entry(DELETE), Some(&first()))
        .unwrap();
    g.fire(Gesture::menu_entry(DELETE).answered(), Some(&first()), &[])
        .expect("accepted");
    assert!(cas.store.lock().unwrap().gone);
    assert_eq!(expects(&cas)[1].as_deref(), Some("8"));
}

#[test]
fn a_background_reload_between_open_and_save_does_not_change_the_sent_expect() {
    let cas = Cas::new(Some(7));
    let records = records_of(&cas);
    let g = gate_over(records.clone());
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    // the host reads the module again behind the dialog: it now sees revision 8
    *records.fresh.write().unwrap() = Some(Arc::new(vec![cas.data()]));
    assert_eq!(now_at(&g).as_deref(), Some("8"));
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    assert_eq!(
        expects(&cas),
        [Some("7".to_owned())],
        "the pin of the opening was sent, not what the reload saw"
    );
}

#[test]
fn the_expectation_is_what_the_declaration_says_and_an_unknown_word_counts_as_required() {
    let all = commands();
    assert!(Expectation::of(Some(&all[0])).is_required());
    assert!(!Expectation::of(Some(&all[1])).is_required());
    assert!(!Expectation::of(None).is_required());
    let mut other = declared("y.update", Vec::new());
    other.expect = Expect::from_word("maybe");
    assert!(
        Expectation::of(Some(&other)).is_required(),
        "fail closed: a word this host does not know is read as required"
    );
    assert!(
        Expectation::of(Some(&other)).expect_of(None).is_err(),
        "and without a pin it is refused"
    );
}
