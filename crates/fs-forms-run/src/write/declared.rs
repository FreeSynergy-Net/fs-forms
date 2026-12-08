//! What of a gesture reaches the command: only what the command declares. A module may bind a field of a form for DISPLAY only (it
//! colours or groups the records) while the command of the gesture takes no such parameter. Such a value is left out while the gesture
//! keeps it as the record has it; a gesture that would CHANGE it is refused as a whole (`form-write-undeclared{field}`), the module is
//! not asked and the view stays as it was: never a part of a gesture. A command that declares no parameters says nothing to go by.
//!
//! Pattern: Specification (one pure rule over the arguments of [`FormData::args_of`] and the declaration of the command).

use crate::command_params::Param;
use crate::form_data::{FormData, FormRow};
use crate::view::Coded;

/// `args` (field of the module and value, made by [`FormData::args_of`] for `channel`) without what the command does not declare.
///
/// # Errors
/// `form-write-undeclared{field}` when a value the command does not declare differs from the one of the record.
pub(crate) fn only(
    data: &FormData,
    channel: &str,
    record: Option<&FormRow>,
    args: Vec<(String, String)>,
    params: &[Param],
) -> Result<Vec<(String, String)>, Coded> {
    if params.is_empty() {
        return Ok(args);
    }
    let writes = data
        .definition()
        .and_then(|f| f.channel(channel))
        .and_then(|c| c.writes.as_ref());
    let mut out = Vec::new();
    for (field, value) in args {
        if params.iter().any(|p| p.name == field) {
            out.push((field, value));
            continue;
        }
        let kept = writes
            .into_iter()
            .flatten()
            .find(|w| data.bound_field(&w.channel) == Some(field.as_str()))
            .and_then(|w| record.and_then(|r| r.get(&w.channel)));
        if value != kept.unwrap_or_default() {
            return Err(Coded::new("form-write-undeclared").with("field", field));
        }
    }
    Ok(out)
}
