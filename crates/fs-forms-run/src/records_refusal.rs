//! The refusals of the records as `Answer`s: a code with no sentence of its own, and the one that names the field the module refuses.
//! Split off `records.rs` (which re-exports them: the paths do not change).
//!
//! Pattern: Value Objects (`Reason` with a code; the field rides in its text).

use fs_components_kanban::{Answer, Reason};

/// A refusal by code: the host says no code-only reason (the sentence comes from the words of the reader, `Reason::said` falls back to the code).
#[must_use]
pub fn refused(code: &str) -> Answer {
    Answer::Refused(Reason::new(code, ""))
}

/// The text a refusal carries when it names a field (`Reason` has no parameters): `field=<name>`; [`field_of`] reads it back.
const FIELD: &str = "field=";

/// A refusal by code that names the field of the command it is about (the module said which argument it refuses).
#[must_use]
pub fn refused_field(code: &str, field: &str) -> Answer {
    Answer::Refused(Reason::new(code, format!("{FIELD}{field}")))
}

/// The field a refusal names, if it does (see [`refused_field`]).
#[must_use]
pub fn field_of(reason: &Reason) -> Option<&str> {
    reason.text.strip_prefix(FIELD)
}

/// The answer of records that cannot do an operation.
pub(crate) fn unsupported() -> Answer {
    refused("unsupported")
}
