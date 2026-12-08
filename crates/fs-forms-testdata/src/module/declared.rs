//! What the `writes` column of a form says about its commands: the one place that reads it, and the module's [`Declaration`] made
//! from it.
//!
//! Pattern: Interpreter of the declaration (no `match` on a command name: the shape of `writes` decides) + Value object.

use fs_interfaces::forms::{Art, Channel, Form};
use fs_interfaces::module::{CommandFacts, Declaration};

use crate::project::{Table, data_channels};

/// How a command runs, read from its declaration.
#[derive(Debug, PartialEq, Eq)]
pub enum Shape {
    /// No `writes` column: the declaration does not say what it writes.
    Unknown,
    /// An empty `writes` column (`open` and `remove` look the same): nothing to write.
    Nothing,
    /// It writes these channels and makes a record: they cover every required data channel of the form.
    Creates(Vec<(String, bool)>),
    /// It writes these channels of an existing record.
    Changes(Vec<(String, bool)>),
}

/// The command channel `name` of a form.
#[must_use]
pub fn command<'a>(form: &'a Form, name: &str) -> Option<&'a Channel> {
    form.channel(name)
        .filter(|c| c.arts.first() == Some(&Art::Command))
}

/// The shape of a command channel.
#[must_use]
pub fn shape(form: &Form, channel: &Channel) -> Shape {
    match channel.writes.as_deref() {
        None => Shape::Unknown,
        Some([]) => Shape::Nothing,
        Some(list) => {
            let writes: Vec<(String, bool)> = list
                .iter()
                .map(|w| (w.channel.clone(), w.required))
                .collect();
            let needed: Vec<&str> = data_channels(form)
                .into_iter()
                .filter(|n| form.channel(n).is_some_and(|c| c.required))
                .collect();
            let covers =
                !needed.is_empty() && needed.iter().all(|n| writes.iter().any(|w| w.0 == *n));
            if covers {
                Shape::Creates(writes)
            } else {
                Shape::Changes(writes)
            }
        }
    }
}

/// The commands a person may be offered on a record (`changes`) or on the set (`creates`): only those that have an effect here.
#[must_use]
pub fn offered(form: &Form) -> (Vec<String>, Vec<String>) {
    let (mut on_record, mut on_set) = (Vec::new(), Vec::new());
    for c in form
        .channels
        .iter()
        .filter(|c| c.arts.first() == Some(&Art::Command))
    {
        match shape(form, c) {
            Shape::Changes(_) => on_record.push(c.name.clone()),
            Shape::Creates(_) => on_set.push(c.name.clone()),
            Shape::Unknown | Shape::Nothing => {}
        }
    }
    (on_record, on_set)
}

/// What the module declares (`ModuleRead::declared`): EVERY command channel of its forms, also one without an effect here, so that
/// its refusal stays the module's `unsupported` and not the wrapper's `unknown-command`. A key that two forms have is declared
/// once, by the first table. No command is for people only (a form does not say that) and none is a read word.
///
/// # Panics
/// Never: the keys are unique here, and kind and activity are not empty.
#[must_use]
pub fn declaration(tables: &[Table]) -> Declaration {
    let mut facts: Vec<CommandFacts> = Vec::new();
    for table in tables {
        for channel in &table.form.channels {
            if channel.arts.first() != Some(&Art::Command)
                || facts.iter().any(|f| f.key == channel.name)
            {
                continue;
            }
            let activity = match shape(&table.form, channel) {
                Shape::Creates(_) => "Create",
                Shape::Changes(_) => "Update",
                // The form does not say what happens: the AS2 base type.
                Shape::Unknown | Shape::Nothing => "Activity",
            };
            // A set without a data type names its form instead.
            let kind = if table.kind.is_empty() {
                &table.key
            } else {
                &table.kind
            };
            facts.push(CommandFacts::new(&channel.name, kind, activity));
        }
    }
    Declaration::of(facts).expect("unique keys with a kind and an activity")
}
