//! The field kind `ref:<Type>`: a field whose value is the id of a record of another type (the package an offer names). The host
//! asks the owner of that type what may be done with the record (CUT-install-from-offer); this file only says what a field IS.
//!
//! The word comes from the module's `forms.json` and is read ONCE, here, against the types the reader knows (the `[[type]]`s of the
//! program description): a type nobody knows is refused. The type word is the contract's [`TargetType`]; the value of such a field is
//! read with `fs_interfaces::module::RecordId`. [`kit`] is the check every [`KnownTypes`] runs.
//!
//! Pattern: Value Object (parse, don't validate) + Specification ([`KnownTypes`]).

use fs_interfaces::module::TargetType;

use crate::view::Coded;

pub mod kit;

/// Pattern: Specification - which types the reader of a declaration knows.
pub trait KnownTypes {
    /// Whether `target` is a type somebody here owns (compared exactly).
    fn knows(&self, target: &TargetType) -> bool;
}

impl KnownTypes for Vec<TargetType> {
    fn knows(&self, target: &TargetType) -> bool {
        self.contains(target)
    }
}

/// Pattern: Value Object - the kind of a field that refers to a record of a KNOWN type. Only [`TypeRef::parse`] makes one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TypeRef(TargetType);

impl TypeRef {
    /// What the kind word starts with.
    const PREFIX: &'static str = "ref:";

    /// The kind word of a field as `forms.json` writes it. `Ok(None)`: the word is another kind (`text`, `reference`).
    ///
    /// # Errors
    ///
    /// [`RefRefused`] for `ref:` without a type and for a type `known` does not know.
    pub fn parse(word: &str, known: &dyn KnownTypes) -> Result<Option<Self>, RefRefused> {
        let Some(name) = word.strip_prefix(Self::PREFIX) else {
            return Ok(None);
        };
        let target = TargetType::parse(name).ok_or(RefRefused::Unnamed)?;
        if known.knows(&target) {
            Ok(Some(Self(target)))
        } else {
            Err(RefRefused::Unknown(target))
        }
    }

    /// The type referred to.
    #[must_use]
    pub fn target(&self) -> &TargetType {
        &self.0
    }
}

/// Why a `ref:` word is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefRefused {
    /// `ref:` names no type.
    Unnamed,
    /// Nobody here knows this type.
    Unknown(TargetType),
}

impl RefRefused {
    /// The code a host shows (`ref-kind-unknown`, the word the contract names), with the type.
    #[must_use]
    pub fn coded(&self) -> Coded {
        let named = match self {
            Self::Unnamed => "",
            Self::Unknown(target) => target.as_str(),
        };
        Coded::new("ref-kind-unknown").with("type", named)
    }
}

/// Pattern: Value Object - the name of a field of a module.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldName(String);

impl FieldName {
    /// The name as the declaration writes it; `None` for an empty one.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        (!name.is_empty()).then(|| Self(name.to_owned()))
    }

    /// The name, for the wire and the map of a form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: First-Class Collection - the `ref:` fields of one declared form, each with its type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefFields(Vec<(FieldName, TypeRef)>);

impl RefFields {
    /// The type `field` refers to; `None` for a field that is no `ref:` field.
    #[must_use]
    pub fn of(&self, field: &FieldName) -> Option<&TypeRef> {
        self.0.iter().find(|(f, _)| f == field).map(|(_, to)| to)
    }

    /// Every `ref:` field with its type, in the order declared.
    pub fn iter(&self) -> impl Iterator<Item = (&FieldName, &TypeRef)> {
        self.0.iter().map(|(f, to)| (f, to))
    }

    /// `field` refers to `to` (said twice: the last one counts).
    pub(crate) fn set(&mut self, field: FieldName, to: TypeRef) {
        self.0.retain(|(f, _)| *f != field);
        self.0.push((field, to));
    }
}

#[cfg(test)]
mod tests;
