//! The records of a form as a module's service gives them: rows with values by CHANNEL name (`label`, `parent` ...), plus the
//! declaration of the module (which of its fields fill which channel). The blocks draw only by channel; no field name of a module is
//! known here. `FormRecords` is the [`Records`] a connected module gives (the starter builds it from the `FormSource` of the module).
//!
//! The board of the form `cards-in-columns` is drawn from the channels: `column` is the KEY of a column (the value as the module
//! gives it, never changed: a move names it), `column-label` its name, `order` the place (read: the cards of a column stand in the sequence of `order`, cards without a number at the end), `progress` the bar, `facts` the facts of
//! the card (one value per field the module maps to the channel, in the order of the map; no value = the slot is kept, not drawn).
//! A column the module names but that holds no card ([`FormData::columns`]) is drawn too.
//!
//! Pattern: Value objects + Adapter (rows by channel in, the port `Records` out; a gesture out through the port `Writer`).

use fs_interfaces::module::RevisionToken;
use fs_types::describe::TypeDescription;
use std::sync::{Arc, PoisonError, RwLock};

use fs_components_kanban::Answer;
use fs_forms_bind::ModuleForm;

use crate::clock::{Clock, SystemClock};
use crate::form_at::{FormAt, SourceId};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::write::Writer;

pub use fs_components_core::form_read::FormRow;

/// One form a module offers: its declaration and its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormData {
    /// The number of the source of the description these rows were read for (counts from 1, as `source` of a block); `0` = not said
    /// (old callers: such rows serve every source).
    pub source: u32,
    /// The data type of the records of that source (`type` of the `[[source]]`, `Lane`, `Task`); `""` = not said.
    pub data_type: String,
    /// The form, the version the module keeps and the map channel to field (`catalog/forms.json` of the module).
    pub declared: ModuleForm,
    /// The rows.
    pub rows: Vec<FormRow>,
    /// What the person may do without a record (create): the keys of the commands (the `may` of the page).
    pub may: Vec<String>,
    /// The command set of the module (the keys of its `commands.json`): a command that is not in it is never tried.
    pub commands: Vec<String>,
    /// The columns the module names in their order as `(key, label)`, also the ones without a card (the host reads them from the
    /// description and the module). Columns of cards that are not named here follow in order of appearance.
    pub columns: Vec<(String, String)>,
    /// What the module says of the TYPE of these records (`catalog/types.bin`, read by the starter): the word id of each field.
    /// `None` = it says nothing (as before: the head of a field is its name).
    pub type_description: Option<TypeDescription>,
    /// The revision each record carried in the read these rows come from (`RecordView.revision` of the contract), by record key; a
    /// record without one is not listed. The host never parses a token: it is the pin a dialog holds and the `expect` of the write.
    pub revisions: Vec<(String, RevisionToken)>,
}

impl FormData {
    /// Rows without statements about commands: nothing may be written (the controls stay locked).
    #[must_use]
    pub fn read_only(declared: ModuleForm, rows: Vec<FormRow>) -> Self {
        Self {
            source: 0,
            data_type: String::new(),
            declared,
            rows,
            may: Vec::new(),
            commands: Vec::new(),
            columns: Vec::new(),
            type_description: None,
            revisions: Vec::new(),
        }
    }

    /// The same data with the revisions the records carried.
    #[must_use]
    pub fn with_revisions(mut self, revisions: Vec<(String, RevisionToken)>) -> Self {
        self.revisions = revisions;
        self
    }

    /// The same data with what the module says of their type.
    #[must_use]
    pub fn with_type_description(mut self, description: TypeDescription) -> Self {
        self.type_description = Some(description);
        self
    }
}

