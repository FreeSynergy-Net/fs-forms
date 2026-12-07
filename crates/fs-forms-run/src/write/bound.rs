//! The arguments of a channel call that are no channel of the form: a parameter the module binds to a choice of the page (`context`
//! of `commands.json`) comes with the values of the gesture under its own name and goes to the module under that name.
//!
//! Pattern: pure function (next to the rule of [`super::args_of`], which knows channels only).

use crate::command_params::Param;

/// `args` (by the fields of the module) plus the context-bound parameters among `values` that the channels did not already write.
pub(crate) fn with_context(
    mut args: Vec<(String, String)>,
    values: &[(String, String)],
    params: &[Param],
) -> Vec<(String, String)> {
    for p in params
        .iter()
        .filter(|p| crate::command_params::context_of(p).is_some())
    {
        if args.iter().any(|(name, _)| *name == p.name) {
            continue;
        }
        if let Some(value) = values.iter().find(|(n, v)| *n == p.name && !v.is_empty()) {
            args.push(value.clone());
        }
    }
    args
}
