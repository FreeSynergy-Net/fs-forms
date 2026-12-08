//! The kit of [`KnownTypes`]: every implementor runs it with one type it does list.
//!
//! Pattern: Specification suite - each rule is one sentence an implementor must keep.

use fs_interfaces::module::TargetType;

use super::KnownTypes;

/// A type word no program declares.
const NOBODY: &str = "FsKitNoSuchType";

/// The broken rules (empty = green). `listed` is a type `known` does list.
#[must_use]
pub fn run(known: &dyn KnownTypes, listed: &TargetType) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if TargetType::parse(NOBODY).is_some_and(|nobody| known.knows(&nobody)) {
        broken.push("ref.unknown-type-refused");
    }
    if !known.knows(listed) {
        broken.push("ref.listed-type-read");
    }
    broken
}
