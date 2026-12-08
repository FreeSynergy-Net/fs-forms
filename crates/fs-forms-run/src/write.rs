//! The way of a gesture to the module (SW-4a): a gesture is a channel of the form (`move`), a record and values by channel name
//! (`column`, `order`); this module turns it into ONE call of the module: the key of its command, the arguments by the field
//! names of the module. The module answers, the host reads the form again. The host holds no program name and no field name: the
//! channels and what each command writes are in the form catalog (`forms.txt`, column `writes`), the binding of channel to command
//! key and to field is in the declaration of the module (`map`), what the person may do is in `may`.
//!
//! The rule for the arguments (one function, [`args_of`]): for every channel the command writes, the value of the gesture is taken;
//! without one, only when the gesture does not name the channel at all, the current value of the record (its context, e.g. `lane` = the lane stays);
//! a channel the gesture names with an EMPTY text is sent as an empty text (`lane`: the lane is taken away), a required one is missing; the
//! a named empty reference (a place without neighbour) is no value, and a place is never in the record; a channel that has neither is left out. A channel the
//! gesture must deliver (`!`) without a value ends the call BEFORE it is sent (`form-write-missing`): the module is never asked.
//!
//! Of these only what the command declares is sent ([`declared`]).
//!
//! A parameter the module binds to a choice of the page (`context`) is no channel of the form: [`bound`] adds it to the arguments.
//!
//! Pattern: Port (`Writer`: invoke and read again) + pure functions (the rule); a refusal is a code, never a panic.

use fs_interfaces::forms::{Art, Form, catalog};

use crate::form_at::SourceId;
use crate::form_data::{FormData, FormRow};
use crate::view::Coded;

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

/// The form the module declares, in the catalog: the same name and the same `major.minor` (the highest patch). Two versions of one
/// form are in the catalog (`1.0.0` and `1.1.0`); the one the module keeps decides what a command writes.
pub(crate) fn definition(data: &FormData) -> Option<&'static Form> {
    let (name, major, minor) = (
        &data.declared.form.name,
        u64::from(data.declared.form.major),
        u64::from(data.declared.form.minor),
    );
    catalog()
        .iter()
        .filter(|f| f.name == *name && f.version.major == major && f.version.minor == minor)
        .max_by_key(|f| f.version.patch)
}

/// The field of the module a channel is bound to (first entry of its `map`), `None` = not bound.
fn bound<'a>(data: &'a FormData, channel: &str) -> Option<&'a str> {
    data.declared
        .map
        .iter()
        .find(|(c, _)| c == channel)
        .and_then(|(_, f)| f.first())
        .map(String::as_str)
}

/// The field of the module the channel `channel` is bound to, `None` = not bound.
pub(crate) fn field_of<'a>(data: &'a FormData, channel: &str) -> Option<&'a str> {
    bound(data, channel)
}

/// The key of the command a channel of the form is bound to (`move` -> `card.move`), only for a channel of art `command`.
#[must_use]
pub fn command_key<'a>(data: &'a FormData, channel: &str) -> Option<&'a str> {
    let ch = definition(data)?.channel(channel)?;
    ch.arts.contains(&Art::Command).then_some(())?;
    bound(data, channel)
}

/// Whether the command of `channel` writes at least one channel of the form (the column `writes` of the catalog).
pub(crate) fn writes(data: &FormData, channel: &str) -> bool {
    definition(data)
        .and_then(|f| f.channel(channel))
        .and_then(|c| c.writes.as_ref())
        .is_some_and(|w| !w.is_empty())
}

