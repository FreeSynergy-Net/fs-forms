//! What the chosen record supplies to a command, so the dialog does not ask it: the module says it itself in `one_of` (an inner list that
//! holds `record`, e.g. `[["id","record"]]`: the id OR the record of the call); with a record at hand, the other names of that list are
//! the record's and are neither a field of the dialog nor a missing value. No command, program or parameter name is known here. The
//! question before a destructive command is the one the module declares (`question`, a word id with the variable `$name`), with the line
//! that names the record filled in; where the records cannot name it, the host's own word (never a raw placeholder).
//!
//! Pattern: Tolerant Reader of the declaration (`one_of`) over the Port `Records` (`naming_field`, `prefill`); no new vocabulary.

use super::{CarriedValues, WriteGate};
use crate::command_params::{DeclaredCommand, Param};
use fs_components_words::Args;

impl WriteGate {
    /// The names of the parameters the record of the call supplies: empty without a record (a create has none, the dialog asks them).
    pub(super) fn supplied_by_record(
        command: Option<&DeclaredCommand>,
        record: Option<&str>,
    ) -> Vec<String> {
        let (Some(decl), Some(_)) = (command, record) else {
            return Vec::new();
        };
        decl.one_of
            .iter()
            .filter(|list| list.iter().any(|n| n == "record"))
            .flat_map(|list| list.iter().filter(|n| *n != "record").cloned())
            .collect()
    }

    /// The parameters the dialog of `command` asks for `record`: all the module declares except those the record supplies.
    pub(super) fn asked_params(&self, command: &str, record: Option<&str>) -> Vec<Param> {
        let decl = self.records.command_decl(self.source, command);
        let supplied = Self::supplied_by_record(decl.as_ref(), record);
        // a carried value is the record's too: the dialog never asks it
        let carried = CarriedValues::of(decl.as_ref());
        self.records
            .command_params(self.source, command)
            .into_iter()
            .filter(|p| !supplied.contains(&p.name) && !carried.hides(&p.name))
            .collect()
    }

    /// The question of the module, asked WITH the variable `$name` (a message of the module with a variable has no text without its value):
    /// the title of the record when the records can name it, else the same question without the title (empty quotes taken away). `None` =
    /// the module declares none or has no word for it (the caller then uses its own word); never a raw placeholder.
    pub(super) fn question_text(
        &self,
        decl: Option<&DeclaredCommand>,
        record: Option<&str>,
    ) -> Option<String> {
        let id = decl?.question.as_deref()?;
        let name = self
            .records
            .naming_field(self.at())
            .zip(record)
            .and_then(|(field, r)| {
                self.records
                    .prefill(self.at(), r, &field)
                    .into_iter()
                    .next()
            })
            .unwrap_or_default();
        let said = self
            .say
            .say_with(id, &Args::new().text("name", name.as_str()));
        // a raw placeholder is one the MESSAGE leaves open even with an empty title; a title that itself contains `{$` is only text
        let open = self
            .say
            .say_with(id, &Args::new().text("name", ""))
            .contains("{$");
        if said == id || open {
            return None;
        }
        Some(if name.is_empty() {
            without_empty_quotes(&said)
        } else {
            said
        })
    }
}

/// The question where the title was not there: the quotes around nothing go, the space they leave goes with them.
fn without_empty_quotes(said: &str) -> String {
    let mut out = said.to_owned();
    for pair in [
        "\u{201c}\u{201d}",
        "\u{201e}\u{201c}",
        "\u{201e}\u{201d}",
        "\"\"",
        "\u{ab}\u{bb}",
        "\u{bb}\u{ab}",
    ] {
        out = out.replace(pair, "");
    }
    out.replace("  ", " ").replace(" ?", "?").replace(" .", ".")
}
