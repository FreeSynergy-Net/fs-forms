//! The records a block draws: a port the host asks, so no block holds data of its own. A connected module gives
//! [`crate::FormRecords`] (rows by channel); without one the implementation is [`NoRecords`] (nothing: the blocks stay empty and say so).
//! Sample data for pictures and development (`--sample-data`) comes from the host (`Sources::connect_sample`), never from this crate.
//!
//! The port also says which gestures the records take: a channel the module binds to a command ([`Records::command_of`]) is allowed
//! by [`Records::can_channel`] and carried out by [`Records::invoke`]; what is not said is locked.
//!
//! Pattern: Port (`Records`) with a null object and a fixture.
//!
//! History: `history`, `step_back` and `changed` default to "none" (locked), like `can`; `changed` is a counter ([`crate::ChangeCounter`]) a window compares ([`crate::ChangeWatch`]) to read again.

use std::sync::Arc;

use fs_components_core::ask::CommandAsk;
use fs_components_core::form_write::WriteRefused;
use fs_components_kanban::Answer;

use crate::records_refusal::unsupported;
pub use crate::records_refusal::{field_of, refused, refused_field};
use fs_interfaces::module::RevisionToken;
use fs_objects::UndoState;

use crate::clock::{Clock, SystemClock};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::FormData;
use crate::view::Coded;

/// One entry of a side list (a project, a label).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideItem {
    /// The key given back on selection.
    pub key: String,
    /// What is shown.
    pub label: String,
}

