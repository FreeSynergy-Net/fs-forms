//! The records of the settings module as the settings page shows them. Rows, rights and writes are the module's: a row offers exactly
//! its `may`, a command goes to the module with the record and what the person chose, nothing is decided here. Added: the words of the
//! description for names, groups and reasons (the lock reason is a value of the ROW), the owners the page covers, no command at all
//! where the [`SettingsReach`] does not change, and a question that is a closed choice of what the module lists for that record.
//!
//! Pattern: Decorator over the port [`Records`].

use std::sync::Arc;

use fs_components_core::ask::CommandAsk;
use fs_components_core::form_write::WriteRefused;
use fs_components_kanban::Answer;
use fs_forms_layout::Layout;
use fs_interfaces::module::RevisionToken;
use fs_objects::UndoState;

use crate::clock::Clock;
use crate::command_params::DeclaredCommand;
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRow};
use crate::from_layout::said;
use crate::records::{Records, SideItem, refused};
use crate::settings_reach::SettingsReach;
use crate::view::{Coded, View};

/// The contract the description names for its source (`settings@>=0.1, <0.2`): the name part.
const CONTRACT: &str = "settings";
/// The paths of the module's row this page reads by name.
const REASON: &str = "reason";
const LOCK_REASON: &str = "lock-reason";
const GROUP: &str = "group";
const LAYER: &str = "layer";
/// The channels of `rows@1.0.0` this page words.
const LABEL: &str = "label";
const STATE: &str = "state";
const COLUMNS: &str = "columns";

type Say = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// The records of the settings page.
pub(crate) struct SettingsRecords {
    inner: Arc<dyn Records>,
    reach: SettingsReach,
    say: Say,
}

/// Whether a source of `view` is the settings module.
fn names_settings(view: &View) -> bool {
    let is = |range: &str| crate::sources::name_of(range) == CONTRACT;
    view.sources.iter().any(|r| is(r)) || view.wants.iter().any(|w| is(&w.range))
}

/// The records of a window: where a source of `view` is the settings module they reach only as far as `reach`, which the HOST says
/// (a description is package data and grants nothing); any other window keeps `records`.
pub(crate) fn of_window(
    records: Arc<dyn Records>,
    view: &View,
    layout: Option<&Layout>,
    reach: SettingsReach,
) -> Arc<dyn Records> {
    if !names_settings(view) {
        return records;
    }
    let lang = crate::words::session_locale().primary().to_owned();
    Arc::new(SettingsRecords::new(records, reach, layout, &lang))
}

/// The actions of a window with a settings source that `reach` keeps.
pub(crate) fn keep_actions(view: &mut View, reach: &SettingsReach) {
    if names_settings(view) {
        reach.rule().keep(&mut view.actions);
    }
}

/// The value of the field `path` of `row`, in whichever channel the module maps it to.
fn field<'a>(row: &'a FormRow, path: &str) -> Option<&'a str> {
    row.values
        .iter()
        .flat_map(|(_, values)| values)
        .find(|v| v.path == path && !v.text.is_empty())
        .map(|v| v.text.as_str())
}

impl SettingsRecords {
    pub(crate) fn new(
        inner: Arc<dyn Records>,
        reach: SettingsReach,
        layout: Option<&Layout>,
        lang: &str,
    ) -> Self {
        // without a layout nothing is worded, and the reach still holds
        let (layout, lang) = (layout.cloned(), lang.to_owned());
        let say: Say = Arc::new(move |key| said(layout.as_ref()?, key, &lang));
        Self { inner, reach, say }
    }

    fn worded(&self, key: &str) -> String {
        (self.say)(key).unwrap_or_else(|| key.to_owned())
    }

    /// Why the row cannot be changed here, in words; the lock reason is read from the row.
    fn state_of(&self, row: &FormRow) -> Option<String> {
        let Some(code) = field(row, REASON) else {
            // no reason: the state is the page's own word, or the layer the value comes from (said only when the description has the word)
            let key = self.reach.rule().silent_state(field(row, LAYER))?;
            return Some(self.worded(&key));
        };
        let word = self.worded(&format!(
            "setting-reason-{}",
            crate::word_key::word_key(code)
        ));
        Some(match field(row, LOCK_REASON) {
            Some(why) => format!("{word}: {why}"),
            None => word,
        })
    }

