//! The words of templates and fills: the id of a template, the name of a declared word and its value.
//!
//! Pattern: Value Object – each is parsed once at the file edge; one that exists holds a legal text.

use std::fmt;

use crate::check_text::name_ok;

/// The word that belongs to the host: no template declares it and it passes an expansion unchanged. Spelled here and nowhere else.
macro_rules! host_word {
    () => {
        "selected-list"
    };
}
/// The host word for "the record the reader chose in the `select` or list of the page".
pub const SELECTED_LIST: &str = host_word!();
/// The word of the host as written in a description.
pub(crate) const HOST_TEXT: &str = concat!("{", host_word!(), "}");

/// The id of a template, as `uses` can name it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TemplateId(String);

impl TemplateId {
    /// `None` when `uses` could never name it (the name rule of every range).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        name_ok(text).then(|| Self(text.to_owned()))
    }
}

/// The name of a word, written `{name}`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParamName(String);

impl ParamName {
    /// `None` for an empty text or one with a brace.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (!text.is_empty() && !text.contains(['{', '}'])).then(|| Self(text.to_owned()))
    }

    /// Is it the word of the host?
    #[must_use]
    pub fn is_host(&self) -> bool {
        self.0 == SELECTED_LIST
    }
}

/// The value of a word; never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamValue(String);

impl ParamValue {
    /// `None` for an empty text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TemplateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for ParamName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for ParamValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
