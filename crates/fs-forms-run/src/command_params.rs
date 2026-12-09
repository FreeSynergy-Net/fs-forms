//! What the module says of its commands (`catalog/commands.json`): the parameters of a command (art, limits, choices, group, hint,
//! default, repeats, order), its title, what it does to the data (`access`), the command that takes it back (`revert`) and the
//! alternatives among the parameters (`one_of`). The ONE reader and the types are those of the contract (`fs_module`); the host holds no
//! copy of them and invents nothing: what the module does not say stays unsaid (no art = a text, no group, no limit).
//!
//! What the host concludes from a declaration is asked of it ([`CommandRisk`]).
//!
//! Pattern: Value Objects of the contract, read through the port `Records::command_decl`.

pub use fs_module::{Access, Choice, DeclaredCommand, Param, ParamKind};

/// Pattern: Adapter - what the host asks a command of the contract (`fs_module::DeclaredCommand`) about its danger.
pub(crate) trait CommandRisk {
    /// Whether it removes data (`access = delete`): its question is marked `danger`.
    fn destroys(&self) -> bool;

    /// Whether the declaration alone makes it ask before it runs: it destroys and the module cannot take it back (`revert`).
    fn asks_first(&self) -> bool;
}

impl CommandRisk for DeclaredCommand {
    fn destroys(&self) -> bool {
        self.access == Some(Access::Delete)
    }

    fn asks_first(&self) -> bool {
        self.destroys() && self.revert.is_none()
    }
}

/// Pattern: Adapter - what the host asks a parameter of the contract (`fs_module::Param`) about the record it edits.
pub(crate) trait StoredFact {
    /// The field of the record this parameter sets: what the module declares (`field`), else its own name.
    fn fact(&self) -> &str;
}

impl StoredFact for Param {
    fn fact(&self) -> &str {
        self.field.as_deref().unwrap_or(&self.name)
    }
}

/// A parameter with a name and "required" and nothing else declared (what a test or a module that says only that declares).
#[must_use]
pub fn param(name: &str, required: bool) -> Param {
    let mut p = Param::new(name);
    p.required = required;
    p
}

/// A command with its parameters and nothing else declared.
#[must_use]
pub fn declared(key: &str, params: Vec<Param>) -> DeclaredCommand {
    let mut c = DeclaredCommand::new(key, fs_module::CommandKind::default());
    c.params = params;
    c
}

/// The scope a parameter is bound to (`"context": "boards"` of `commands.json`, `fs_module::Param.context` since fs-interfaces 0.5.0),
/// taken 1:1 into `AskField.context`: the dialog then fills the field from the page scope and hides it (`CommandAsk::bind_scope`).
#[must_use]
pub(crate) fn context_of(param: &Param) -> Option<String> {
    param.context.clone()
}

#[cfg(test)]
mod context_tests {
    use super::{context_of, param};

    #[test]
    fn a_parameter_without_the_key_is_bound_to_nothing() {
        assert_eq!(context_of(&param("board", false)), None);
    }

    #[test]
    fn a_parameter_with_the_key_is_bound_to_that_scope() {
        let bound = param("board", false).with_context("boards");
        assert_eq!(context_of(&bound), Some("boards".to_owned()));
    }
}
