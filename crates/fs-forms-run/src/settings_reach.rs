//! What a settings page covers: whose settings it shows, whether it may change them, and which words name it. The place that opens the
//! page makes it ([`SettingsReach::everything`] in the settings program, [`SettingsReach::program`] inside a program); the page itself
//! never asks which of the two it is.
//!
//! The owners are a filter of what is SHOWN, not a right: the rights are the ones of the door of the settings module. That door writes
//! for all programs, so a page inside a program offers no change at all until a call says which program makes it.
//!
//! Pattern: Value Object (Parameter Object) with a Strategy ([`ChangeRule`]) for "may this page change?".

use std::fmt;

use fs_forms_layout::Layout;
use fs_settings::{Owner, OwnerKind, ProgramName, WriteScope};

use crate::from_layout::said;
use crate::owner_filter::OwnerFilter;
use crate::view::{ActionView, PlaceText, View};

/// Pattern: Strategy – what a page does with the commands the module offers.
pub(crate) trait ChangeRule: fmt::Debug + Send + Sync {
    /// Whether a command may leave this page.
    fn sends(&self) -> bool;
    /// The message key of the state of a row the module gives no reason for; `layer` is where the value of the row comes from
    /// (`default`, `system`, `person` ...), when the row says it.
    fn silent_state(&self, layer: Option<&str>) -> Option<String>;
    /// The actions of the description that stay.
    fn keep(&self, actions: &mut Vec<ActionView>);
}

/// The settings program: a row offers exactly what the module says it may; a row without a reason says where its value comes from.
#[derive(Debug)]
struct ChangedHere;

impl ChangeRule for ChangedHere {
    fn sends(&self) -> bool {
        true
    }
    fn silent_state(&self, layer: Option<&str>) -> Option<String> {
        layer.map(|l| format!("setting-layer-{}", crate::word_key::word_key(l)))
    }
    fn keep(&self, _actions: &mut Vec<ActionView>) {}
}

/// Inside a program, or in a window the host granted nothing: reading only, and the row says where the change is made.
#[derive(Debug)]
struct ChangedElsewhere;

impl ChangeRule for ChangedElsewhere {
    fn sends(&self) -> bool {
        false
    }
    fn silent_state(&self, _layer: Option<&str>) -> Option<String> {
        Some("setting-reason-in-settings".to_owned())
    }
    fn keep(&self, actions: &mut Vec<ActionView>) {
        actions.clear();
    }
}

/// Pattern: Value Object – whose settings a page shows, where a change goes, and which words name it.
#[derive(Clone, Debug)]
pub struct SettingsReach {
    owners: OwnerFilter,
    scope: WriteScope,
    rule: &'static dyn ChangeRule,
    /// The message keys of the description: the title of the page and the sentence of its empty state.
    title: &'static str,
    empty: &'static str,
}

impl SettingsReach {
    /// The settings program: all owners, [`WriteScope::Global`], changes are made here.
    #[must_use]
    pub fn everything() -> Self {
        Self {
            owners: OwnerFilter::All,
            scope: WriteScope::Global,
            rule: &ChangedHere,
            title: "settings-title",
            empty: "settings-empty-text",
        }
    }

    /// All owners, nothing can be changed: a settings page nobody with the right to say so granted more.
    #[must_use]
    pub fn read_only() -> Self {
        Self {
            rule: &ChangedElsewhere,
            ..Self::everything()
        }
    }

    /// Inside `program`: its own settings and those of its `modules`, [`WriteScope::Program`]; read only.
    #[must_use]
    pub fn program(program: ProgramName, modules: impl IntoIterator<Item = Owner>) -> Self {
        // a name that is no owner adds nothing: the list gets shorter, never `All`
        let own = Owner::new(OwnerKind::Program, program.as_str()).ok();
        Self {
            owners: OwnerFilter::Many(own.into_iter().chain(modules).collect()),
            scope: WriteScope::Program(program),
            rule: &ChangedElsewhere,
            title: "settings-title-program",
            empty: "settings-empty-text-program",
        }
    }

    /// Where a change made for this page goes.
    #[must_use]
    pub fn scope(&self) -> &WriteScope {
        &self.scope
    }

    pub(crate) fn owners(&self) -> &OwnerFilter {
        &self.owners
    }

    pub(crate) fn rule(&self) -> &'static dyn ChangeRule {
        self.rule
    }

    /// Words `view` with the messages of `layout`: the title (`{$program}` is the program of the id `caller`) and the sentence below
    /// the title of the empty state. A message the description does not have leaves what it says.
    pub(crate) fn word(&self, view: &mut View, layout: &Layout, lang: &str, caller: &str) {
        if let Some(title) = said(layout, self.title, lang) {
            view.title = crate::title_word::fill_program(&title, caller);
        }
        if let Some(sentence) = said(layout, self.empty, lang) {
            for place in view.places_mut() {
                if place.block == "empty-state" {
                    place.text = Some(PlaceText::new(sentence.clone()));
                }
            }
        }
    }
}
