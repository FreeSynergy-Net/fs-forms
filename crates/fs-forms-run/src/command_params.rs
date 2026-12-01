//! What the module says of its commands (`catalog/commands.json`): the parameters of a command (art, limits, choices, group, hint,
//! default, repeats, order), its title, what it does to the data (`access`), the command that takes it back (`revert`) and the
//! alternatives among the parameters (`one_of`). The ONE reader and the types are those of the contract (`fs_module`); the host holds no
//! copy of them and invents nothing: what the module does not say stays unsaid (no art = a text, no group, no limit).
//!
//! Pattern: Value Objects of the contract, read through the port `Records::command_decl`.

pub use fs_module::{Access, Choice, DeclaredCommand, Param, ParamKind};

/// A parameter with a name and "required" and nothing else declared (what a test or a module that says only that declares).
#[must_use]
pub fn param(name: &str, required: bool) -> Param {
    Param {
        name: name.to_owned(),
        required,
        ..Param::default()
    }
}

/// A command with its parameters and nothing else declared.
#[must_use]
pub fn declared(key: &str, params: Vec<Param>) -> DeclaredCommand {
    DeclaredCommand {
        key: key.to_owned(),
        params,
        ..DeclaredCommand::default()
    }
}

/// The scope a parameter is bound to (`"context": "boards"` of `commands.json`, taken 1:1 into `AskField.context`; the dialog then fills
/// the field from the page scope and hides it, `CommandAsk::bind_scope`). `fs_module::Param` 0.4.x does not carry the key yet
/// (fs-interfaces 0.5.0, decision C3 02.12.2026), so nothing is bound until that version is pinned: then this reads `p.context.clone()`,
/// and it is the ONLY line to change. No second key beside `context`.
#[must_use]
pub(crate) fn context_of(_param: &Param) -> Option<String> {
    None
}

#[cfg(test)]
mod context_tests {
    use super::{context_of, param};

    #[test]
    fn a_parameter_without_the_key_is_bound_to_nothing() {
        // waits for fs-interfaces 0.5.0: with `Param.context` this test gets its twin with `Some("boards")`
        assert_eq!(context_of(&param("board", false)), None);
    }
}