impl FormData {
    /// The values of the module field `field` on the record `record`, never another field's; `None` = these data cannot say (the field
    /// is not mapped or the record is not here), an empty list = they say it has no value.
    fn value_of(&self, record: &str, field: &str) -> Option<Vec<String>> {
        // the rows are by channel: the channel the module maps `field` to
        let (channel, _) = self
            .declared
            .map
            .iter()
            .find(|(_, fields)| fields.iter().any(|f| f == field))?;
        let row = self.rows.iter().find(|r| r.key == record)?;
        let values = row.field(channel, field).into_iter();
        Some(
            values
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    /// The revision this read says the record `record` had (`None` = it says none, or the record is not here).
    fn revision_of(&self, record: &str) -> Option<RevisionToken> {
        self.revisions
            .iter()
            .find(|(key, _)| key == record)
            .map(|(_, token)| token.clone())
    }
}

/// The records of a connected module, by form.
#[derive(Clone, Debug, Default)]
pub struct FormRecords {
    /// The provider named by the service; `fake` is made-up data (the window then says "Sample data").
    pub provider: String,
    /// The forms as first read.
    pub forms: Vec<FormData>,
    /// The connection that takes a gesture to the module; `None` = nothing can be written.
    pub writer: Option<Arc<dyn Writer>>,
    /// The forms read again after an accepted call (replaces `forms` while set).
    pub fresh: Arc<RwLock<Option<Arc<Vec<FormData>>>>>,
    /// The code of the last failed reading after an accepted call (`host-notice-data-reload`): the module HAS written, the board shows
    /// the old state; `None` after a good reading. The notice waits for `fs-notification` (SW-4b).
    pub stale: Arc<RwLock<Option<String>>>,
    /// A source of the description the host could not read, as `(source number, code)`: `form-source-unknown-scope{scope}` (the module
    /// does not know the scope), `host-notice-data-unreachable` ... The rest of the window runs; lanes whose heads are this source say it.
    pub problems: Vec<(u32, Coded)>,
    /// The clock of the data; `None` = the system clock. Sample data set the moment they were made (`FixedClock`).
    pub clock: Option<Arc<dyn Clock>>,
    /// The words of the module (`catalog/texts/`, read by the starter); `None` = none: the heads then stay the names of the fields.
    pub module_words: Option<Arc<dyn crate::module_words::ModuleWords>>,
    /// The declarations of the commands of the module (`commands.json`, read by the starter with the reader of the contract); a command
    /// that is not here asks nothing and cannot be taken back.
    pub declared: Vec<crate::command_params::DeclaredCommand>,
    /// The dialogs that are open and the carried values each holds from its opening (the revision of the record the reader saw).
    pub dialogs: crate::OpenDialogs,
}

impl Records for FormRecords {
    fn command_decl(
        &self,
        _source: SourceId,
        command: &str,
    ) -> Option<crate::command_params::DeclaredCommand> {
        self.declared.iter().find(|c| c.key == command).cloned()
    }
    fn page(&self, at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.writer.as_ref().map_or_else(
            || Err(Coded::new("form-source-unknown")),
            |w| w.page(at.form, scope),
        )
    }
    fn dialogs(&self, _at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        Some(self.dialogs.clone())
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        let forms = self.forms();
        let data = FormData::at(&forms, at)?;
        // a list may not carry it: the same record of the same type on another read does (the page of the chosen record)
        std::iter::once(data)
            .chain(forms.iter().filter(|d| d.data_type == data.data_type))
            .find_map(|d| d.revision_of(record))
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        let forms = self.forms();
        let Some(data) = FormData::at(&forms, at) else {
            return Vec::new();
        };
        // a list holds only its columns: a field it does not map is read where the same record of the same type stands with it (the
        // page of the chosen record)
        std::iter::once(data)
            .chain(forms.iter().filter(|d| d.data_type == data.data_type))
            .find_map(|d| d.value_of(record, field))
            .unwrap_or_default()
    }
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn module_words(&self) -> Option<Arc<dyn crate::module_words::ModuleWords>> {
        self.module_words.clone()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.clock.clone().unwrap_or_else(|| Arc::new(SystemClock))
    }
    fn is_sample(&self) -> bool {
        fs_interfaces::module::ProviderKind::of(&self.provider)
            == fs_interfaces::module::ProviderKind::Sample
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        let fresh = self.fresh.read().unwrap_or_else(PoisonError::into_inner);
        fresh
            .clone()
            .unwrap_or_else(|| Arc::new(self.forms.clone()))
    }
    fn command_of(&self, at: FormAt<'_>, channel: &str) -> Option<String> {
        let forms = self.forms();
        let data = FormData::at(&forms, at)?;
        data.command_key(channel).map(str::to_owned)
    }
    fn can_channel(&self, at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.writer.is_some()
            && FormData::at(&self.forms(), at).is_some_and(|d| d.allows(channel, record))
    }
    fn invoke(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> Answer {
        self.invoke_made(at, channel, record, values).0
    }
    fn invoke_made(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> (Answer, Option<String>) {
        self.commit(self.channel_call(at, channel, record, values))
    }
    fn channel_of(&self, at: FormAt<'_>, command: &str) -> Option<String> {
        let forms = self.forms();
        let data = FormData::at(&forms, at)?;
        data.declared
            .map
            .iter()
            .map(|(c, _)| c.as_str())
            // a channel that writes nothing (`open`) cannot carry the values of a gesture, even when it names the same command
            .find(|c| data.command_key(c) == Some(command) && data.writes(c))
            .map(str::to_owned)
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.writer.is_some()
            && FormData::at(&self.forms(), at)
                // a command without a record is a command of the page (create): only the `may` of the page lets it through
                .is_some_and(|d| d.allows_command(command, record, record.is_none()))
    }
    fn naming_field(&self, at: FormAt<'_>) -> Option<String> {
        let forms = self.forms();
        let data = FormData::at(&forms, at)?;
        data.naming_field()
    }
    fn invoke_command(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> Answer {
        self.invoke_command_made(at, command, record, args).0
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (Answer, Option<String>) {
        self.commit(self.command_call(at, command, record, args, None))
    }
    fn invoke_command_expecting(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> (Answer, Option<String>) {
        self.commit(self.command_call(at, command, record, args, expect))
    }
    fn stale(&self) -> Option<String> {
        self.stale
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.problems.clone()
    }
}

mod commit;

#[cfg(test)]
mod tests;

mod input;
pub use input::{empty_input, input_of};
