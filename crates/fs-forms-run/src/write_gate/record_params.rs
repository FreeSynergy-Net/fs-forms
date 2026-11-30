//! What the chosen record supplies to a command, so the dialog does not ask it: the module says it itself in `one_of` (an inner list that
//! holds `record`, e.g. `[["id","record"]]`: the id OR the record of the call); with a record at hand, the other names of that list are
//! the record's and are neither a field of the dialog nor a missing value. No command, program or parameter name is known here. The
//! question before a destructive command is the one the module declares (`question`, a word id with the variable `$name`), with the line
//! that names the record filled in; where the records cannot name it, the host's own word (never a raw placeholder).
//!
//! Pattern: Tolerant Reader of the declaration (`one_of`) over the Port `Records` (`naming_field`, `prefill`); no new vocabulary.

use super::WriteGate;
use crate::command_params::{DeclaredCommand, Param};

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
        let supplied =
            Self::supplied_by_record(self.records.command_decl(command).as_ref(), record);
        self.records
            .command_params(command)
            .into_iter()
            .filter(|p| !supplied.contains(&p.name))
            .collect()
    }

    /// The question of the module: without the variable `$name` as it is, with it the line that names the record filled in; `None` = the
    /// module declares none, its word is missing, or it needs the name and the records cannot give it (the caller then uses its own
    /// word, so no placeholder ever reaches the reader).
    pub(super) fn question_text(
        &self,
        decl: Option<&DeclaredCommand>,
        record: Option<&str>,
    ) -> Option<String> {
        let id = decl?.question.as_deref()?;
        let said = self.say.say(id);
        if said == id {
            return None;
        }
        if !said.contains("{$name}") {
            return Some(said);
        }
        let name = self
            .records
            .naming_field(&self.form)
            .zip(record)
            .and_then(|(field, r)| {
                self.records
                    .prefill(&self.form, r, &field)
                    .into_iter()
                    .next()
            })
            .filter(|n| !n.is_empty())?;
        Some(said.replace("{$name}", &name))
    }
}
