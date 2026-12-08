//! The words of the host a source scope may be written with (`all`, `selected-list`, `opened`), one object each, in ONE registry.
//! Who asks "is this a word of the host", "may it stand in braces", "what goes in its place" asks the registry; a new word is a new
//! object and one line in [`WORDS`].
//!
//! Pattern: Strategy ([`HostWord`], one object per word) with a Registry ([`WORDS`]).

use fs_components_core::page_scope::PageScope;
use fs_types::{BasicValue, Reference};

use crate::feed::{OPENED, SELECTED_LIST, Want};

/// What the host knows at the moment it fills a [`Want`] ([`Want::filled`]); a part it does not have leaves its words as they are.
#[derive(Clone, Copy, Default)]
pub struct HostFill<'a> {
    /// What the reader chose on the page.
    pub chosen: Option<&'a dyn PageScope>,
    /// The record the window was opened with (`--scope`).
    pub opened: Option<&'a Reference>,
}

/// Pattern: Strategy – one word of the host: how it may be written and what stands in its place.
pub(crate) trait HostWord: Sync {
    /// The word itself.
    fn word(&self) -> &'static str;

    /// It may stand in braces inside a template (`{word}`).
    fn in_braces(&self) -> bool {
        false
    }

    /// The plain word reads nothing until it is filled (so it is carried as [`Want::template`], never taken for "all").
    fn waits(&self) -> bool {
        false
    }

    /// Its value changes while the window is open: the want follows a choice and keeps its template for the next filling.
    fn follows(&self) -> bool {
        false
    }

    /// What goes in its place for `want` now (`""` = nothing is read); `None` = `host` cannot say, the want stays as it is.
    fn value(&self, want: &Want, host: &HostFill<'_>) -> Option<String>;
}

/// `all`: no scope, for good.
struct All;

impl HostWord for All {
    fn word(&self) -> &'static str {
        "all"
    }

    fn value(&self, _: &Want, _: &HostFill<'_>) -> Option<String> {
        None
    }
}

/// `selected-list`: the record the reader chose in the `select` or list of the page.
struct SelectedList;

impl HostWord for SelectedList {
    fn word(&self) -> &'static str {
        SELECTED_LIST
    }

    fn in_braces(&self) -> bool {
        true
    }

    fn follows(&self) -> bool {
        true
    }

    fn value(&self, want: &Want, host: &HostFill<'_>) -> Option<String> {
        let name = want.follows.as_deref()?;
        Some(host.chosen?.chosen(name).unwrap_or_default())
    }
}

/// `opened`: the record the window was opened with.
struct Opened;

impl HostWord for Opened {
    fn word(&self) -> &'static str {
        OPENED
    }

    fn in_braces(&self) -> bool {
        true
    }

    fn waits(&self) -> bool {
        true
    }

    fn value(&self, _: &Want, host: &HostFill<'_>) -> Option<String> {
        // the text of the wire: the scope a module is asked with
        host.opened.map(BasicValue::canonical)
    }
}

/// The registry: every word of the host.
const WORDS: &[&dyn HostWord] = &[&All, &SelectedList, &Opened];

/// The word of the host that `name` is.
pub(crate) fn named(name: &str) -> Option<&'static dyn HostWord> {
    WORDS.iter().copied().find(|w| w.word() == name)
}

/// The word a scope text is written with: the plain word, or a good template of it.
pub(crate) fn in_text(text: &str) -> Option<&'static dyn HostWord> {
    named(text).or_else(|| {
        WORDS
            .iter()
            .copied()
            .find(|w| w.in_braces() && crate::scope_template::is_of(text, w.word()))
    })
}

/// The word `want` is filled by: the one of its template; without a template, the one that follows a choice (a plain
/// `selected-list` is carried by [`Want::follows`] alone).
pub(crate) fn of(want: &Want) -> Option<&'static dyn HostWord> {
    match want.template.as_deref() {
        Some(text) => in_text(text),
        None => want
            .follows
            .as_ref()
            .and_then(|_| WORDS.iter().copied().find(|w| w.follows())),
    }
}
