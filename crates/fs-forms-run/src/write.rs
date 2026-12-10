//! The way of a gesture to the module (SW-4a): a gesture is a channel of the form (`move`), a record and values by channel name
//! (`column`, `order`); this module turns it into ONE call of the module: the key of its command, the arguments by the field
//! names of the module. The module answers, the host reads the form again. The host holds no program name and no field name: the
//! channels and what each command writes are in the form catalog (`forms.txt`, column `writes`), the binding of channel to command
//! key and to field is in the declaration of the module (`map`), what the person may do is in `may`.
//!
//! The rule for the arguments (one method, [`FormData::args_of`]): for every channel the command writes, the value of the gesture is taken;
//! without one, only when the gesture does not name the channel at all, the current value of the record (its context, e.g. `lane` = the lane stays);
//! a channel the gesture names with an EMPTY text is sent as an empty text (`lane`: the lane is taken away), a required one is missing; the
//! a named empty reference (a place without neighbour) is no value, and a place is never in the record; a channel that has neither is left out. A channel the
//! gesture must deliver (`!`) without a value ends the call BEFORE it is sent (`form-write-missing`): the module is never asked.
//!
//! Of these only what the command declares is sent ([`declared`]).
//!
//! A parameter the module binds to a choice of the page (`context`) is no channel of the form: [`bound`] adds it to the arguments.
//!
//! Pattern: Port (`Writer`: invoke and read again); the rules are methods of [`FormData`] (`form_rules.rs`), the free functions here
//! only delegate to them; a refusal is a code, never a panic.

use crate::form_at::SourceId;
use crate::form_data::{FormData, FormRow};
use crate::view::Coded;
use fs_interfaces::module::RevisionToken;

/// One call of a command of a module: what the port [`Writer`] sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    /// The source of the description the call is about ([`SourceId::UNSAID`] only where the data say none).
    pub source: SourceId,
    /// The form the gesture is on (`cards-in-columns`).
    pub form: String,
    /// The key of the command in the contract (`card.move`), as the module declares it in its `map`.
    pub command: String,
    /// The record the gesture is on; `None` for a command without one (create).
    pub record: Option<String>,
    /// The arguments: the field of the module (`column`, `index`) and the value as text, in the order of the form.
    pub args: Vec<(String, String)>,
    /// The revision of the record the reader saw (the pin of the dialog): sent as the `expect` of the call, the precondition the module
    /// checks (`form-source-conflict` when the record moved). `None` = the command wants none. The host never parses it.
    pub expect: Option<RevisionToken>,
}

/// The connection to the module that takes a call and gives the forms again. The host that connects the module (the starter)
/// implements it; this crate links no module client.
pub trait Writer: Send + Sync + std::fmt::Debug {
    /// Sends one call to the module.
    ///
    /// # Errors
    /// The code of the refusal or of the failure (`host-notice-invoke-refused`, `form-source-bad-arguments`, ...).
    fn invoke(&self, call: &Invocation) -> Result<(), Coded>;

    /// Pattern: Port, extended by a default method - like [`Writer::invoke`], and the id of the record the module says the call made
    /// or changed (`result` of `FormSource.invoke`). Default: sends with `invoke` and knows no id.
    ///
    /// # Errors
    /// As [`Writer::invoke`].
    fn invoke_made(&self, call: &Invocation) -> Result<Option<String>, Coded> {
        self.invoke(call).map(|()| None)
    }

    /// Reads all forms of the module again (after an accepted call).
    ///
    /// # Errors
    /// The code of the failure.
    fn reload(&self) -> Result<Vec<FormData>, Coded>;

    /// One page of the form `form` (`rows@1.0.0`) for `scope` (`FormSource.page`), read now, for the options of a parameter with a
    /// `source`. `Ok(None)` = not there yet. Default: this connection does not read pages (`form-source-unknown`).
    ///
    /// # Errors
    /// The code of the refusal or of the failure.
    fn page(&self, _form: &str, _scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        Err(Coded::new("form-source-unknown"))
    }
}

/// [`FormData::command_key`].
#[must_use]
pub fn command_key<'a>(data: &'a FormData, channel: &str) -> Option<&'a str> {
    data.command_key(channel)
}

/// [`FormData::args_of`].
///
/// # Errors
/// As [`FormData::args_of`].
pub fn args_of(
    data: &FormData,
    channel: &str,
    record: Option<&FormRow>,
    values: &[(String, String)],
) -> Result<Vec<(String, String)>, Coded> {
    data.args_of(channel, record, values)
}

/// [`FormData::naming_field`].
#[must_use]
pub fn naming_field(data: &FormData) -> Option<String> {
    data.naming_field()
}

/// [`FormData::allows`].
#[must_use]
pub fn allowed(data: &FormData, channel: &str, record: Option<&str>) -> bool {
    data.allows(channel, record)
}

/// [`FormData::allows_command`].
#[must_use]
pub fn allowed_command(data: &FormData, key: &str, record: Option<&str>, creates: bool) -> bool {
    data.allows_command(key, record, creates)
}

pub(crate) mod bound;
pub(crate) mod conflict;
pub(crate) mod declared;
mod form_rules;
pub(crate) mod log;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_call;
