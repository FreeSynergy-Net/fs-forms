//! The address of a question to [`crate::Records`]: which source of the description, and which form of it. Two sources may serve a
//! form of the same name (`rows` of the tasks and `rows` of the boards), so a name alone names nothing.
//!
//! There is ONE lookup, [`FormData::at`]: a said source is answered from its own data (or data that says no source); an unsaid one
//! only while exactly ONE source serves the name. Several sources and no word which: no answer, and [`crate::unsaid`] says so in the
//! window. Never "the first wins".
//!
//! Pattern: Value Object (`SourceId`, `FormAt`, a Parameter Object of the two).

use fs_forms_bind::ModuleForm;

use crate::form_data::FormData;

/// The number of a `[[source]]` of the description (counts from 1), or [`SourceId::UNSAID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SourceId(u32);

impl SourceId {
    /// The asker does not say which source (a view made by hand): answered only when there is no choice.
    pub const UNSAID: Self = Self(0);

    /// The source with the number the layout gives it (`0` = unsaid, as [`FormData::source`]).
    #[must_use]
    pub const fn from_layout(n: u32) -> Self {
        Self(n)
    }

    /// The number as the layout and [`FormData::source`] count it (`0` = unsaid).
    #[must_use]
    pub const fn number(self) -> u32 {
        self.0
    }
}

/// A form of a source: what a question about a form is addressed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormAt<'a> {
    /// The source.
    pub source: SourceId,
    /// The name of the form (`rows`, `cards-in-columns`).
    pub form: &'a str,
}

impl<'a> FormAt<'a> {
    /// The form `form` of the source `source`.
    #[must_use]
    pub const fn new(source: SourceId, form: &'a str) -> Self {
        Self { source, form }
    }

    /// Does this question name the form a module declares? `rows` names every version of `rows`; `rows@1.0.0` (as a parameter source
    /// writes it) only that one (the patch part is not part of what a module declares).
    #[must_use]
    pub fn names(&self, declared: &ModuleForm) -> bool {
        let (name, version) = self
            .form
            .split_once('@')
            .map_or((self.form, None), |(n, v)| (n, Some(v)));
        name == declared.form.name
            && version.is_none_or(|v| {
                let mut parts = v.split('.').map(|p| p.parse::<u32>().ok());
                parts.next() == Some(Some(declared.form.major))
                    && parts.next() == Some(Some(declared.form.minor))
            })
    }

    /// The form `form`, no source said.
    #[must_use]
    pub const fn unsaid(form: &'a str) -> Self {
        Self::new(SourceId::UNSAID, form)
    }
}

impl FormData {
    /// The data a question to `at` is answered from; `None` = nothing serves it, or no source is said and several serve the form.
    #[must_use]
    pub fn at<'a>(forms: &'a [Self], at: FormAt<'_>) -> Option<&'a Self> {
        Self::at_typed(forms, at, "")
    }

    /// [`FormData::at`] narrowed to the records of one data type (`""` = any; data that say no type fit every type).
    pub(crate) fn at_typed<'a>(
        forms: &'a [Self],
        at: FormAt<'_>,
        data_type: &str,
    ) -> Option<&'a Self> {
        let n = at.source.number();
        let mut found = forms.iter().filter(|d| {
            d.declared.form.name == at.form
                && (data_type.is_empty() || d.data_type.is_empty() || d.data_type == data_type)
        });
        if at.source == SourceId::UNSAID {
            let first = found.next()?;
            return found.all(|d| d.source == first.source).then_some(first);
        }
        found
            .filter(|d| d.source == 0 || d.source == n)
            .min_by_key(|d| u8::from(d.source != n) + u8::from(d.data_type != data_type))
    }

    /// The numbers of the sources that serve a form of the name `form`, each once, in order.
    #[must_use]
    pub fn sources_of(forms: &[Self], form: &str) -> Vec<u32> {
        let mut n: Vec<u32> = forms
            .iter()
            .filter(|d| d.declared.form.name == form)
            .map(|d| d.source)
            .collect();
        n.sort_unstable();
        n.dedup();
        n
    }

    /// The source a call on these data goes to: the asked one, else the one these data were read for.
    pub(crate) fn called(&self, asked: SourceId) -> SourceId {
        if asked == SourceId::UNSAID {
            SourceId::from_layout(self.source)
        } else {
            asked
        }
    }
}

#[cfg(test)]
mod tasks_tests;
#[cfg(test)]
mod tests;
