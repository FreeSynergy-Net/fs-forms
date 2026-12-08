//! A fake owner of the type `Person` for the tests of `Names`: it answers each id one question late, can be broken in one
//! chosen way (so every row of the kit is seen to bite), and a stage over it alone and over the composite.
//!
//! Pattern: Fake (test double).
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_forms_run::{Candidates, Coded, Names, NamesSample, Records, Referred, SideItem, Sought};
use fs_interfaces::module::{Candidate, CandidatePage, Named, RecordId, Rest, TargetType};

/// The one thing a broken owner (or stage) does wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flaw {
    #[default]
    None,
    OwnsEverything,
    DropsAnAnswer,
    ForEverPending,
    CountsArrivals,
    NamesNobody,
    Sorts,
    TellsUnknown,
    TellsHidden,
    IdAsName,
    AnswersForeign,
    NoCandidates,
    IgnoresLimit,
    RenamesSilently,
    KeepsOldName,
    KeepsAcrossConnections,
    GuessesBetweenTwo,
}

pub fn id(word: &str) -> RecordId {
    RecordId::parse(word).expect("an id")
}

pub fn kind(word: &str) -> TargetType {
    TargetType::parse(word).expect("a type")
}

pub fn sample() -> NamesSample {
    NamesSample {
        owned: kind("Person"),
        foreign: kind("Boat"),
        known: vec![id("urn:ann"), id("urn:bo")],
        hidden: id("urn:secret"),
        unknown: id("urn:never"),
        crowded: Sought::new("", NonZeroU32::MIN),
        polls: NonZeroU32::new(5).expect("not zero"),
    }
}

/// One connection of the owner.
#[derive(Default)]
pub struct Owner {
    pub flaw: Flaw,
    names: Mutex<BTreeMap<String, Named>>,
    waited: Mutex<BTreeSet<String>>,
    pub counter: AtomicU64,
    /// Questions that arrived, over all owners of a test.
    pub asked: Arc<AtomicUsize>,
    /// The ids of the last question for names.
    pub last: Mutex<Vec<String>>,
}

impl Owner {
    pub fn new(flaw: Flaw, asked: &Arc<AtomicUsize>) -> Arc<Self> {
        let owner = Self {
            flaw,
            asked: Arc::clone(asked),
            ..Self::default()
        };
        owner.call("urn:ann", Named::shown("Ann"));
        owner.call("urn:bo", Named::shown("Bo"));
        Arc::new(owner)
    }

    pub fn call(&self, id: &str, to: Named) {
        self.names.lock().unwrap().insert(id.to_owned(), to);
    }

    fn one(&self, record: &RecordId) -> Referred {
        let word = record.as_str();
        let late = self.waited.lock().unwrap().insert(word.to_owned());
        if late || self.flaw == Flaw::ForEverPending {
            if self.flaw == Flaw::CountsArrivals {
                self.counter.fetch_add(1, Ordering::SeqCst);
            }
            return Referred::Pending;
        }
        let named = self.names.lock().unwrap().get(word).cloned();
        Referred::Answer(match (self.flaw, named) {
            (Flaw::NamesNobody, _) => Named::NotShown,
            (Flaw::IdAsName, Some(_)) => Named::shown(word),
            (Flaw::TellsUnknown, None) => Named::Gone,
            (Flaw::TellsHidden, None) if word == "urn:secret" => Named::Gone,
            (_, named) => named.unwrap_or(Named::NotShown),
        })
    }

    fn mine(&self, target: &TargetType) -> bool {
        target.as_str() == "Person" || self.flaw == Flaw::OwnsEverything
    }
}

/// The port over one connection.
pub struct Port(pub Arc<Owner>);

impl Names for Port {
    fn owns(&self, target: &TargetType) -> bool {
        self.0.mine(target)
    }

    fn names(&self, target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        let owner = &self.0;
        if !owner.mine(target) && owner.flaw != Flaw::AnswersForeign {
            return vec![Referred::NoOwner; ids.len()];
        }
        owner.asked.fetch_add(1, Ordering::SeqCst);
        *owner.last.lock().unwrap() = ids.iter().map(|i| i.as_str().to_owned()).collect();
        let mut out: Vec<Referred> = ids.iter().map(|i| owner.one(i)).collect();
        if owner.flaw == Flaw::DropsAnAnswer {
            out.pop();
        }
        if owner.flaw == Flaw::Sorts {
            let mut sorted = ids.to_vec();
            sorted.sort_by(|a, b| a.as_str().cmp(b.as_str()));
            out = sorted.iter().map(|i| owner.one(i)).collect();
        }
        out
    }

    fn candidates(&self, target: &TargetType, sought: &Sought) -> Result<Candidates, Coded> {
        let owner = &self.0;
        if !owner.mine(target) && owner.flaw != Flaw::AnswersForeign {
            return Err(Coded::new("ref-no-owner"));
        }
        owner.asked.fetch_add(1, Ordering::SeqCst);
        if owner.flaw == Flaw::NoCandidates {
            return Ok(Candidates::Pending);
        }
        let most = if owner.flaw == Flaw::IgnoresLimit {
            usize::MAX
        } else {
            sought.limit().get() as usize
        };
        let items = owner
            .names
            .lock()
            .unwrap()
            .iter()
            .filter_map(|(i, n)| Candidate::new(id(i), n.clone()))
            .take(most)
            .collect();
        Ok(Candidates::Found(CandidatePage::new(items, Rest::More)))
    }
}

impl Records for Owner {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn changed(&self) -> u64 {
        self.counter.load(Ordering::SeqCst)
    }
}

/// The records of one connection: what a module hands out.
pub struct Connected(pub Arc<Owner>);

impl Records for Connected {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn names_port(&self) -> Arc<dyn Names> {
        Arc::new(Port(Arc::clone(&self.0)))
    }
    fn changed(&self) -> u64 {
        self.0.changed()
    }
}

/// The connection that replaces `old`: same names but `id`, the same counter value.
fn again(old: &Owner, record: &RecordId, to: Named, flaw: Flaw) -> Arc<Owner> {
    let new = Owner::new(flaw, &old.asked);
    new.counter.store(old.changed(), Ordering::SeqCst);
    new.call(record.as_str(), to);
    new
}

fn rename(owner: &Owner, record: &RecordId, to: Named) {
    if owner.flaw != Flaw::KeepsOldName {
        owner.call(record.as_str(), to);
    }
    if owner.flaw != Flaw::RenamesSilently {
        owner.counter.fetch_add(1, Ordering::SeqCst);
    }
}

mod stages;
#[allow(unused_imports)] // each test binary uses its part
pub use stages::{Alone, Window, source};
