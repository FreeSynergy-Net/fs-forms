//! What the reader chose on a page, kept by the host: the port `PageScope` of `fs-components-form` (a `select` reports the choice,
//! the host keeps and distributes it). One [`HostScope`] per page: two pages choose independently. The host does three things with it:
//! it gives the choice to every `select` of the page (`draw::mount`), it is the supplier of the host word `selected-list` (a source
//! with that scope reads the record chosen in the scope of the `select`: [`crate::feed::Want::scoped`]), and it wakes the window when
//! a choice changed so the sources are read again ([`HostScope::wake_on_change`]; first count, then wake, as in `repaint`), and it sets the menu
//! lines again at every choice ([`HostScope::menus_on_change`]).
//!
//! It also binds the `context-bound` parameters of a command: [`ScopedWrite`] fills them from the choice in a dialog (and hides the
//! field) and in a gesture that runs without one (the quick entry of a board).
//!
//! Subscriptions: `PageScope::listen` returns a `Subscription` (RAII guard, drop signs the listener off). The host's own guards are
//! HELD in the scope (`subscriptions`) and dropped with it or with [`HostScope::close`]; a view keeps the guard of its own listener.
//! After `close` no listener fires any more (flag), whoever still holds a guard. Nothing here depends on how `MountedSelect::refresh` takes its locks
//! (card B2b: refresh calls the scope under a held lock): the listeners of this host never call back into
//! a view: the one of `wake_on_change` only counts and wakes. The one of `menus_on_change` does more: it runs the hook of the window
//! synchronously on the thread that chose (the UI thread), which sets ALL menu lines again, so every choice costs one query to the
//! module per menu line (`can_command`, `may_fire`, `ask_of`). The choice itself is read through `chosen` outside of any lock of this file.
//!
//! A choice also tells the records ([`HostScope::rescope_on_change`], port [`Records::rescope`]): they read the `selected-list` sources again.
//!
//! Pattern: Observer (Port `PageScope`) with a Decorator (`ScopedWrite` over `FormWrite`); the memory is the `MemoryScope` of the port.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::ask::CommandAsk;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::page_scope::{MemoryScope, PageScope, ScopeListener, Subscription};

use crate::changes::ChangeCounter;
use crate::records::Records;
use crate::repaint::Repaint;

/// The choices of one page, and the subscriptions the host holds on them.
#[derive(Default)]
pub struct HostScope {
    choices: MemoryScope,
    /// Set by [`HostScope::close`]: every listener (the host's and the ones a view put in through `listen`) looks here first and says
    /// nothing once the page is torn down, even while a view still holds its guard.
    closed: Arc<AtomicBool>,
    /// The guards of the listeners the HOST put in (`subscribe`): dropped with the scope or by [`HostScope::close`] (drop signs off).
    subscriptions: Mutex<Vec<Subscription>>,
    /// How often a choice made the records read their `selected-list` sources again ([`HostScope::rescope_on_change`]).
    rescopes: ChangeCounter,
    /// A record a create made that no `select` has taken yet ([`crate::made`]).
    pub(crate) pending: crate::made::Pending,
}

impl std::fmt::Debug for HostScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HostScope").finish_non_exhaustive()
    }
}

impl HostScope {
    /// A page without a choice.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    /// A page of a window: a choice wakes the window (it is built again, the `select` and the sources behind `selected-list` are
    /// drawn with the new choice; reading them again from the module is [`crate::Want::scoped`] at the host that connected them).
    #[must_use]
    pub fn for_page() -> Arc<Self> {
        let scope = Self::new();
        scope.subscribe(Arc::new(|_scope, _iri| crate::repaint::BlincRepaint.wake()));
        scope
    }

    /// Subscribe `listener` and HOLD the guard the port gives back (dropped by [`HostScope::close`] or with the scope).
    pub fn subscribe(&self, listener: ScopeListener) {
        let held = self.listen(listener);
        self.subscriptions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(held);
    }

    /// Whenever a choice changes: count it (`counter`), then wake the window (`repaint`). Count first, wake second.
    pub fn wake_on_change(&self, counter: ChangeCounter, repaint: Arc<dyn Repaint>) {
        self.subscribe(Arc::new(move |_scope, _iri| {
            counter.bump();
            repaint.wake();
        }));
    }

    /// Whenever a choice changes: run the hook of the window (`after`), which sets the lines of its menus again. A line of a selection
    /// (`on = "selected"`) opens and locks with the choice this way ([`crate::menu_run`]).
    pub fn menus_on_change(&self, after: crate::after_write::AfterWrite) {
        self.subscribe(Arc::new(move |_scope, _iri| after.fire()));
    }

    /// Whenever a choice changes: tell the records ([`Records::rescope`], they read the sources with `scope=selected-list` again for
    /// the choice, `None` = cleared). When they did, count it (`rescopes`), THEN wake the window (`repaint`): first count, then wake.
    pub fn rescope_on_change(&self, records: Arc<dyn Records>, repaint: Arc<dyn Repaint>) {
        let counter = self.rescopes.clone();
        self.subscribe(Arc::new(move |scope, iri| {
            if records.rescope(scope, iri) {
                counter.bump();
                repaint.wake();
            }
        }));
    }

