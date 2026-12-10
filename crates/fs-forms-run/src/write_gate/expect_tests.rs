//! The expectation end to end over a fake module with a compare-and-set store: the revision of a record is read with it
//! (`RecordView.revision`), pinned when the dialog opens, never asked and never an argument, sent as the `expect` of the write, and a
//! save over a record that moved meanwhile is refused as a conflict (the host reads again, the old dialog is spent, the next opening
//! shows and pins the new record).
//!
//! Tests: (a) open + save; (b) a second writer moves the record, the first dialog is refused and the host reloaded (a and b are the proof
//! of the same pin); (c) a command that declares none sends none, a required one without a pin is refused before sending, a port without
//! `invoke_command_expecting` refuses instead of sending; (d) after the conflict the dialog shows the NEW values and the next save carries
//! the new pin; a delete confirm uses the revision seen when it was chosen; a background reload does not change the sent expect.
//!
//! Pattern: Fake (a module with a CAS store behind the port `Writer`), Spy (the calls it was sent).

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_interfaces::module::RevisionToken;

use super::DialogKey;
use super::expect_support::{Cas, TOUCH, UPDATE, expects, gate, now_at, save};
use crate::write::fixture::first;

#[test]
fn a_open_and_save_sends_the_pinned_revision_as_expect_asks_none_and_the_store_moves_on() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    let ask = g
        .ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap()
        .expect("the edit asks");
    let names: Vec<String> = ask.fields().iter().map(|f| f.name.clone()).collect();
    assert_eq!(
        names,
        ["title"],
        "neither the id nor the revision is a field"
    );
    assert_eq!(save(&g, UPDATE, "New"), Ok(()));
    let calls = cas.calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].expect,
        Some(RevisionToken::from_wire("7".to_owned()))
    );
    assert!(
        calls[0].args.iter().all(|(n, _)| n != "rev"),
        "the revision is no argument: {:?}",
        calls[0].args
    );
    assert_eq!(cas.rev(), Some(8), "the store is at N+1");
    assert_eq!(
        now_at(&g).as_deref(),
        Some("8"),
        "the host read again after the save"
    );
}

#[test]
fn b_a_record_that_moved_meanwhile_refuses_the_save_writes_nothing_and_the_host_reads_again() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    let writes = cas.store.lock().unwrap().writes;
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    let s = cas.store.lock().unwrap();
    assert_eq!(
        (s.title.as_str(), s.writes),
        ("Other", writes),
        "nothing was written"
    );
    drop(s);
    assert_eq!(expects(&cas), [Some("7".to_owned())], "the pin was sent");
    assert_eq!(*cas.reloads.lock().unwrap(), 1, "the host reloaded");
    assert_eq!(now_at(&g).as_deref(), Some("8"));
    let key = DialogKey::new("cards-in-columns", UPDATE, &first());
    assert_eq!(g.records.dialogs(g.at()).unwrap().pinned(&key), None);
}

#[test]
fn c_a_command_declaring_none_sends_none_and_a_required_one_without_a_pin_is_refused_before_sending()
 {
    let cas = Cas::new(None);
    let g = gate(&cas);
    // declares none (`x.touch`): no expect, the call goes
    g.ask_of(Gesture::menu_entry(TOUCH), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
    // required (`x.update`) and the record said no revision: refused here, the module is never asked
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    assert_eq!(
        save(&g, UPDATE, "U"),
        Err(super::MISSING_EXPECTATION.to_owned())
    );
    assert_eq!(expects(&cas).len(), 1, "no second call reached the module");
}
