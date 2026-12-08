//! The form `settings` (E2): the answer of the command `app.settings` (`fs_settings::SettingsView`: groups, entries, defaults, MF2 keys)
//! becomes the rows of the form `rows@1.0.0` (type `Setting`) that the block `table` of `forms/settings/S-F1-liste.toml` draws. READ ONLY:
//! every row says "not changeable yet" in its column `state`; nothing is written, nothing is kept here.
//!
//! The answer comes through the port [`SettingsAsk`] (the host binds the command `app.settings` to it; this crate asks, never answers).
//! Every text is an MF2 key: the words come from the description (`[[message]]`), a key without a text is SHOWN as the key, nothing is made up.
//!
//! E3: ONE form, two calls: inside a program with an [`OwnerFilter`] (only that program's settings), in fs-settings without (all).
//!
//! Pattern: Adapter (`SettingsView` in, `FormData` rows out) behind the port `Sources`; Port (`SettingsAsk`) with Dependency Injection of the
//! words. Deviation: no per-row tooltip (no block of the catalog draws `fields-in-groups@1.0.0`); the word of the column `state` stands in
//! (card to C4 in the report of E2).

use std::path::Path;
use std::sync::Arc;

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_forms_layout::Layout;
use fs_settings::{EntryKind, EntryView, Raw, SettingsView};
use fs_types::{CommonSets, Surroundings};

use crate::described::Described;
use crate::feed::Want;
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::form_texts::{Reader, languages_of};
use crate::owner_filter::OwnerFilter;
use crate::records::Records;
use crate::sources::Sources;
use crate::view::Coded;

/// The type the rows carry (`type` of the `[[source]]`).
pub const DATA_TYPE: &str = "Setting";
/// The contract the description names for its source (`settings@>=0.1, <0.2`): the name part.
pub const CONTRACT: &str = "settings";
/// The MF2 key of the word every row carries in its column `state` (first stage: nothing is changeable).
pub const STATE_KEY: &str = "setting-state-readonly";

/// The answer of `app.settings` as the host asks for it (Port; the host answers with `fs_settings::SettingsAnswer::answer_for(owner, None)`; the filter below agrees with it).
pub trait SettingsAsk: Send + Sync {
    /// The groups with their entries; empty is valid.
    fn ask(&self) -> SettingsView;
}

impl<F: Fn() -> SettingsView + Send + Sync> SettingsAsk for F {
    fn ask(&self) -> SettingsView {
        self()
    }
}

/// The words of MF2 keys: `None` = no text (the key itself is shown).
pub type Say = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// The words of a description in `lang` (its `[[message]]`, else English).
#[must_use]
pub fn words_of(layout: &Layout, lang: &str) -> Say {
    let around = Surroundings::new(languages_of(lang), CommonSets::default());
    words_in(layout, &around)
}

/// The words of a description in the surroundings of a window (its languages and shared texts).
#[must_use]
pub fn words_in(layout: &Layout, around: &Surroundings) -> Say {
    let reader = Reader::new(layout, around);
    Arc::new(move |key| reader.said(key))
}

/// The text of the Raw default.
fn default_text(raw: &Raw, say: &dyn Fn(&str) -> String) -> String {
    match raw {
        Raw::Bool(true) => say("setting-yes"),
        Raw::Bool(false) => say("setting-no"),
        Raw::Int(i) => i.to_string(),
        Raw::Str(s) => s.clone(),
    }
}