/// The arguments of the call of `channel` for the gesture `values` (channel name and text), by the rule in the head of this module.
///
/// # Errors
/// `form-write-missing{channel}` when a channel the gesture must deliver has no value; `form-write-unmapped{channel}` when a
/// channel to be written is not bound to a field of the module (the call is then not possible at all).
pub fn args_of(
    data: &FormData,
    channel: &str,
    record: Option<&FormRow>,
    values: &[(String, String)],
) -> Result<Vec<(String, String)>, Coded> {
    let writes = definition(data)
        .and_then(|f| f.channel(channel))
        .and_then(|c| c.writes.as_ref())
        .ok_or_else(|| Coded::new("form-write-unmapped").with("channel", channel))?;
    let mut out = Vec::new();
    for w in writes {
        // a channel the gesture names is the gesture's alone: its text goes as it is, an EMPTY text of a text channel too (`lane`: the lane is taken away);
        // only a channel it never names (the board sends no `after` at the top, no `lane` for a move by key) takes the context of the record.
        // A required channel without text is no value.
        let value = match values.iter().find(|(c, _)| *c == w.channel) {
            Some((_, v)) => Some(v.as_str())
                .filter(|v| !v.is_empty() || (!w.required && takes_empty(data, &w.channel))),
            None => record.and_then(|r| r.get(&w.channel)),
        };
        let Some(value) = value else {
            if w.required {
                return Err(Coded::new("form-write-missing").with("channel", w.channel.clone()));
            }
            continue;
        };
        let field = bound(data, &w.channel)
            .ok_or_else(|| Coded::new("form-write-unmapped").with("channel", w.channel.clone()))?;
        out.push((field.to_owned(), value.to_owned()));
    }
    Ok(out)
}

/// Whether an empty text is a value of the channel: a channel of art text takes it (`lane`: the lane is taken away); an empty reference
/// is no reference (a place `after`/`before` without a neighbour).
fn takes_empty(data: &FormData, channel: &str) -> bool {
    definition(data)
        .and_then(|f| f.channel(channel))
        .is_some_and(|c| c.arts == [Art::Text])
}

/// The field of the module that names a record of the form: the LAST required channel of art text (`label` of rows, tiles and the
/// single record, `title` of the cards; the ones before it only place the record), by the `map` of the module. `None` = the form has
/// none, or the module maps none.
#[must_use]
pub fn naming_field(data: &FormData) -> Option<String> {
    let form = definition(data)?;
    let channel = form
        .channels
        .iter()
        .rfind(|c| c.required && c.arts == [Art::Text])?;
    bound(data, &channel.name).map(str::to_owned)
}

/// Whether the call of `channel` on `record` may be tried now, by the conditions of the schnitt: (ii) the channel is a command of
/// the form and bound to a key by the module, (iii) the key is in the command set of the module, (iv) the module says the person
/// may (`may` of the record, or of the page for a call without a record). Condition (i), that the description has an `[[action]]`
/// with this key, is asked by the caller that knows the description. A missing statement is `false`.
///
/// Without a record the page says (create); a command that acts on a record (move) is "may be tried" when ONE record allows it:
/// the question of the whole board (review v3-sw2) is answered so, the exact answer is asked per record when the gesture has one.
#[must_use]
pub fn allowed(data: &FormData, channel: &str, record: Option<&str>) -> bool {
    command_key(data, channel)
        .is_some_and(|key| allowed_command(data, key, record, channel == "create"))
}

/// The same question for a command KEY without a channel (a gesture slot without arguments: `activate`, `menu`): the key is in the
/// command set of the module and the module says the person may, on the record (or on the page for no record; `creates` = a call that
/// only the page may open, a row's `may` never does).
#[must_use]
pub fn allowed_command(data: &FormData, key: &str, record: Option<&str>, creates: bool) -> bool {
    if !data.commands.iter().any(|c| c == key) {
        return false;
    }
    let says = |may: &[String]| may.iter().any(|m| m == key);
    match record {
        Some(r) => data
            .rows
            .iter()
            .find(|row| row.key == r)
            .is_some_and(|row| says(&row.may)),
        None => says(&data.may) || (!creates && data.rows.iter().any(|row| says(&row.may))),
    }
}

pub(crate) mod bound;
pub(crate) mod declared;
pub(crate) mod log;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_call;