/// What the blocks of the host draw their records from, and which changes they take.
pub trait Records: Send + Sync {
    /// The entries of a side list.
    fn side(&self) -> Vec<SideItem>;
    /// The words the connected module brings (its `catalog/texts/`); `None` = it brings none. `ctx.say` asks them after the words of
    /// the host, so a head such as `person.emails` is a sentence, not the field name.
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        None
    }
    /// Who says what a referred record of another type is called, and which may be chosen. Default: nobody ([`crate::NoNames`]).
    /// A module's records give their own; records over several modules give the router over their parts.
    /// A `Records` that wraps another one DELEGATES this method ([`crate::delegate_gestures`] does): the default would silently
    /// turn every name behind the wrapper into "no owner".
    /// Exception: the hub ([`crate::RecordHub`]). Its shared cache serves every person and connection of a key, and the own
    /// connection of a view ([`crate::Link`]) brings no names port yet, so cache and grips keep the default.
    fn names_port(&self) -> Arc<dyn crate::names::Names> {
        Arc::new(crate::names::NoNames)
    }
    /// The forms the connected module offers, with the rows by channel (the blocks tree and table draw from these). Read again
    /// after an accepted call, so a block takes the answer once per drawing, never keeps it.
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::default()
    }
    /// The key of the command the channel `channel` of the form `at` is bound to by the module (`move` is `card.move`); `None`
    /// = not bound. The description's `[[action]]` names a command by this key.
    fn command_of(&self, _at: FormAt<'_>, _channel: &str) -> Option<String> {
        None
    }
    /// The channel of the form `at` the module binds the command key `command` to (`card.move` is `move`): the way BACK of
    /// [`Records::command_of`], the one a gesture with arguments takes (the arguments are named as the channels). `None` = no channel of
    /// the form that writes something is bound to it. No fixed channel name anywhere in the host.
    fn channel_of(&self, _at: FormAt<'_>, _command: &str) -> Option<String> {
        None
    }
    /// Whether the channel `channel` of the form `at` may be used now on `record` (`None` = without a record, or on any: see
    /// [`crate::write::allowed`]). Default `false`: what is not said is locked.
    fn can_channel(&self, _at: FormAt<'_>, _channel: &str, _record: Option<&str>) -> bool {
        false
    }
    /// A gesture on the channel `channel` of the form `at`, `values` by channel name (what the gesture carries: `column`, `order`);
    /// the arguments are made by the rule of [`crate::write::args_of`], the module is asked, and after an accepted call the form is
    /// read again.
    fn invoke(
        &self,
        _at: FormAt<'_>,
        _channel: &str,
        _record: Option<&str>,
        _values: &[(String, String)],
    ) -> Answer {
        unsupported()
    }
    /// [`Records::invoke`], and the id of the record the module says the call made or changed. Default: no id.
    fn invoke_made(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> (Answer, Option<String>) {
        (self.invoke(at, channel, record, values), None)
    }
    /// May the command `command` (a key of the contract) be called now on `record`, with no channel and no arguments (a gesture slot
    /// without `args`: `activate`, `menu`)? The module's command set and the `may` of the record decide. Default `false`.
    fn can_command(&self, _at: FormAt<'_>, _command: &str, _record: Option<&str>) -> bool {
        false
    }
    /// The call of the command `command` with the record (none = a command of the page: create) and `args` as the module names them
    /// (all text); after an accepted call the form is read again.
    fn invoke_command(
        &self,
        _at: FormAt<'_>,
        _command: &str,
        _record: Option<&str>,
        _args: &[(String, String)],
    ) -> Answer {
        unsupported()
    }
    /// [`Records::invoke_command`], and the id of the record the module says the call made or changed. Default: no id.
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (Answer, Option<String>) {
        (self.invoke_command(at, command, record, args), None)
    }
    /// [`Records::invoke_command_made`] with the precondition `expect`: the revision of the record the reader saw (`Invocation.expect` of
    /// the contract). The module takes the write only when the record is still at it (`form-source-conflict` otherwise).
    ///
    /// Default: REFUSES (`unsupported`) and sends nothing. A port that does not carry the precondition must never fall back to
    /// [`Records::invoke_command_made`]: that would drop the expectation silently and lose the compare-and-set. Every port that sends a
    /// call to a module implements this one.
    ///
    /// Pattern: Port, extended by a default method that fails closed (Null Object that refuses, not one that does the old thing).
    fn invoke_command_expecting(
        &self,
        _at: FormAt<'_>,
        _command: &str,
        _record: Option<&str>,
        _args: &[(String, String)],
        _expect: Option<&RevisionToken>,
    ) -> (Answer, Option<String>) {
        (unsupported(), None)
    }
    /// The revision the record `record` of the form `at` has in the read the host holds (`RecordView.revision` of the contract): the same
    /// read the shown values come from. `None` = the module says none for this record. Opaque: never parsed here.
    fn revision(&self, _at: FormAt<'_>, _record: &str) -> Option<RevisionToken> {
        None
    }
    /// The declaration of the command `command` (`commands.json`: title, parameters, access, revert, `one_of`); `None` = the records know
    /// none. Everything the host asks of a command below comes from here (one source).
    fn command_decl(
        &self,
        _source: SourceId,
        _command: &str,
    ) -> Option<crate::command_params::DeclaredCommand> {
        None
    }
    /// The parameters of the command `command` as the module declares them, in order; empty = it declares none: a command without
    /// parameters asks nothing.
    fn command_params(&self, source: SourceId, command: &str) -> Vec<crate::command_params::Param> {
        self.command_decl(source, command)
            .map(|c| c.params)
            .unwrap_or_default()
    }
    /// Whether the module can take the command `command` back (`revert` of its declaration): such a command runs at once and the window
    /// offers "Undo" afterwards, instead of asking first. Default `false`: what is not said asks.
    fn can_revert(&self, source: SourceId, command: &str) -> bool {
        self.command_decl(source, command)
            .is_some_and(|c| c.revert.is_some())
    }
    /// The last word of the records on a question before a command about `record`, as built from the declaration (a list that has to
    /// stay closed, a field the record answers itself); a refusal means the command cannot be asked. Default: as it is.
    ///
    /// # Errors
    /// Why there is no question.
    fn asked(
        &self,
        _at: FormAt<'_>,
        _record: Option<&str>,
        ask: CommandAsk,
    ) -> Result<CommandAsk, WriteRefused> {
        Ok(ask)
    }
    /// The dialogs of these records that are open, with the pin each holds (the revision of the record the reader saw, `Pin`): `None` = these
    /// records keep none (then the revision is read at the moment of sending). Default: none.
    fn dialogs(&self, _at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        None
    }
    /// The values the record `record` of the form `at` has now in the module field `field` (the one a parameter of that name
    /// writes), to fill a dialog that edits it; empty = none.
    fn prefill(&self, _at: FormAt<'_>, _record: &str, _field: &str) -> Vec<String> {
        Vec::new()
    }
    /// The reader chose the record `chosen` (`None` = cleared) in the page scope `scope`: read the sources with `scope=selected-list`
    /// again for it (`Want::scoped`). Return `true` when they were read again (the window then counts the change and draws again),
    /// `false` when nothing was read (the default: records that keep no such source). The host calls it on the thread that chose,
    /// from the listener of [`crate::HostScope::rescope_on_change`]; keep it short.
    ///
    /// Pattern: Observer (the records are told of the choice) with a Null Object default (`false` = nothing to read again).
    fn rescope(&self, _scope: &str, _chosen: Option<&str>) -> bool {
        false
    }
    /// One page of the form `at` (`rows@1.0.0`, as the module names it) for `scope` (`lanes:column:<board>`): the rows by channel, read
    /// from the module NOW, for the options of a parameter with a `source` (the columns of the chosen board). `Ok(None)` = not there yet
    /// (the dialog asks again at its next draw, the interface thread never waits); an error leaves the field as declared (free text).
    /// Default: no module to ask (`form-source-unknown`).
    ///
    /// # Errors
    /// The code of the refusal or of the failure of the module.
    fn page(&self, _at: FormAt<'_>, _scope: &str) -> Result<Option<Vec<crate::FormRow>>, Coded> {
        Err(Coded::new("form-source-unknown"))
    }
    /// The field of the module that names a record of the form `at`, as the one thing a person types to make a new one (the last
    /// required text channel of the form, mapped by the module): `None` = the form has none or the module maps none.
    fn naming_field(&self, _at: FormAt<'_>) -> Option<String> {
        None
    }
    /// How many undo and redo steps the person has on these records. Default: none (what is not said is locked, like
    /// [`Records::can`]); the window then keeps its undo and redo controls locked.
    fn history(&self) -> UndoState {
        UndoState::default()
    }
    /// One step back (`redo = false`) or forward again (`redo = true`) in that history (only called when [`Records::history`]
    /// shows a step). A conflict (someone else changed the record meanwhile) is a refusal with its code, never an overwrite.
    fn step_back(&self, _redo: bool) -> Answer {
        unsupported()
    }
    /// The change counter: grows whenever the records changed behind the window's back. A window that sees it grow reads the
    /// records again ([`crate::ChangeWatch`]). Default `0` = never changes by itself.
    fn changed(&self) -> u64 {
        0
    }
    /// Read the state of the module again. Called when the `watch` of the module says the record changed (by WHOMEVER, also by the own
    /// window: a view learns of a change only through its own `watch`, never from its own write). Default: nothing to read (records that keep no state).
    ///
    /// Pattern: Observer – a change anywhere means "read again, count the generation".
    ///
    /// # Errors
    /// The code of the failed read (`host-notice-data-reload`); [`Records::stale`] then says the board shows the old state.
    fn reread(&self) -> Result<(), Coded> {
        Ok(())
    }
    /// The clock of this data: what "now" is for a view of them. Default: the system clock (a connected module). Sample data say the
    /// moment they were made (`FixedClock`); the window reads the time only through this port ([`crate::Clock`]).
    fn clock(&self) -> Arc<dyn Clock> {
        Arc::new(SystemClock)
    }
    /// Whether these records are made-up sample data: the window then says so (it never shows invented records as real ones).
    fn is_sample(&self) -> bool {
        false
    }
    /// The code (`host-notice-data-reload`) when the module accepted a call but reading it again failed: the module HAS written and the
    /// board still shows the old state. `None` = nothing stale.
    fn stale(&self) -> Option<String> {
        None
    }
    /// The sources of the description the host could not read, as `(number, code)` (numbers count from 1). Default: none. The window
    /// goes on; what depends on such a source (the heads of lanes) says so, never silently.
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        Vec::new()
    }
    /// The sentence that says why the data source the description names is not there (the window shows it as a problem in its
    /// status line); `None` when the records are what they claim to be.
    fn unavailable(&self) -> Option<String> {
        None
    }
}

/// No provider is connected: nothing to draw.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoRecords;

impl Records for NoRecords {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
}

/// The data source of the description could not be reached: nothing to draw, and the window says why (never silently empty).
#[derive(Clone, Debug)]
pub struct Unavailable(pub String);

impl Records for Unavailable {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn unavailable(&self) -> Option<String> {
        Some(self.0.clone())
    }
}
