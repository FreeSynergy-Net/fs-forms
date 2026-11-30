//! What the module says of the parameters of a command (`commands.json`, `fs_module::DeclaredCommand`): the names of the fields the
//! command takes and which of them must be given. The module is the one source of the fields of a command dialog; the host reads
//! them here and invents nothing: a field has no kind, no word and no group until the module says them (card to C3), so every field
//! of a dialog is a text with its name as label.
//!
//! Pattern: Value Object (one parameter of one command), read by the port `Records::command_params`.

/// One parameter of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandParam {
    /// The name of the parameter = the field of the module the value is written to; it goes back unchanged in the call.
    pub name: String,
    /// The command refuses a call without it.
    pub required: bool,
}

impl CommandParam {
    /// A parameter.
    #[must_use]
    pub fn new(name: &str, required: bool) -> Self {
        Self {
            name: name.to_owned(),
            required,
        }
    }
}
