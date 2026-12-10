//! The grip of ONE view: its own connection (the hold), its own seen revision and its own generation, over the shared read cache.
//! Reads go to the cache; writes go ONLY through the own connection and only when the view saw the latest revision.
//!
//! Pattern: Proxy (per view) – reads from the shared cache, writes through the own link with optimistic concurrency (`rev`); Observer –
//! the generation counts what the view's own `watch` told.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use fs_components_kanban::Answer;
use fs_interfaces::module::RevisionToken;
use fs_objects::UndoState;

use super::port::{ChangeSink, Link};
use super::shared::Shared;
use crate::changes::ChangeCounter;
use crate::clock::Clock;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::FormData;
use crate::records::{Records, SideItem};
use crate::repaint::Repaint;

/// What the own `watch` of a view does: read the cache again (once per revision) and count the generation of THIS view.
pub(super) struct GripSink {
    cache: Mutex<Weak<Shared>>,
    generation: ChangeCounter,
    /// Wakes the window of this view after the count (order: first count, then wake, see [`Repaint`]).
    repaint: Option<Arc<dyn Repaint>>,
}

impl GripSink {
    pub(super) fn with_repaint(repaint: Option<Arc<dyn Repaint>>) -> Self {
        Self {
            cache: Mutex::default(),
            generation: ChangeCounter::default(),
            repaint,
        }
    }

    pub(super) fn point_at(&self, shared: &Arc<Shared>) {
        *self.cache.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(shared);
    }

    pub(super) fn bump(&self) {
        self.generation.bump();
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation.get()
    }
}

impl ChangeSink for GripSink {
    fn changed(&self, rev: u64) {
        let shared = self
            .cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .upgrade();
        if let Some(s) = shared {
            s.observe(rev);
        }
        self.bump();
        if let Some(r) = &self.repaint {
            r.wake();
        }
    }
}

/// Everything one view holds; the `Records` it hands out is this object.
pub(super) struct Inner {
    pub(super) link: Arc<dyn Link>,
    pub(super) sink: Arc<GripSink>,
    pub(super) shared: Mutex<Arc<Shared>>,
    pub(super) seen: AtomicU64,
}

impl Inner {
    pub(super) fn shared(&self) -> Arc<Shared> {
        Arc::clone(&self.shared.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// A write on the own connection: refused with `conflict` when the module is ahead of what this view saw (the same rule as between
    /// two people); after an accepted write the view has seen its own change.
    fn write(&self, f: impl FnOnce(&dyn Records) -> Answer) -> Answer {
        let scope = self.shared().key().scope.clone();
        if self.seen.load(Ordering::SeqCst) < self.link.rev(scope.as_deref()) {
            return crate::records::refused("conflict");
        }
        let seen = self.seen.load(Ordering::SeqCst);
        let mut f = Some(f);
        let (answer, made) = self.link.write(scope.as_deref(), seen, &mut |w| {
            f.take()
                .map_or_else(|| crate::records::refused("conflict"), |f| f(w))
        });
        if let (Answer::Accepted, Some(rev)) = (&answer, made) {
            // exactly the revision of the own change, never what the module has now (a neighbour may have written since)
            self.seen.store(rev, Ordering::SeqCst);
        }
        answer
    }
}

impl Records for Inner {
    fn side(&self) -> Vec<SideItem> {
        self.shared().side()
    }
    /// What the view draws from: it has now seen the revision of this state.
    fn forms(&self) -> Arc<Vec<FormData>> {
        let shared = self.shared();
        self.seen.fetch_max(shared.rev(), Ordering::SeqCst);
        shared.forms()
    }
    // No `names_port`: names are asked on the person's own connection (rules 4 and 5 on `Names`), and `Link` has none yet.
    fn command_of(&self, at: FormAt<'_>, channel: &str) -> Option<String> {
        self.shared().command_of(at, channel)
    }
    fn can_channel(&self, at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.shared().can_channel(at, channel, record)
    }
    fn channel_of(&self, at: FormAt<'_>, command: &str) -> Option<String> {
        self.shared().channel_of(at, command)
    }
    fn command_decl(
        &self,
        source: SourceId,
        command: &str,
    ) -> Option<crate::command_params::DeclaredCommand> {
        self.shared().command_decl(source, command)
    }
    fn dialogs(&self, at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        self.shared().dialogs(at)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.shared().prefill(at, record, field)
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        self.shared().revision(at, record)
    }
    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (Answer, Option<String>) {
        let mut made = None;
        let answer = self.write(|w| {
            let (answer, id) = w.invoke_command_expecting(at, command, record, args, expect);
            made = id;
            answer
        });
        (answer, made)
    }
    fn naming_field(&self, at: FormAt<'_>) -> Option<String> {
        self.shared().naming_field(at)
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.shared().can_command(at, command, record)
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> Answer {
        self.write(|w| w.invoke_command(at, command, record, args))
    }
    fn invoke(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> Answer {
        self.write(|w| w.invoke(at, channel, record, values))
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (Answer, Option<String>) {
        let mut made = None;
        let answer = self.write(|w| {
            let (answer, id) = w.invoke_command_made(at, command, record, args);
            made = id;
            answer
        });
        (answer, made)
    }
    fn invoke_made(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> (Answer, Option<String>) {
        let mut made = None;
        let answer = self.write(|w| {
            let (answer, id) = w.invoke_made(at, channel, record, values);
            made = id;
            answer
        });
        (answer, made)
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.shared().clock()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.shared().module_words()
    }
    fn is_sample(&self) -> bool {
        self.shared().is_sample()
    }
    fn stale(&self) -> Option<String> {
        self.shared().stale()
    }
    fn unavailable(&self) -> Option<String> {
        self.shared().unavailable()
    }
    fn source_problems(&self) -> Vec<(u32, crate::view::Coded)> {
        self.shared().source_problems()
    }
    /// The depth of the history of the module (read through the cache, like everything that is read).
    fn history(&self) -> UndoState {
        self.shared().history()
    }
    /// One page of rows of a form for a scope is a read: it comes from the cache (the choices of a parameter with a `source`).
    fn page(
        &self,
        at: FormAt<'_>,
        scope: &str,
    ) -> Result<Option<Vec<crate::form_data::FormRow>>, crate::view::Coded> {
        self.shared().page(at, scope)
    }
    /// A step back or forward is a write: it goes through the own connection with the seen revision (a conflict is refused, never
    /// overwritten).
    fn step_back(&self, redo: bool) -> Answer {
        self.write(|w| w.step_back(redo))
    }
    /// The ONE counter of this view: what its own `watch` told (the same number as [`RecordGrip::generation`]).
    fn changed(&self) -> u64 {
        self.sink.generation()
    }
}
