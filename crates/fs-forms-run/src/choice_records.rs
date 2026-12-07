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

use crate::form_at::{FormAt, SourceId};
use crate::records::Records;

/// The channel of a row that holds its word (a column's name, a board's title).
const LABEL: &str = "label";

/// Between the source number and the scope template in the scope of an `AskSource`: the dialog hands the scope back without reading it,
/// so the host binds the source there when the gate builds the question (no scope of a module has this control character).
const BOUND: char = '\u{1f}';

/// `ask` as the gate of `source` puts it into its question; [`SourceId::UNSAID`] leaves it as declared.
pub(crate) fn bound_to(source: SourceId, mut ask: AskSource) -> AskSource {
    if source != SourceId::UNSAID {
        ask.scope = format!("{}{BOUND}{}", source.number(), ask.scope);
    }
    ask
}

/// The source and the scope template of a scope [`bound_to`] wrote.
fn unbound(scope: &str) -> (SourceId, &str) {
    scope
        .split_once(BOUND)
        .and_then(|(n, rest)| Some((SourceId::from_layout(n.parse().ok()?), rest)))
        .unwrap_or((SourceId::UNSAID, scope))
}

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
        let (at, template) = unbound(&source.scope);
        let scope = ParamSource::new(&source.form, template)
            .expand(value)
            .ok_or_else(|| ChoiceRefused::new("scope"))?;
        match self.0.page(FormAt::new(at, &source.form), &scope) {
            Ok(rows) => Ok(rows.map(|rows| {
                rows.iter()
                    .map(|r| (r.key.clone(), r.get(LABEL).unwrap_or(&r.key).to_owned()))
                    .collect()
            })),
            Err(c) => Err(ChoiceRefused::new(&c.code)),
        }
    }
}
