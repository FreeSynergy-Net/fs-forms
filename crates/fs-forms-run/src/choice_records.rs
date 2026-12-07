//! The options of a field with a source, read from the records of the window: the dialog hands over the `AskSource` (form and scope
//! template) and the values of the names the template needs; the scope is made by the ONE reader of the template
//! (`fs_module::ParamSource::expand`), the page is read through [`Records::page`] (the module's `FormSource.page`), and every row is an
//! option: its key is the value, its channel `label` the word (the same channel `select` shows). The dialog never reads a scope itself.
//!
//! Pattern: Adapter – `Records::page` (rows by channel) to the port `ChoiceSource` (key, word) of the dialog. A missing value, a refusal
//! of the module or a broken template is a refusal by code: the field stays as the module declared it (free text), never an error toast.

use std::sync::Arc;

use fs_components_core::ask::AskSource;
use fs_components_core::choice_source::{ChoiceRefused, ChoiceSource};
use fs_module::ParamSource;

use crate::form_at::FormAt;
use crate::records::Records;

/// The channel of a row that holds its word (a column's name, a board's title).
const LABEL: &str = "label";

/// The options of a field with a source, from `records`.
pub(crate) struct RecordChoices(pub Arc<dyn Records>);

impl ChoiceSource for RecordChoices {
    fn choices(
        &self,
        source: &AskSource,
        args: &[(String, String)],
    ) -> Result<Option<Vec<(String, String)>>, ChoiceRefused> {
        let value = |name: &str| {
            args.iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v.as_str())
        };
        let scope = ParamSource::new(&source.form, &source.scope)
            .expand(value)
            .ok_or_else(|| ChoiceRefused::new("scope"))?;
        match self.0.page(FormAt::unsaid(&source.form), &scope) {
            Ok(rows) => Ok(rows.map(|rows| {
                rows.iter()
                    .map(|r| (r.key.clone(), r.get(LABEL).unwrap_or(&r.key).to_owned()))
                    .collect()
            })),
            Err(c) => Err(ChoiceRefused::new(&c.code)),
        }
    }
}
