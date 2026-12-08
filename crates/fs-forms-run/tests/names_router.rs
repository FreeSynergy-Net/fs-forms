//! What the router of the composite holds and what it does not: only answers, only missing ids are asked, nothing for
//! candidates, nothing guessed when an owner answers short or cannot be reached; and the hub gives no view the port of its shared cache.
//!
//! Test: example-based.

mod names_support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_forms_run::{
    Candidates, Coded, CompositeRecords, FakeModule, HoldCounts, Module, Names, RecordHub,
    RecordKey, Records, RecordsPart, Referred, SideItem, Sought,
};
use fs_interfaces::module::{Named, RecordId, TargetType};
use names_support::{Flaw, Owner, Window, id, kind, sample, source};

fn shown(name: &str) -> Referred {
    Referred::Answer(Named::shown(name))
}

#[test]
fn an_answer_is_held_and_only_what_is_missing_is_asked_in_the_order_given() {
    let window = Window::new();
    let names = window.records.names_port();
    let person = kind("Person");
    let ann = [id("urn:ann")];
    assert_eq!(names.names(&person, &ann), vec![Referred::Pending]);
    assert_eq!(names.names(&person, &ann), vec![shown("Ann")]);
    let asked = window.asked.load(Ordering::SeqCst);
    assert_eq!(names.names(&person, &ann), vec![shown("Ann")]);
    assert_eq!(window.asked.load(Ordering::SeqCst), asked, "held");

    let both = [id("urn:bo"), id("urn:ann")];
    assert_eq!(
        names.names(&person, &both),
        vec![Referred::Pending, shown("Ann")]
    );
    assert_eq!(*window.owner().last.lock().unwrap(), vec!["urn:bo"]);
    // the same router every time, so what it holds lives as long as the window
    assert_eq!(
        window.records.names_port().names(&person, &ann),
        vec![shown("Ann")]
    );
    assert_eq!(window.asked.load(Ordering::SeqCst), asked + 1);
}

#[test]
fn candidates_are_asked_every_time() {
    let window = Window::new();
    let names = window.records.names_port();
    for expected in 1..=2 {
        let got = names.candidates(&kind("Person"), &sample().crowded);
        assert!(matches!(got, Ok(Candidates::Found(_))));
        assert_eq!(window.asked.load(Ordering::SeqCst), expected);
    }
}

#[test]
fn nobody_and_two_are_said_with_their_codes() {
    let window = Window::new();
    let names = window.records.names_port();
    assert!(names.owns(&kind("Person")));
    assert!(!names.owns(&kind("Boat")));
    assert_eq!(
        names.candidates(&kind("Boat"), &sample().crowded),
        Err(Coded::new("ref-no-owner"))
    );
    let asked = Arc::new(AtomicUsize::new(0));
    let second = names_support::Connected(Owner::new(Flaw::None, &asked));
    assert!(window.records.reconnect(source(2), Arc::new(second)));
    // two owners is still "somebody owns it", so a window above says "twice", not "install a module"
    assert!(names.owns(&kind("Person")));
}

#[test]
fn an_owner_that_answers_short_shows_nothing_and_nothing_is_held() {
    let asked = Arc::new(AtomicUsize::new(0));
    let owner = Owner::new(Flaw::DropsAnAnswer, &asked);
    let window = CompositeRecords::new(vec![RecordsPart::new(
        [source(1)],
        Arc::new(names_support::Connected(owner)),
    )])
    .expect("one source");
    let names = window.names_port();
    let ids = [id("urn:ann"), id("urn:bo")];
    for _ in 0..3 {
        assert_eq!(
            names.names(&kind("Person"), &ids),
            vec![Referred::Unreachable; 2]
        );
    }
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

/// Cannot be reached at the first question, answers afterwards.
#[derive(Default)]
struct Late {
    answers: Mutex<Vec<Referred>>,
}

struct LatePort(Arc<Late>);

impl Names for LatePort {
    fn owns(&self, _target: &TargetType) -> bool {
        true
    }
    fn names(&self, _target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        let next = self.0.answers.lock().unwrap().pop();
        vec![next.unwrap_or_else(|| shown("Ann")); ids.len()]
    }
    fn candidates(&self, _target: &TargetType, _sought: &Sought) -> Result<Candidates, Coded> {
        Ok(Candidates::Pending)
    }
}

struct LateRecords(Arc<Late>);

impl Records for LateRecords {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn names_port(&self) -> Arc<dyn Names> {
        Arc::new(LatePort(Arc::clone(&self.0)))
    }
}

#[test]
fn unreachable_and_no_owner_are_never_held() {
    for first in [Referred::Unreachable, Referred::NoOwner] {
        let late = Arc::new(Late {
            answers: Mutex::new(vec![first.clone()]),
        });
        let window = CompositeRecords::new(vec![RecordsPart::new(
            [source(1)],
            Arc::new(LateRecords(late)),
        )])
        .expect("one source");
        let names = window.names_port();
        let ann = [id("urn:ann")];
        assert_eq!(names.names(&kind("Person"), &ann), vec![first]);
        assert_eq!(names.names(&kind("Person"), &ann), vec![shown("Ann")]);
    }
}

#[test]
fn a_view_of_the_hub_never_gets_the_port_of_the_shared_cache() {
    let asked = Arc::new(AtomicUsize::new(0));
    let owner = Owner::new(Flaw::None, &asked);
    let module: Arc<dyn Module> = FakeModule::new(
        Arc::new(HoldCounts::default()),
        Box::new(move |_| {
            Arc::new(names_support::Connected(Arc::clone(&owner))) as Arc<dyn Records>
        }),
    );
    let hub = RecordHub::new();
    let key = RecordKey {
        range: "net.freesynergy.People".into(),
        scope: None,
    };
    let first = hub.attach(&key, &module).expect("attached");
    let second = hub.attach(&key, &module).expect("attached");
    let person = kind("Person");
    assert!(
        module.records(None).names_port().owns(&person),
        "the records behind the cache own the type, else this proves nothing"
    );

    for (name, records) in [
        ("first grip", first.records()),
        ("second grip", second.records()),
        ("cache", first.cache()),
    ] {
        let names = records.names_port();
        assert!(!names.owns(&person), "{name}");
        assert_eq!(
            names.names(&person, &[id("urn:ann")]),
            vec![Referred::NoOwner],
            "{name}"
        );
    }
    assert_eq!(asked.load(Ordering::SeqCst), 0, "the owner was never asked");
}