    /// How many choices made the records read their `selected-list` sources again.
    #[must_use]
    pub fn rescopes(&self) -> u64 {
        self.rescopes.get()
    }

    /// Let go of every subscription (the page is torn down).
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.subscriptions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// How many subscriptions the host holds now.
    #[must_use]
    pub fn subscriptions(&self) -> usize {
        self.subscriptions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// The host word `selected-list`: the IRI chosen in `scope`, or `""` while nothing is chosen (the source then reads everything).
    #[must_use]
    pub fn selected_list(&self, scope: &str) -> String {
        self.choices.chosen(scope).unwrap_or_default()
    }
}

impl PageScope for HostScope {
    fn chosen(&self, scope: &str) -> Option<String> {
        self.choices.chosen(scope)
    }

    fn choose(&self, scope: &str, iri: Option<&str>) {
        self.choices.choose(scope, iri);
    }

    fn listen(&self, listener: ScopeListener) -> Subscription {
        let closed = Arc::clone(&self.closed);
        self.choices.listen(Arc::new(move |scope, iri| {
            if !closed.load(Ordering::SeqCst) {
                listener(scope, iri);
            }
        }))
    }
}

/// The scope the MENU BAR of a window asks: the scope of the page that is shown now (every page has its own, so the bar must not keep
/// a scope of its own that nobody chooses in). `Ctrl+N` with `task.create` binds the `board` the reader chose on the page in front.
///
/// Pattern: Proxy (a `PageScope` that stands for the scope of the active page) – deviation: the target is chosen at every call.
pub(crate) struct ActiveScope {
    pages: Vec<(String, Arc<HostScope>)>,
    active: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    fallback: Arc<HostScope>,
}

impl ActiveScope {
    /// `pages` = (screen id, scope of that page); `active` = the id of the screen shown now.
    pub(crate) fn new(
        pages: Vec<(String, Arc<HostScope>)>,
        active: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new(Self {
            pages,
            active,
            fallback: HostScope::new(),
        })
    }

    pub(crate) fn now(&self) -> &Arc<HostScope> {
        let id = (self.active)();
        self.pages
            .iter()
            .find(|(p, _)| Some(p) == id.as_ref())
            .or_else(|| self.pages.first())
            .map_or(&self.fallback, |(_, s)| s)
    }
}

impl std::fmt::Debug for ActiveScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActiveScope").finish_non_exhaustive()
    }
}

impl PageScope for ActiveScope {
    fn chosen(&self, scope: &str) -> Option<String> {
        self.now().chosen(scope)
    }

    fn choose(&self, scope: &str, iri: Option<&str>) {
        self.now().choose(scope, iri);
    }

    fn listen(&self, listener: ScopeListener) -> Subscription {
        self.now().listen(listener)
    }
}

/// The write port of a place with the `context-bound` parameters filled from the page scope: in its questions (`ask_of`) and in a
/// gesture without a record and without a dialog (`fire`: a create). It changes nothing else.
///
/// Pattern: Decorator (`FormWrite` over `FormWrite`; the question is bound after the inner port built it).
pub(crate) struct ScopedWrite {
    pub inner: Arc<dyn FormWrite>,
    pub scope: Arc<dyn PageScope>,
}

impl ScopedWrite {
    /// `args` of a gesture plus every parameter of its question that the page's choice answers and the component did not give. What
    /// cannot be bound is left out: the inner port refuses it (`context-unbound`).
    fn with_choice(&self, gesture: Gesture<'_>, args: &[WriteArg]) -> Vec<WriteArg> {
        let mut out = args.to_vec();
        // no question (nothing declared) or a refusal of the gesture itself: nothing to add, the inner port says what is wrong
        let Ok(Some(ask)) = self.ask_of(gesture, None) else {
            return out;
        };
        for field in ask.fields() {
            let bound = field.context.is_some() && field.hidden;
            if let Some(value) = field.values.first()
                && bound
                && !args.iter().any(|a| a.name == field.name)
            {
                out.push(WriteArg {
                    name: field.name.clone(),
                    value: value.clone(),
                });
            }
        }
        out
    }
}

impl FormWrite for ScopedWrite {
    fn can(&self, channel: &str, record: Option<&str>) -> bool {
        self.inner.can(channel, record)
    }

    fn send(
        &self,
        channel: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.inner.send(channel, record, args)
    }

    fn may_fire(&self, gesture: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        self.inner.may_fire(gesture, record)
    }

    fn menu_entries(&self, record: Option<&str>) -> Vec<String> {
        self.inner.menu_entries(record)
    }

    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.inner.menu_lines(record)
    }

    fn ask_of(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        let mut ask = self.inner.ask_of(gesture, record)?;
        if let Some(ask) = ask.as_mut() {
            ask.bind_scope(&*self.scope);
        }
        Ok(ask)
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        // a dialog already carries its bound fields; a gesture on a record is about that record, not about the page's choice
        if gesture.answered || record.is_some() {
            return self.inner.fire(gesture, record, args);
        }
        self.inner
            .fire(gesture, record, &self.with_choice(gesture, args))
    }
}

#[cfg(test)]
pub(crate) mod rescope_tests;
#[cfg(test)]
mod tests;