    fn shown(&self, row: &FormRow) -> FormRow {
        let state = self.state_of(row);
        let mut out = row.clone();
        for (channel, values) in &mut out.values {
            for v in values.iter_mut() {
                if channel == LABEL {
                    v.text = self.worded(&v.text);
                } else if channel == COLUMNS && v.path == GROUP {
                    v.text =
                        (self.say)(&format!("setting-group-{}", v.text)).unwrap_or(v.text.clone());
                }
            }
        }
        out.values.retain(|(channel, _)| channel != STATE);
        if let Some(state) = state {
            out = out.with_values(STATE, &[(REASON, &state)]);
        }
        if !self.reach.rule().sends() {
            out.may.clear();
        }
        out
    }
}

impl Records for SettingsRecords {
    fn forms(&self) -> Arc<Vec<FormData>> {
        let mut forms = (*self.inner.forms()).clone();
        for data in &mut forms {
            data.rows = data
                .rows
                .iter()
                .filter(|r| self.reach.owners().admits(&r.key))
                .map(|r| self.shown(r))
                .collect();
        }
        Arc::new(forms)
    }
    fn asked(
        &self,
        at: FormAt<'_>,
        record: Option<&str>,
        mut ask: CommandAsk,
    ) -> Result<CommandAsk, WriteRefused> {
        let mut names = Vec::new();
        question::needed(&ask.items, &mut names);
        ask.items = self.items(at, record, ask.items, &names)?;
        Ok(ask)
    }
    fn can_channel(&self, at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.reach.rule().sends() && self.inner.can_channel(at, channel, record)
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.reach.rule().sends() && self.inner.can_command(at, command, record)
    }
    fn invoke(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> Answer {
        if !self.reach.rule().sends() {
            return refused("locked");
        }
        self.inner.invoke(at, channel, record, values)
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> Answer {
        if !self.reach.rule().sends() {
            return refused("locked");
        }
        self.inner.invoke_command(at, command, record, args)
    }
    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (Answer, Option<String>) {
        if !self.reach.rule().sends() {
            return (refused("locked"), None);
        }
        self.inner
            .invoke_command_expecting(at, command, record, args, expect)
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        self.inner.revision(at, record)
    }
    fn command_of(&self, at: FormAt<'_>, channel: &str) -> Option<String> {
        self.inner.command_of(at, channel)
    }
    fn channel_of(&self, at: FormAt<'_>, command: &str) -> Option<String> {
        self.inner.channel_of(at, command)
    }
    fn command_decl(&self, source: SourceId, command: &str) -> Option<DeclaredCommand> {
        self.inner.command_decl(source, command)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.inner.prefill(at, record, field)
    }
    fn page(&self, at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.inner.page(at, scope)
    }
    fn naming_field(&self, at: FormAt<'_>) -> Option<String> {
        self.inner.naming_field(at)
    }
    fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.inner.rescope(scope, chosen)
    }
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.inner.module_words()
    }
    fn history(&self) -> UndoState {
        self.inner.history()
    }
    fn step_back(&self, redo: bool) -> Answer {
        if !self.reach.rule().sends() {
            return refused("locked");
        }
        self.inner.step_back(redo)
    }
    fn changed(&self) -> u64 {
        self.inner.changed()
    }
    fn reread(&self) -> Result<(), Coded> {
        self.inner.reread()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.inner.clock()
    }
    fn is_sample(&self) -> bool {
        self.inner.is_sample()
    }
    fn stale(&self) -> Option<String> {
        self.inner.stale()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.inner.source_problems()
    }
    fn unavailable(&self) -> Option<String> {
        self.inner.unavailable()
    }
}

mod question;

#[cfg(test)]
mod tests;
