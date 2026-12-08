//! A reference field says in the module's type description which type it refers to (`FieldDescription::target`); here that word is
//! read and checked against the types the reader knows (the `[[type]]`s of the program description). The value of such a field is
//! read with `fs_interfaces::module::RecordId`. [`kit`] is the check every [`KnownTypes`] runs.
//!
//! Pattern: Specification ([`KnownTypes`]) - the data answers which of its targets fail it.

use fs_interfaces::module::TargetType;
use fs_types::describe::{FieldDescription, TypeDescription};
use fs_types::types_capnp::BasicType;

use crate::form_data::FormData;
use crate::view::Coded;

pub mod kit;

/// Pattern: Specification - which types the reader of a type description knows.
pub trait KnownTypes {
    /// Whether `target` is a type somebody here owns (compared exactly).
    fn knows(&self, target: &TargetType) -> bool;
}

impl KnownTypes for Vec<TargetType> {
    fn knows(&self, target: &TargetType) -> bool {
        self.contains(target)
    }
}

impl FormData {
    /// The reference fields of the type description; none when the module says nothing of the type.
    pub(crate) fn reference_fields(&self) -> impl Iterator<Item = &FieldDescription> {
        self.type_description
            .iter()
            .flat_map(|t: &TypeDescription| &t.fields)
            .filter(|f| f.basic == BasicType::Reference)
    }

    /// The type `field` refers to; `None` for a field that is no reference or names no type.
    #[must_use]
    pub fn target_of(&self, field: &str) -> Option<TargetType> {
        self.reference_fields()
            .find(|f| f.name == field)
            .and_then(|f| TargetType::parse(&f.target))
    }

    /// One `ref-kind-unknown{field, type}` per reference field whose type `known` does not know, or that names none (it cannot be
    /// routed).
    #[must_use]
    pub fn unknown_targets(&self, known: &dyn KnownTypes) -> Vec<Coded> {
        self.reference_fields()
            .filter(|f| !TargetType::parse(&f.target).is_some_and(|to| known.knows(&to)))
            .map(|f| {
                Coded::new("ref-kind-unknown")
                    .with("field", f.name.as_str())
                    .with("type", f.target.as_str())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
