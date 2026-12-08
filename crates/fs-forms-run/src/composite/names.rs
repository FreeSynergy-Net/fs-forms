//! The names port of the composite: a question about a type goes to the ONE part that owns it, and what that owner answered is
//! held for this window, for exactly its connection and as long as its change counter stays (rule 5 of [`Names`]).
//!
//! Pattern: Registry (target type to owning part) + Proxy (the held answers stand in for the owner).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use fs_interfaces::module::{Named, RecordId, TargetType};

use super::{Held, Parts, snapshot};
use crate::names::{Candidates, Names, Referred, Sought};
use crate::view::Coded;

/// What one connection of one owner answered, at one value of its change counter.
#[derive(Default)]
struct Kept {
    at: u64,
    names: HashMap<(TargetType, RecordId), Named>,
}

/// The part that owns a type, with its port.
struct Owner {
    part: Held,
    port: Arc<dyn Names>,
}

/// Pattern: Registry + Proxy - the names of a window over several modules. It lives as long as the window.
pub(super) struct NameRouter {
    parts: Arc<RwLock<Parts>>,
    /// By the id of the connection (`Held::id`), so a new connection finds nothing.
    kept: Mutex<HashMap<u64, Kept>>,
}

impl NameRouter {
    pub(super) fn new(parts: Arc<RwLock<Parts>>) -> Self {
        Self {
            parts,
            kept: Mutex::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, HashMap<u64, Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The one owner among `held`, else what is said instead: nobody, or two (nothing is guessed, neither is asked).
    fn owner(held: &[Held], target: &TargetType) -> Result<Owner, Referred> {
        let mut owners = held.iter().filter_map(|part| {
            let port = part.records.names_port();
            port.owns(target).then(|| Owner {
                part: part.clone(),
                port,
            })
        });
        match (owners.next(), owners.next()) {
            (Some(owner), None) => Ok(owner),
            (None, _) => Err(Referred::NoOwner),
            (Some(_), Some(_)) => Err(Referred::OwnerTwice),
        }
    }
}

impl Names for NameRouter {
    /// Also when two parts own it: the answer is then [`Referred::OwnerTwice`], not "no owner".
    fn owns(&self, target: &TargetType) -> bool {
        snapshot(&self.parts)
            .iter()
            .any(|h| h.records.names_port().owns(target))
    }

    fn names(&self, target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        let held = snapshot(&self.parts);
        let owner = match Self::owner(&held, target) {
            Ok(owner) => owner,
            Err(said) => return vec![said; ids.len()],
        };
        // read before the owner is asked: a change during the question makes the answer old
        let at = owner.part.records.changed();
        let known: Vec<Option<Referred>> = {
            let mut all = self.kept();
            all.retain(|id, _| held.iter().any(|h| h.id == *id));
            let kept = all.entry(owner.part.id).or_default();
            if kept.at != at {
                kept.names.clear();
                kept.at = at;
            }
            ids.iter()
                .map(|id| {
                    let key = (target.clone(), id.clone());
                    kept.names.get(&key).cloned().map(Referred::Answer)
                })
                .collect()
        };
        let missing: Vec<RecordId> = ids
            .iter()
            .zip(&known)
            .filter(|(_, k)| k.is_none())
            .map(|(id, _)| id.clone())
            .collect();
        let mut answered = Vec::new();
        if !missing.is_empty() {
            // no lock is held while the owner is asked
            answered = owner.port.names(target, &missing);
            if answered.len() != missing.len() {
                // answers that cannot be matched to their ids are not shown
                answered = vec![Referred::Unreachable; missing.len()];
            }
            if let Some(kept) = self.kept().get_mut(&owner.part.id)
                && kept.at == at
            {
                for (id, answer) in missing.iter().zip(&answered) {
                    if let Referred::Answer(named) = answer {
                        kept.names
                            .insert((target.clone(), id.clone()), named.clone());
                    }
                }
            }
        }
        let mut answered = answered.into_iter();
        known
            .into_iter()
            .filter_map(|k| k.or_else(|| answered.next()))
            .collect()
    }

    /// Never held: asked of the owner every time.
    fn candidates(&self, target: &TargetType, sought: &Sought) -> Result<Candidates, Coded> {
        match Self::owner(&snapshot(&self.parts), target) {
            Ok(owner) => owner.port.candidates(target, sought),
            Err(said) => Err(said.code().unwrap_or_else(|| Coded::new("ref-no-owner"))),
        }
    }
}
