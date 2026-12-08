//! The kit of [`KnownTypes`]: every implementor runs it with one type it does list.
//!
//! Pattern: Specification suite - each rule is one sentence an implementor must keep.

use fs_interfaces::module::TargetType;

use super::{KnownTypes, RefRefused, TypeRef};

/// A type word no program declares.
const NOBODY: &str = "FsKitNoSuchType";

/// The broken rules (empty = green). `listed` is a type `known` does list.
#[must_use]
pub fn run(known: &dyn KnownTypes, listed: &TargetType) -> Vec<&'static str> {
    let read = |name: &str| TypeRef::parse(&format!("{}{name}", TypeRef::PREFIX), known);
    let mut broken = Vec::new();
    if !matches!(read(NOBODY), Err(RefRefused::Unknown(_))) {
        broken.push("ref.unknown-type-refused");
    }
    if !matches!(read(""), Err(RefRefused::Unnamed)) {
        broken.push("ref.unnamed-refused");
    }
    if !matches!(read(listed.as_str()), Ok(Some(to)) if to.target() == listed) {
        broken.push("ref.listed-type-read");
    }
    broken
}
