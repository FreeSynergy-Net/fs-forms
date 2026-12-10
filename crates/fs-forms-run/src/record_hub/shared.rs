//! The read cache behind the grips of one key: one object per (range, scope), the last state read from the module. It only reads: it
//! has no write path, and a change reaches it only through [`Shared::observe`], which a view's own `watch` calls.
//!
//! Pattern: Identity Map (read cache) – around a Decorator that exposes the reading half of the records and nothing else.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use fs_interfaces::module::RevisionToken;
use fs_objects::UndoState;

use super::RecordKey;
use crate::clock::Clock;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRow};
use crate::records::{Records, SideItem};
use crate::view::Coded;

/// The cache of one key, with the revision of the module it shows.
pub(super) struct Shared {
    key: RecordKey,
    cache: Arc<dyn Records>,
    rev: AtomicU64,
}

impl Shared {
    pub(super) fn new(key: RecordKey, cache: Arc<dyn Records>, rev: u64) -> Self {
        Self {
            key,
            cache,
            rev: AtomicU64::new(rev),
        }
    }

    pub(super) fn key(&self) -> &RecordKey {
        &self.key
    }

    pub(super) fn rev(&self) -> u64 {
        self.rev.load(Ordering::SeqCst)
    }

    /// The module says the record is at `rev` (told by a `watch`): read again, once per revision however many views were told. If
    /// reading fails the records say so themselves ([`Records::stale`]).
    pub(super) fn observe(&self, rev: u64) {
        if self.rev.fetch_max(rev, Ordering::SeqCst) < rev {
            let _ = self.cache.reread();
        }
    }
}

/// Reading only: every write method keeps the default of the trait ("cannot"), so nobody writes through the cache.
impl Records for Shared {
    fn side(&self) -> Vec<SideItem> {
        self.cache.side()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.cache.forms()
    }
    // No `names_port`: the cache is one per key for every person and connection, so it never answers names (rule 5 on `Names`).
    fn command_of(&self, at: FormAt<'_>, channel: &str) -> Option<String> {
        self.cache.command_of(at, channel)
    }
    fn can_channel(&self, at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.cache.can_channel(at, channel, record)
    }
    fn channel_of(&self, at: FormAt<'_>, command: &str) -> Option<String> {
        self.cache.channel_of(at, command)
    }
    fn command_decl(
        &self,
        source: SourceId,
        command: &str,
    ) -> Option<crate::command_params::DeclaredCommand> {
        self.cache.command_decl(source, command)
    }
    fn dialogs(&self, at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        self.cache.dialogs(at)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.cache.prefill(at, record, field)
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        self.cache.revision(at, record)
    }
    fn naming_field(&self, at: FormAt<'_>) -> Option<String> {
        self.cache.naming_field(at)
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.cache.can_command(at, command, record)
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.cache.clock()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.cache.module_words()
    }
    fn is_sample(&self) -> bool {
        self.cache.is_sample()
    }
    fn stale(&self) -> Option<String> {
        self.cache.stale()
    }
    fn unavailable(&self) -> Option<String> {
        self.cache.unavailable()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.cache.source_problems()
    }
    fn history(&self) -> UndoState {
        self.cache.history()
    }
    fn page(&self, at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.cache.page(at, scope)
    }
}
