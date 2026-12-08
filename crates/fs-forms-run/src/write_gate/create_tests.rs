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
        source: crate::SourceId::UNSAID,
        records: Arc::new(records(w, d)),
        actions: Arc::new(vec![action(Some(PLACE), "activate", MAKE)]),
        form: "cards-in-columns".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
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

/// Overlays that keep what a question asked: no window, the dialog is the request.
#[derive(Default)]
struct Asked {
    requests: std::sync::Mutex<Vec<fs_components_core::overlays::AskRequest>>,
}

impl fs_components_core::overlays::Overlays for Asked {
    fn open_menu(&self, _req: fs_components_core::overlays::MenuRequest) {}
    fn ask(&self, req: fs_components_core::overlays::AskRequest) {
        self.requests.lock().unwrap().push(req);
    }
    fn toast(&self, _text: &str, _undo: bool) {}
}

fn question(g: WriteGate) -> (crate::create_ask::Question, Arc<Asked>) {
    let asked = Arc::new(Asked::default());
    let q = crate::create_ask::Question {
        overlays: asked.clone(),
        gate: Arc::new(g),
        action: action(Some(PLACE), "activate", MAKE),
        field: "name".to_owned(),
        origin: "empty-action".to_owned(),
        scope: Arc::new(fs_components_core::page_scope::NoScope),
        record: None,
        selection: None,
    };
    (q, asked)
}

#[test]
fn the_question_is_one_required_text_field_asked_through_the_overlays() {
    let w = Arc::new(FakeWriter::default());
    let (q, asked) = question(gate(true, false, &w));
    q.open();
    let requests = asked.requests.lock().unwrap();
    assert_eq!(
        requests.len(),
        1,
        "one request, no dialog of the host's own"
    );
    assert_eq!(requests[0].origin, "empty-action");
    let fields = requests[0].ask.fields();
    assert_eq!(fields.len(), 1);
    assert_eq!(
        (fields[0].name.as_str(), fields[0].required),
        ("name", true)
    );
}

#[test]
fn a_refusal_is_the_dialogs_with_its_reason_and_an_acceptance_is_one_call() {
    // refused: the page does not offer the command; the dialog gets the reason (it stays open: `Err`), nothing was sent
    let w = Arc::new(FakeWriter::default());
    let (q, _) = question(gate(false, false, &w));
    let refused = q.submit(&[WriteArg::text("name", "Ann")]).unwrap_err();
    assert_eq!(refused.reason, "locked");
    assert!(w.calls.lock().unwrap().is_empty());
    // accepted: `Ok` closes the dialog, exactly one call
    let w = Arc::new(FakeWriter::default());
    let (q, _) = question(gate(true, false, &w));
    assert!(q.submit(&[WriteArg::text("name", "Ann")]).is_ok());
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}
