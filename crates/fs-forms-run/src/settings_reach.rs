//! What a settings page covers: whose settings it shows, where a change would go, and which words name it. The place that opens the
//! page makes it ([`SettingsReach::everything`] in the settings program, [`SettingsReach::program`] inside a program); the page itself
//! never asks which of the two it is.
//!
//! Pattern: Value Object (Parameter Object).

use fs_forms_layout::Layout;
use fs_settings::{Owner, OwnerKind, ProgramName, WriteScope};

use crate::from_layout::said;
use crate::owner_filter::OwnerFilter;
use crate::view::{PlaceText, View};

/// Pattern: Value Object – whose settings a page shows, where a change goes, and which words name it.
#[derive(Clone, Debug)]
pub struct SettingsReach {
    owners: OwnerFilter,
    scope: WriteScope,
    /// The message keys of the description: the title of the page and the sentence of its empty state.
    title: &'static str,
    empty: &'static str,
}

impl SettingsReach {
    /// The settings program: all owners, [`WriteScope::Global`].
    #[must_use]
    pub fn everything() -> Self {
        Self {
            owners: OwnerFilter::All,
            scope: WriteScope::Global,
            title: "settings-title",
            empty: "settings-empty-text",
        }
    }

    /// Inside `program`: its own settings and those of its `modules`, [`WriteScope::Program`].
    #[must_use]
    pub fn program(program: ProgramName, modules: impl IntoIterator<Item = Owner>) -> Self {
        // a name that is no owner adds nothing: the list gets shorter, never `All`
        let own = Owner::new(OwnerKind::Program, program.as_str()).ok();
        Self {
            owners: OwnerFilter::Many(own.into_iter().chain(modules).collect()),
            scope: WriteScope::Program(program),
            title: "settings-title-program",
            empty: "settings-empty-text-program",
        }
    }

    /// Where a change made on this page goes.
    #[must_use]
    pub fn scope(&self) -> &WriteScope {
        &self.scope
    }

    pub(crate) fn owners(&self) -> &OwnerFilter {
        &self.owners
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