/// The kind as a short word of the column `key` line: the limits are shown, nothing is invented.
fn limits(kind: &EntryKind) -> String {
    match kind {
        EntryKind::Whole { min, max } => format!(" ({min}..{max})"),
        EntryKind::Text { max_chars } => format!(" (max {max_chars})"),
        EntryKind::Choice { choices } => format!(
            " ({})",
            choices
                .iter()
                .map(|c| c.key.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        ),
        EntryKind::Flag | EntryKind::Language | EntryKind::Zone | EntryKind::Unknown => {
            String::new()
        }
    }
}

fn row_of(group: &str, e: &EntryView, say: &dyn Fn(&str) -> String) -> FormRow {
    let default = format!("{}{}", default_text(&e.default, say), limits(&e.kind));
    FormRow::of(&e.key, &[("label", &say(&e.label_key))])
        .with_values(
            "columns",
            &[("group", group), ("key", &e.key), ("default", &default)],
        )
        .with_values("state", &[("state", &say(STATE_KEY))])
}

/// The form `rows@1.0.0` of the answer: one row per entry, in the order of the answer; the heads are the three columns.
#[must_use]
pub fn form_of(view: &SettingsView, words: &Say) -> FormData {
    form_for(view, words, &OwnerFilter::All)
}

/// Like [`form_of`], but only the entries `filter` admits; a group without an admitted entry is not shown.
#[must_use]
pub fn form_for(view: &SettingsView, words: &Say, filter: &OwnerFilter) -> FormData {
    let say = |key: &str| words(key).unwrap_or_else(|| key.to_owned());
    let declared = ModuleForm {
        form: FormRef {
            name: "rows".to_owned(),
            major: 1,
            minor: 0,
        },
        data_type: DATA_TYPE.to_owned(),
        map: vec![
            ("items".to_owned(), vec!["items".to_owned()]),
            ("label".to_owned(), vec!["label".to_owned()]),
            (
                "columns".to_owned(),
                vec!["group".to_owned(), "key".to_owned(), "default".to_owned()],
            ),
            ("state".to_owned(), vec!["state".to_owned()]),
        ],
        fields: ["label", "group", "key", "default", "state"]
            .iter()
            .map(|f| ((*f).to_owned(), Basic::Text))
            .collect(),
    };
    let rows = view
        .groups
        .iter()
        .flat_map(|g| {
            let group = say(&g.label_key);
            g.entries
                .iter()
                .filter(|e| filter.admits(e))
                .map(|e| row_of(&group, e, &say))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut data = FormData::read_only(declared, rows);
    // no source number here: the host does not know which `[[source]]` of the window it serves (`source` 0 = every one of its own; a
    // `CompositeRecords` gives the rows the numbers of their part)
    DATA_TYPE.clone_into(&mut data.data_type);
    // the heads are words of the description (`channel-label`, `field-<name>`, see `head_words`), not of this adapter
    data.columns = [
        ("group", "group"),
        ("key", "key"),
        ("default", "default"),
        ("state", "state"),
    ]
    .iter()
    .map(|(k, n)| ((*k).to_owned(), (*n).to_owned()))
    .collect();
    data
}

/// The host side of the contract `settings`: it serves the answer of `app.settings` as the records of the form. `provider` is `settings`
/// (real answer; the window does not say "Sample data").
pub struct SettingsSources<A: SettingsAsk> {
    ask: A,
    words: Say,
    owner: OwnerFilter,
}

impl<A: SettingsAsk> SettingsSources<A> {
    /// A host that answers the contract `settings` with `ask`, worded by `words`.
    pub fn new(ask: A, words: Say) -> Self {
        Self {
            ask,
            words,
            owner: OwnerFilter::All,
        }
    }

    /// The same host for one owner (inside a program) or several: only their settings are served. Default `All` (fs-settings).
    #[must_use]
    pub fn only(mut self, owner: OwnerFilter) -> Self {
        self.owner = owner;
        self
    }

    /// A host whose rows speak the language of the SESSION (`session_locale`), the same the window uses for its title, menu and heads, so
    /// the caller cannot choose a different one; the words are the `[[message]]` of `layout`.
    pub fn for_session(ask: A, layout: &Layout) -> Self {
        let lang = crate::words::session_locale().primary().to_owned();
        Self::new(ask, words_of(layout, &lang))
    }

    fn records(&self, words: &Say) -> Arc<dyn Records> {
        Arc::new(FormRecords {
            provider: "settings".to_owned(),
            forms: vec![form_for(&self.ask.ask(), words, &self.owner)],
            ..FormRecords::default()
        })
    }
}

impl<A: SettingsAsk> Sources for SettingsSources<A> {
    fn connect(&self, range: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        if crate::sources::name_of(range) == CONTRACT {
            Ok(self.records(&self.words))
        } else {
            Err(Coded::new("host-notice-source-unknown")
                .with("contract", crate::sources::name_of(range)))
        }
    }

    fn connect_sample(
        &self,
        wants: &[Want],
        _described: &Described<'_>,
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        // the sample IS the answer of the fake or the real owner (no made-up settings): the words may come from the description itself
        let first = wants.first().map_or("", |w| w.range.as_str());
        self.connect(first, socket, running)
    }
}

#[cfg(test)]
mod tests;
