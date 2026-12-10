//! Whether the module refused a call because the record changed since the caller read it: the conflict kind of the contract
//! (`form-source-conflict`, 409), never a list of codes of single modules.
//!
//! Pattern: Tolerant Reader of the contract's refusal kind.

use fs_interfaces::module::kinds;
use fs_interfaces::object::Keyed;

use crate::view::Coded;

/// The code the contract gives the refusal of kind `conflict`.
#[must_use]
pub fn conflict_code() -> String {
    format!("form-source-{}", kinds::CONFLICT.key())
}

/// Whether `refusal` is the conflict kind of the contract.
#[must_use]
pub fn is_conflict(refusal: &Coded) -> bool {
    refusal.code == conflict_code()
}
