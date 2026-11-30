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
