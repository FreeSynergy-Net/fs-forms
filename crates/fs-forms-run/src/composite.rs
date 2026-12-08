//! ONE [`crate::Records`] for a window whose description names more than one module: one part per module, every question routed by
//! the number of the source it is about. The window, its gates and its mounted components hold only this object, so a part can
//! connect again ([`CompositeRecords::reconnect`]) and nothing is mounted anew.
//!
//! The one rule: nothing is joined here. A part speaks only for its own sources; two parts never answer one question.
//!
//! Pattern: Composite (`CompositeRecords` is a `Records` over `Records`), the map source to part inside it, with a Null Object
//! (`RecordsPart::failed`) for a module that is not there.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use crate::form_at::{FormAt, SourceId};
use crate::records::Records;
use crate::view::Coded;

mod failed;
mod history;
mod names;
mod port;
mod read;

/// The records of one module and the sources of the description it serves.
#[derive(Clone)]
pub struct RecordsPart {
    sources: Vec<SourceId>,
    records: Arc<dyn Records>,
}

impl RecordsPart {
    /// `records` serve exactly the sources `sources` (the numbers of the layout).
    #[must_use]
    pub fn new(sources: impl IntoIterator<Item = SourceId>, records: Arc<dyn Records>) -> Self {
        Self {
            sources: sources.into_iter().collect(),
            records,
        }
    }

    /// A module that could not be connected: every source of it has the problem `why`, nothing can be read or written there.
    #[must_use]
    pub fn failed(sources: impl IntoIterator<Item = SourceId>, why: Coded) -> Self {
        let sources: Vec<SourceId> = sources.into_iter().collect();
        let records = Arc::new(failed::Failed::new(sources.clone(), why));
        Self { sources, records }
    }
}

/// A part as the composite keeps it.
#[derive(Clone)]
struct Held {
    /// New for every connection: an entry of the history belongs to the connection that made it.
    id: u64,
    sources: Vec<SourceId>,
    records: Arc<dyn Records>,
    /// The change counter of the part at its last read; `None` = connected again, not read through the composite yet.
    read_at: Option<u64>,
}

impl Held {
    fn serves(&self, source: SourceId) -> bool {
        self.sources.contains(&source)
    }
}

struct Parts {
    held: Vec<Held>,
    next: u64,
    /// What keeps [`Records::changed`] growing across a new connection (whose own counter starts again).
    base: u64,
}

fn snapshot(parts: &RwLock<Parts>) -> Vec<Held> {
    parts
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .held
        .clone()
}

/// The records of a window over several modules. See the module words.
pub struct CompositeRecords {
    parts: Arc<RwLock<Parts>>,
    /// One per window: what it holds of names dies with the window.
    names: Arc<names::NameRouter>,
    /// One write or step at a time, so the order of the history is the order of the writes.
    writing: Mutex<()>,
    history: Mutex<history::Stacks>,
    /// The last choice of every page scope, told to a part that connects again.
    chosen: Mutex<BTreeMap<String, Option<String>>>,
}

impl std::fmt::Debug for CompositeRecords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sources: Vec<Vec<u32>> = self
            .held()
            .iter()
            .map(|h| h.sources.iter().map(|s| s.number()).collect())
            .collect();
        f.debug_struct("CompositeRecords")
            .field("sources", &sources)
            .finish_non_exhaustive()
    }
}

impl CompositeRecords {
    /// The window over `parts`, in the order given.
    ///
    /// # Errors
    /// `host-notice-source-twice` (with `source`) when two parts claim one source, or a part claims the unsaid one.
    pub fn new(parts: Vec<RecordsPart>) -> Result<Self, Coded> {
        let mut seen = Vec::new();
        for source in parts.iter().flat_map(|p| &p.sources) {
            if *source == SourceId::UNSAID || seen.contains(source) {
                return Err(Coded::new("host-notice-source-twice")
                    .with("source", source.number().to_string()));
            }
            seen.push(*source);
        }
        let held: Vec<Held> = (0..)
            .zip(parts)
            .map(|(id, p)| Held {
                id,
                read_at: Some(p.records.changed()),
                sources: p.sources,
                records: p.records,
            })
            .collect();
        let next = held.last().map_or(0, |h| h.id + 1);
        let parts = Arc::new(RwLock::new(Parts {
            held,
            next,
            base: 0,
        }));
        Ok(Self {
            names: Arc::new(names::NameRouter::new(Arc::clone(&parts))),
            parts,
            writing: Mutex::default(),
            history: Mutex::default(),
            chosen: Mutex::default(),
        })
    }

    /// The part that serves `source` connected again as `records`: it takes the same sources, the choices of the page are told to
    /// it, and the steps the old connection had are gone from the history (their way back went with it). The change counter grows,
    /// so a window that is woken draws its mounted components again with the new data. `false` = no part serves `source`.
    pub fn reconnect(&self, source: SourceId, records: Arc<dyn Records>) -> bool {
        // told before it is in place, so no window sees it unscoped
        let chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.held().iter().any(|h| h.serves(source)) {
            return false;
        }
        for (scope, iri) in chosen.iter() {
            records.rescope(scope, iri.as_deref());
        }
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut parts = self.parts.write().unwrap_or_else(PoisonError::into_inner);
        let id = parts.next;
        let Some(held) = parts.held.iter_mut().find(|h| h.serves(source)) else {
            return false;
        };
        let (old, gone) = (held.records.changed(), held.id);
        held.id = id;
        held.records = records;
        held.read_at = None;
        parts.next += 1;
        parts.base = parts.base.wrapping_add(old).wrapping_add(1);
        drop(parts);
        self.history
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .forget(gone);
        true
    }

    /// The parts as they stand now; no lock is held while a part is asked.
    fn held(&self) -> Vec<Held> {
        snapshot(&self.parts)
    }

    /// The part of a said source. An unsaid one is answered only while exactly one part fits `offers`: never "the first wins".
    fn route(&self, source: SourceId, offers: impl Fn(&dyn Records) -> bool) -> Option<Held> {
        let mut held = self.held();
        if source != SourceId::UNSAID {
            return held.into_iter().find(|h| h.serves(source));
        }
        if held.len() > 1 {
            held.retain(|h| offers(&*h.records));
        }
        (held.len() == 1).then(|| held.remove(0))
    }

    fn of_form(&self, at: FormAt<'_>) -> Option<Held> {
        self.route(at.source, |r| {
            r.forms().iter().any(|d| d.declared.form.name == at.form)
        })
    }

    fn of_command(&self, source: SourceId, command: &str) -> Option<Held> {
        self.route(source, |r| {
            r.command_decl(SourceId::UNSAID, command).is_some()
        })
    }
}
