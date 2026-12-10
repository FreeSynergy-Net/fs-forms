//! The write side of the board for the components. A GESTURE of a view (`fire`: `drop`, `menu`, `quick-add`, `activate`, named as the
//! command slots of the contract) is allowed only when the DESCRIPTION has an `[[action]]` at this place for it, and goes the way
//! gesture, action, command ([`fire`]): no channel name is known to the host, and card moves and new cards have NO channel way any
//! more (the board says `drop` and `quick-add` by `fire`; G8). Only the three dialogs on a column (`can`, `send`: column create,
//! rename, limit) still go by channel until G8b; they too need an action AT THIS PLACE and records that bind a command. Every other
//! control stays locked and says so.
//!
//! The host knows no layout of a component: what a gesture carries is the `args` of the slot in the catalog.
//!
//! Pattern: Adapter (`FormWrite` over `Records`), gated by the actions of the description; one gate per PLACE.

use std::sync::Arc;

use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, WriteValue,
};

use crate::after_write::AfterWrite;
use crate::form_at::{FormAt, SourceId};
use crate::records::Records;
use crate::view::ActionView;

mod carry;
mod choices_of;
mod expectation;
mod field_kind;
mod field_rules;
mod fire;
mod fire_check;
mod menu;
mod open_dialogs;
mod record_params;

pub use expectation::{Expectation, MISSING_EXPECTATION, Pin};
pub use menu::ask_refused;
pub use open_dialogs::{DialogKey, OpenDialogs};

/// The gate of one place of a form over the records.
pub(crate) struct WriteGate {
    pub records: Arc<dyn Records>,
    pub actions: Arc<Vec<ActionView>>,
    pub form: String,
    /// The source the questions of this gate are about: of the place (a gesture on its records) or of the action (a command of the page).
    pub source: SourceId,
    /// The block of the place (its command slots tell which arguments a gesture carries).
    pub block: String,
    /// The element id of the place: an `[[action]]` binds a gesture of THIS place with `at`.
    pub place: String,
    /// Fired after an accepted write (the menu "Edit" follows the new depth of the history).
    pub after: AfterWrite,
    /// The words of the module and of the host by id (the title of a command, a group, a hint, a choice): the dialog shows sentences, the
    /// declaration gives word ids. An id nobody says comes back as itself.
    pub say: Arc<dyn crate::module_words::SayWith>,
}

/// A `say` that answers every id with itself (a gate without words: tests, a host that has none).
#[cfg(test)]
#[must_use]
pub(crate) fn identity_say() -> Arc<dyn crate::module_words::SayWith> {
    Arc::new(|id: &str| id.to_owned())
}

impl WriteGate {
    /// The address of the form of this gate.
    fn at(&self) -> FormAt<'_> {
        FormAt::new(self.source, &self.form)
    }

    /// The command the module binds to the channel (the key of the contract, `card.move`); none = not bound.
    fn bound(&self, channel: &str) -> Option<String> {
        self.records.command_of(self.at(), channel)
    }

    /// Whether the description connects the channel to a button of the page (the dialogs on a column). The gestures of a place never
    /// come here: they go by `fire`.
    fn described(&self, channel: &str) -> bool {
        self.actions
            .iter()
            .any(|a| a.trigger == "button" && a.command == channel)
    }
}

/// The text of a value as the module takes it (a whole number without a point).
///
/// `Clear` (the field has no value any more) is an empty text here (the lane of a card taken away). `WriteValue` is non-exhaustive: a
/// kind of value this host does not know is `None` and the caller refuses the call (`form-write-unsupported-value{field}`), a value is
/// never dropped silently.
fn text_of(value: &WriteValue) -> Option<String> {
    Some(match value {
        WriteValue::Text(t) | WriteValue::Time(t) => t.clone(),
        WriteValue::Number(n) if n.fract() == 0.0 => format!("{n:.0}"),
        WriteValue::Number(n) => n.to_string(),
        WriteValue::Flag(f) => f.to_string(),
        WriteValue::Clear => String::new(),
        _ => return None,
    })
}

/// The values of a gesture or a dialog as `(name, text)`; a value of an unknown kind refuses the whole call.
fn texts_of(args: &[WriteArg]) -> Result<Vec<(String, String)>, WriteRefused> {
    args.iter()
        .map(|a| {
            text_of(&a.value)
                .map(|t| (a.name.clone(), t))
                .ok_or_else(|| {
                    let mut why = WriteRefused::new("form-write-unsupported-value");
                    why.params.push(("field".to_owned(), a.name.clone()));
                    why
                })
        })
        .collect()
}

impl FormWrite for WriteGate {
    fn can(&self, channel: &str, record: Option<&str>) -> bool {
        if !self.described(channel) {
            return false;
        }
        // records that bind no command for the channel leave it locked
        self.bound(channel).is_some() && self.records.can_channel(self.at(), channel, record)
    }

    fn send(
        &self,
        channel: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        // the gate decides on its own: a caller that did not ask `can` first still gets `locked`
        if !self.can(channel, record) {
            return Err(WriteRefused::new("locked"));
        }
        let values = texts_of(args)?;
        let (answer, made) = self
            .records
            .invoke_made(self.at(), channel, record, &values);
        self.answer(answer)?;
        Ok(fire::done(made, record))
    }

    fn may_fire(&self, gesture: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        self.may_gesture(gesture, record)
    }

    fn menu_lines(&self, record: Option<&str>) -> Vec<fs_components_core::menu::MenuLine> {
        self.lines(record)
    }

    /// The names of ALL lines of the menu, the locked ones too (a locked line is drawn locked and says why, it is never left out): the
    /// lock is in [`FormWrite::menu_lines`], which is what a menu opens with; this name list is the older port and carries no lock.
    fn menu_entries(&self, record: Option<&str>) -> Vec<String> {
        self.lines(record).into_iter().map(|l| l.entry).collect()
    }

    fn ask_of(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<Option<fs_components_core::ask::CommandAsk>, WriteRefused> {
        self.question(gesture, record)
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.gesture(gesture, record, args)
    }
}

#[cfg(test)]
mod answered_tests;
#[cfg(test)]
mod ask;
#[cfg(test)]
mod ask_word_tests;
#[cfg(test)]
mod board_ask_tests;
#[cfg(test)]
mod board_create_wired_tests;
#[cfg(test)]
mod clear_tests;
#[cfg(test)]
mod context_color_tests;
#[cfg(test)]
mod contract_access_tests;
#[cfg(test)]
mod contract_kind_tests;
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod contract_title_tests;
#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod event_ask_tests;
#[cfg(test)]
mod expect_more_tests;
#[cfg(test)]
mod expect_support;
#[cfg(test)]
mod expect_tests;
#[cfg(test)]
mod field_refusal_tests;
#[cfg(test)]
mod fire_confirm_tests;
#[cfg(test)]
mod fire_menu_tests;
#[cfg(test)]
mod fire_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod param_source_tests;
#[cfg(test)]
mod params_check_tests;
#[cfg(test)]
mod record_params_tests;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod soll_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unbound_tests;
