//! The checks before a call is sent (out of `fire.rs`, which was at the line limit): `require`, `one_of` and `bound_by_page`.
//!
//! Pattern: Strategy (the checks a command declares, run before the call) – same as `fire.rs`.

use super::{WriteGate, text_of};
use crate::command_params::StoredFact;
use fs_components_core::form_write::{WriteArg, WriteRefused};

impl WriteGate {
    /// Every required parameter of `command` has a value among `args` (`form-write-missing{field}`), and every name among `args` is a
    /// declared parameter (`form-write-unknown{field}`); with no parameters declared only the names the record supplies are refused.
    pub(super) fn require(
        &self,
        command: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        let params = self.records.command_params(self.source, command);
        let alternatives: Vec<String> = self
            .records
            .command_decl(self.source, command)
            .map(|d| d.one_of.concat())
            .unwrap_or_default();
        // with a record the record IS those parameters (`one_of`): a second, different id is refused, never sent
        let supplied = Self::supplied_by_record(
            self.records.command_decl(self.source, command).as_ref(),
            record,
        );
        // a command that declares no parameters has nothing to check by name, but what the record supplies is still never sent
        let declared = !params.is_empty();
        if let Some(extra) = args.iter().find(|a| {
            supplied.contains(&a.name) || (declared && !params.iter().any(|p| p.name == a.name))
        }) {
            let mut why = WriteRefused::new("form-write-unknown");
            why.params.push(("field".to_owned(), extra.name.clone()));
            return Err(why);
        }
        for p in params
            .iter()
            .filter(|p| p.required && !alternatives.contains(&p.name))
        {
            let sent = args.iter().find(|a| a.name == p.name);
            let given = match sent {
                // sent and empty: the field was cleared, a required field cannot be
                Some(a) => text_of(&a.value).is_some_and(|t| !t.is_empty()),
                // not sent: an edit sends only what changed, so the field stands as the record has it; a create has nothing
                None => {
                    record.is_some_and(|r| !self.records.prefill(self.at(), r, p.fact()).is_empty())
                }
            };
            if !given {
                let mut why = WriteRefused::new("form-write-missing");
                why.params.push(("field".to_owned(), p.name.clone()));
                return Err(why);
            }
        }
        Ok(())
    }

    /// A gesture without a record and without a dialog (a create) has a value for every parameter the module binds to a choice of the
    /// page (`context`): the page's choice is how it gets one, so without a choice the call is not made (`context-unbound{field}`).
    /// The same rule as for the button that is offered only while that choice exists (`create_ask::needs_of`).
    pub(super) fn bound_by_page(
        &self,
        command: &str,
        args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        let open = self
            .records
            .command_params(self.source, command)
            .into_iter()
            .filter(|p| crate::command_params::context_of(p).is_some())
            .find(|p| {
                !args
                    .iter()
                    .any(|a| a.name == p.name && text_of(&a.value).is_some_and(|t| !t.is_empty()))
            });
        match open {
            None => Ok(()),
            Some(p) => {
                let mut why = WriteRefused::new("context-unbound");
                why.params.push(("field".to_owned(), p.name));
                Err(why)
            }
        }
    }

    /// The alternatives the module declares (`one_of`, e.g. `[["record", "id"]]`): from each list at least one name must be given -- the
    /// call's own record counts for the name `record`, an argument with a value for its name; none of them is required one by one.
    /// Else `form-write-missing{field}` with the first name of the list.
    pub(super) fn one_of(
        &self,
        command: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        let Some(decl) = self.records.command_decl(self.source, command) else {
            return Ok(());
        };
        for list in &decl.one_of {
            let given = list.iter().any(|name| {
                (name == "record" && record.is_some())
                    || args.iter().any(|a| {
                        a.name == *name && text_of(&a.value).is_some_and(|t| !t.is_empty())
                    })
            });
            if !given {
                let mut why = WriteRefused::new("form-write-missing");
                why.params.push((
                    "field".to_owned(),
                    list.first().cloned().unwrap_or_default(),
                ));
                return Err(why);
            }
        }
        Ok(())
    }
}
