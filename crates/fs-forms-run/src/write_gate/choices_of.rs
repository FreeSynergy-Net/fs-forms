//! Where the options of ONE parameter come from, as the dialog is told: the module declares `source` (`{"form": "rows@1.0.0", "scope":
//! "lanes:column:{board}"}`, read by the contract's own reader into `fs_module::ParamSource`), the field of the dialog carries it as an
//! `AskSource` with the names the template needs, and the dialog turns the field into a choice while the source answers
//! ([`crate::choice_records::RecordChoices`] reads the rows). No parameter name and no kind of parameter is known here; a parameter
//! without `source` gives nothing and stays the field it was declared (free text, or its static choices).
//!
//! Pattern: Strategy – `ChoicesOf` is the one question "what are the options of this parameter?"; `Declared` answers from the module's
//! declaration. Another origin (a list of the host) is another object behind the same trait, no `match` over parameter kinds.

use fs_components_core::ask::AskSource;

use crate::command_params::Param;

/// The origin of the options of a parameter (`None` = the parameter has no source: nothing to add to its field).
pub(super) trait ChoicesOf {
    /// The source of the options of `param`.
    fn of(&self, param: &Param) -> Option<AskSource>;
}

/// The origin the module declares in `commands.json` (`source`).
pub(super) struct Declared;

impl ChoicesOf for Declared {
    fn of(&self, param: &Param) -> Option<AskSource> {
        let source = param.source.as_ref()?;
        Some(AskSource::new(&source.form, &source.scope, &source.vars()))
    }
}

#[cfg(test)]
mod tests {
    use super::{ChoicesOf, Declared};
    use crate::command_params::param;
    use fs_module::ParamSource;

    #[test]
    fn a_declared_source_becomes_the_source_of_the_field_with_the_names_it_needs() {
        let p = param("column", true)
            .with_source(ParamSource::new("rows@1.0.0", "lanes:column:{board}"));
        let s = Declared.of(&p).expect("a source");
        assert_eq!(
            (s.form.as_str(), s.scope.as_str(), s.needs.as_slice()),
            (
                "rows@1.0.0",
                "lanes:column:{board}",
                &["board".to_owned()][..]
            )
        );
    }

    #[test]
    fn a_parameter_without_source_has_none() {
        assert!(Declared.of(&param("title", true)).is_none());
    }
}
