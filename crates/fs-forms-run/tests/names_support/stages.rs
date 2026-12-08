//! The two stages the kit is run on: one owner alone, and a window over two modules.
//!
//! Pattern: Template Method (the hooks of `NamesStage`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_forms_run::{CompositeRecords, NamesStage, Questions, Records, RecordsPart, SourceId};
use fs_interfaces::module::{Named, RecordId};

use super::{Connected, Flaw, Owner, again, rename};

/// The stage of one owner alone.
pub struct Alone {
    owner: Mutex<Arc<Owner>>,
    asked: Arc<AtomicUsize>,
    flaw: Flaw,
}

impl Alone {
    pub fn new(flaw: Flaw) -> Self {
        let asked = Arc::default();
        Self {
            owner: Mutex::new(Owner::new(flaw, &asked)),
            asked,
            flaw,
        }
    }

    fn owner(&self) -> Arc<Owner> {
        Arc::clone(&self.owner.lock().unwrap())
    }
}

impl NamesStage for Alone {
    fn records(&self) -> Arc<dyn Records> {
        Arc::new(Connected(self.owner()))
    }
    fn rename(&self, record: &RecordId, to: Named) {
        rename(&self.owner(), record, to);
    }
    fn reconnect(&self, record: &RecordId, to: Named) {
        if self.flaw != Flaw::KeepsAcrossConnections {
            let new = again(&self.owner(), record, to, self.flaw);
            *self.owner.lock().unwrap() = new;
        }
    }
    fn questions(&self) -> Questions {
        Questions(self.asked.load(Ordering::SeqCst))
    }
    /// A subject that is one owner has no second one; the broken one pretends to and asks itself.
    fn second_owner(&self) -> Option<Arc<dyn Records>> {
        (self.flaw == Flaw::GuessesBetweenTwo).then(|| self.records())
    }
}

/// The stage of a window over two modules: source 1 owns `Person`, source 2 owns nothing.
pub struct Window {
    pub records: Arc<CompositeRecords>,
    owner: Mutex<Arc<Owner>>,
    pub asked: Arc<AtomicUsize>,
}

impl Window {
    pub fn new() -> Self {
        let asked = Arc::default();
        let owner = Owner::new(Flaw::None, &asked);
        let other = Owner::new(Flaw::None, &asked);
        let records = CompositeRecords::new(vec![
            RecordsPart::new([source(1)], Arc::new(Connected(Arc::clone(&owner)))),
            // records that own nothing
            RecordsPart::new([source(2)], other),
        ])
        .expect("two sources");
        Self {
            records: Arc::new(records),
            owner: Mutex::new(owner),
            asked,
        }
    }

    pub fn owner(&self) -> Arc<Owner> {
        Arc::clone(&self.owner.lock().unwrap())
    }
}

pub fn source(n: u32) -> SourceId {
    SourceId::from_layout(n)
}

impl NamesStage for Window {
    fn records(&self) -> Arc<dyn Records> {
        Arc::clone(&self.records) as _
    }
    fn rename(&self, record: &RecordId, to: Named) {
        rename(&self.owner(), record, to);
    }
    fn reconnect(&self, record: &RecordId, to: Named) {
        let new = again(&self.owner(), record, to, Flaw::None);
        *self.owner.lock().unwrap() = Arc::clone(&new);
        assert!(self.records.reconnect(source(1), Arc::new(Connected(new))));
    }
    fn questions(&self) -> Questions {
        Questions(self.asked.load(Ordering::SeqCst))
    }
    fn second_owner(&self) -> Option<Arc<dyn Records>> {
        let second = Owner::new(Flaw::None, &self.asked);
        let connected = Arc::new(Connected(second));
        assert!(self.records.reconnect(source(2), connected));
        Some(self.records())
    }
}
