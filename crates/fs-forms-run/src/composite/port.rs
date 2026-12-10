//! The port [`Records`] of the composite: routed by source, merged where the window asks about all of it. EVERY method of the port is
//! written here: one left to its default would lock the window for all modules (test `composite_records.rs`).
//!
//! Pattern: Composite (the operations of the component).

use std::sync::{Arc, PoisonError};

use fs_components_kanban::Answer;
use fs_interfaces::module::RevisionToken;
use fs_objects::UndoState;

use super::{CompositeRecords, read};
use crate::clock::{Clock, SystemClock};
use crate::command_params::{DeclaredCommand, Param};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRow};
use crate::module_words::ModuleWords;
use crate::names::Names;
use crate::records::{Records, SideItem, refused};
use crate::view::Coded;

/// The code of a question no part serves.
const NOBODY: &str = "form-source-unknown";
/// The code of a write whose part connected again before it could be sent.
const RECONNECTED: &str = "host-notice-data-reconnected";

impl CompositeRecords {
    /// A write routed to the part of `at`; `no` turns a refusal into the answer of the method.
    fn written<T>(
        &self,
        at: FormAt<'_>,
        no: impl Fn(Answer) -> T,
        write: impl FnOnce(&dyn Records) -> T,
    ) -> T {
        let Some(part) = self.of_form(at) else {
            return no(refused(NOBODY));
        };
        self.noted(&part, write)
            .unwrap_or_else(|| no(refused(RECONNECTED)))
    }
}

impl Records for CompositeRecords {
    fn side(&self) -> Vec<SideItem> {
        self.held().iter().flat_map(|h| h.records.side()).collect()
    }
    fn module_words(&self) -> Option<Arc<dyn ModuleWords>> {
        read::words(&self.held())
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::new(read::forms(&self.held()))
    }
    fn names_port(&self) -> Arc<dyn Names> {
        Arc::clone(&self.names) as _
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        read::problems(&self.held())
    }
    /// Only when NO part is there; one missing module is a problem of its sources, the window goes on.
    fn unavailable(&self) -> Option<String> {
        let said: Option<Vec<String>> = self
            .held()
            .iter()
            .map(|h| h.records.unavailable())
            .collect();
        said.and_then(|s| s.into_iter().next())
    }
    fn is_sample(&self) -> bool {
        self.held().iter().any(|h| h.records.is_sample())
    }
    /// The clock of the sample data when there are any (they say the moment they were made), else of the first part.
    fn clock(&self) -> Arc<dyn Clock> {
        let held = self.held();
        held.iter()
            .find(|h| h.records.is_sample())
            .or_else(|| held.first())
            .map_or_else(|| Arc::new(SystemClock) as _, |h| h.records.clock())
    }
    fn stale(&self) -> Option<String> {
        self.held().iter().find_map(|h| h.records.stale())
    }
    fn changed(&self) -> u64 {
        // both under one lock: a new connection moves them together
        let (base, held) = {
            let parts = self.parts.read().unwrap_or_else(PoisonError::into_inner);
            (parts.base, parts.held.clone())
        };
        held.iter()
            .fold(base, |sum, h| sum.wrapping_add(h.records.changed()))
    }
    /// Reads the parts whose counter moved since their last read; when none moved (the caller knows more), all of them. Every one
    /// is tried, the first failure is the answer.
    fn reread(&self) -> Result<(), Coded> {
        let held = self.held();
        let now: Vec<u64> = held.iter().map(|h| h.records.changed()).collect();
        let moved: Vec<bool> = held
            .iter()
            .zip(&now)
            .map(|(h, n)| h.read_at != Some(*n))
            .collect();
        let all = !moved.contains(&true);
        let mut out = Ok(());
        for ((h, n), moved) in held.iter().zip(now).zip(moved) {
            if all || moved {
                out = out.and(h.records.reread());
                let mut parts = self.parts.write().unwrap_or_else(PoisonError::into_inner);
                if let Some(kept) = parts.held.iter_mut().find(|k| k.id == h.id) {
                    kept.read_at = Some(n);
                }
            }
        }
        out
    }
    /// A choice of the page is for the window: every part is told; each knows which of its sources follow the scope.
    fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.chosen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(scope.to_owned(), chosen.map(str::to_owned));
        self.held()
            .iter()
            .fold(false, |any, h| h.records.rescope(scope, chosen) | any)
    }

    fn command_of(&self, at: FormAt<'_>, channel: &str) -> Option<String> {
        self.of_form(at)?.records.command_of(at, channel)
    }
    fn channel_of(&self, at: FormAt<'_>, command: &str) -> Option<String> {
        self.of_form(at)?.records.channel_of(at, command)
    }
    fn can_channel(&self, at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.of_form(at)
            .is_some_and(|h| h.records.can_channel(at, channel, record))
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.of_form(at)
            .is_some_and(|h| h.records.can_command(at, command, record))
    }
    fn naming_field(&self, at: FormAt<'_>) -> Option<String> {
        self.of_form(at)?.records.naming_field(at)
    }
    fn dialogs(&self, at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        self.of_form(at)?.records.dialogs(at)
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        self.of_form(at)?.records.revision(at, record)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.of_form(at)
            .map_or_else(Vec::new, |h| h.records.prefill(at, record, field))
    }
    fn page(&self, at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.of_form(at)
            .map_or_else(|| Err(Coded::new(NOBODY)), |h| h.records.page(at, scope))
    }
    fn command_decl(&self, source: SourceId, command: &str) -> Option<DeclaredCommand> {
        self.of_command(source, command)?
            .records
            .command_decl(source, command)
    }
    fn command_params(&self, source: SourceId, command: &str) -> Vec<Param> {
        self.of_command(source, command)
            .map_or_else(Vec::new, |h| h.records.command_params(source, command))
    }
    fn can_revert(&self, source: SourceId, command: &str) -> bool {
        self.of_command(source, command)
            .is_some_and(|h| h.records.can_revert(source, command))
    }

    fn invoke(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> Answer {
        self.written(at, |a| a, |r| r.invoke(at, channel, record, values))
    }
    fn invoke_made(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> (Answer, Option<String>) {
        self.written(
            at,
            |a| (a, None),
            |r| r.invoke_made(at, channel, record, values),
        )
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> Answer {
        self.written(at, |a| a, |r| r.invoke_command(at, command, record, args))
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (Answer, Option<String>) {
        self.written(
            at,
            |a| (a, None),
            |r| r.invoke_command_made(at, command, record, args),
        )
    }

    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (Answer, Option<String>) {
        self.written(
            at,
            |a| (a, None),
            |r| r.invoke_command_expecting(at, command, record, args, expect),
        )
    }

    fn history(&self) -> UndoState {
        self.history
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .state()
    }
    fn step_back(&self, redo: bool) -> Answer {
        self.step(redo)
    }
}
