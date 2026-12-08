//! The question before a change on the settings page: a field with a list is a CLOSED choice of what the module lists for the record.
//!
//! Pattern: Visitor over the items of the question (fields and groups).

use fs_components_core::ask::{AskField, AskItem, AskKind, AskSource};
use fs_components_core::form_write::{WriteRefused, WriteValue};
use fs_module::ParamSource;

use super::{LABEL, SettingsRecords};
use crate::form_at::FormAt;

/// The refusal of a change of a setting the module lists no choices for.
const NO_EDITOR: &str = "settings-not-changeable-yet";

impl SettingsRecords {
    /// The field with options as a CLOSED choice: the module's list for `record`, never free text. A value the list does not know is
    /// not offered.
    fn closed(
        &self,
        at: FormAt<'_>,
        record: Option<&str>,
        mut asked: AskField,
        source: &AskSource,
    ) -> Result<AskField, WriteRefused> {
        let no_editor = || WriteRefused::new(NO_EDITOR);
        let scope = ParamSource::new(&source.form, &source.scope)
            .expand(|_| record)
            .ok_or_else(no_editor)?;
        let rows = self
            .inner
            .page(FormAt::new(at.source, &source.form), &scope)
            .map_err(|c| WriteRefused::new(&c.code))?;
        let options: Vec<(String, String)> = match &rows {
            Some(rows) => rows
                .iter()
                .map(|r| (r.key.clone(), self.worded(r.get(LABEL).unwrap_or(&r.key))))
                .collect(),
            // not read yet: the dialog asks again; until then the current value stays, so that OK without a change sends nothing
            None => asked
                .values
                .iter()
                .filter_map(|v| match v {
                    WriteValue::Text(t) => Some((t.clone(), self.worded(t))),
                    _ => None,
                })
                .collect(),
        };
        if rows.is_some() && options.is_empty() {
            return Err(no_editor());
        }
        asked
            .values
            .retain(|v| matches!(v, WriteValue::Text(t) if options.iter().any(|(k, _)| k == t)));
        asked.default.clear();
        asked.kind = AskKind::Choice { options };
        // the scope is filled already: the dialog needs no other field for it
        let mut filled = AskSource::new(&source.form, &scope, &[]);
        filled.token.clone_from(&source.token);
        asked.source = Some(filled);
        Ok(asked)
    }

    /// The items of the question: what the scope of a list needs is the record's and no field; a field with a list is closed.
    pub(super) fn items(
        &self,
        at: FormAt<'_>,
        record: Option<&str>,
        items: Vec<AskItem>,
        needed: &[String],
    ) -> Result<Vec<AskItem>, WriteRefused> {
        let mut out = Vec::new();
        for item in items {
            match item {
                AskItem::Field(f) if needed.contains(&f.name) => {}
                AskItem::Field(f) => out.push(AskItem::Field(match f.source.clone() {
                    Some(source) => self.closed(at, record, f, &source)?,
                    None => return Err(WriteRefused::new(NO_EDITOR)),
                })),
                AskItem::Group(mut g) => {
                    g.items = self.items(at, record, g.items, needed)?;
                    out.push(AskItem::Group(g));
                }
            }
        }
        Ok(out)
    }
}

/// The names the scopes of the lists need: the record answers them, they are no fields.
pub(super) fn needed(items: &[AskItem], into: &mut Vec<String>) {
    for item in items {
        match item {
            AskItem::Field(f) => into.extend(f.source.iter().flat_map(|s| s.needs.clone())),
            AskItem::Group(g) => needed(&g.items, into),
        }
    }
}
