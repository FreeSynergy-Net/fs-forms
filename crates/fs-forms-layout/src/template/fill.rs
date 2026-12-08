//! A fill and the questions about its values.
//!
//! Pattern: First-Class Collection – the lines of `[param]` are asked through the fill, never read as a map from outside.

use std::collections::{BTreeMap, BTreeSet};

use crate::doc::{Item, MessageDoc};
use crate::ids::FrontendKey;
use crate::overlay::OpKind;
use crate::template_names::{ParamName, ParamValue};

use super::{Template, TemplateRef};

/// A fill: what one program says about a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    uses: TemplateRef,
    pub(super) key: FrontendKey,
    /// `None`: the word is given with an empty value.
    values: BTreeMap<ParamName, Option<ParamValue>>,
    /// Given keys that are no word name; no template can declare them.
    strays: BTreeSet<String>,
    pub(super) ops: Vec<Item<OpKind>>,
    pub(super) messages: Vec<Item<MessageDoc>>,
    pub(super) sample: Option<String>,
}

impl Fill {
    /// A fill without values ([`Fill::give`]): the template it uses, program and frontend name of the result, the deviations
    /// from the template in the order they act, its texts (one with the key and language of a template text replaces it) and
    /// the section `[sample]` as text, as in [`LayoutDoc::sample`](crate::LayoutDoc::sample).
    #[must_use]
    pub fn new(
        uses: TemplateRef,
        key: FrontendKey,
        ops: Vec<Item<OpKind>>,
        messages: Vec<Item<MessageDoc>>,
        sample: Option<String>,
    ) -> Self {
        Self {
            uses,
            key,
            values: BTreeMap::new(),
            strays: BTreeSet::new(),
            ops,
            messages,
            sample,
        }
    }

    /// Takes one line of `[param]` as written in the file.
    pub fn give(&mut self, name: &str, value: &str) {
        if let Some(name) = ParamName::parse(name) {
            self.values.insert(name, ParamValue::parse(value));
        } else {
            self.strays.insert(name.to_owned());
        }
    }

    /// The template it uses.
    #[must_use]
    pub fn uses(&self) -> &TemplateRef {
        &self.uses
    }

    /// The value of a word; `None` when it is not given or empty.
    #[must_use]
    pub fn value(&self, name: &ParamName) -> Option<&ParamValue> {
        self.values.get(name)?.as_ref()
    }

    /// Is there a line for this word, with or without a value?
    pub(super) fn names(&self, name: &ParamName) -> bool {
        self.values.contains_key(name)
    }

    /// What goes into a string for this word: the value, nothing for an empty one, `None` when there is no line.
    pub(crate) fn written(&self, name: &ParamName) -> Option<&str> {
        self.names(name)
            .then(|| self.value(name).map_or("", ParamValue::as_str))
    }

    /// The given keys the template does not declare, in order.
    pub(super) fn undeclared(&self, t: &Template) -> BTreeSet<String> {
        self.values
            .keys()
            .filter(|n| !t.declares(n))
            .map(ToString::to_string)
            .chain(self.strays.iter().cloned())
            .collect()
    }
}
