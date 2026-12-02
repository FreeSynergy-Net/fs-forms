//! Which owners' settings a list shows (the form `settings`, E3). The same form is called twice: inside a program with the owner of that
//! program (only ITS settings), in fs-settings with `All`. Question 61 is answered (user, 02.12.): a program window shows `program.<name>`
//! and does NOT mix in `module.*`; `fs.*` and `theme.*` are global and belong in fs-settings. The filter stays a parameter, the caller builds it.
//!
//! The owner is read from the KEY: `fs_settings` writes every key as `<prefix>.<owner>.<local>` and its catalog check refuses a key outside
//! its owner (`catalog-invalid`, cause `owner`), so the key carries the owner; `EntryView` has no owner field of its own.
//!
//! Pattern: Specification (a value that says "this entry belongs to the list"); the variants are the strategies, `Many` composes them.

use fs_settings::{EntryView, Owner};

/// Whose settings the list shows. Default: everyone's (`All`, the list of fs-settings).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum OwnerFilter {
    /// Every entry of the answer.
    #[default]
    All,
    /// Only the entries of this owner (`program.tasks.*`).
    Owner(Owner),
    /// The entries of any of these owners (reserved for "more than one", e.g. a program and its modules); an empty list shows nothing.
    Many(Vec<Owner>),
}

impl OwnerFilter {
    /// Whether the entry belongs to the list.
    #[must_use]
    pub fn admits(&self, entry: &EntryView) -> bool {
        match self {
            Self::All => true,
            Self::Owner(o) => owns(o, &entry.key),
            Self::Many(list) => list.iter().any(|o| owns(o, &entry.key)),
        }
    }

    /// The owner that names the window ("Settings - Tasks"): only a single owner does; `All` and `Many` have the general title.
    #[must_use]
    pub fn single(&self) -> Option<&Owner> {
        match self {
            Self::Owner(o) => Some(o),
            Self::All | Self::Many(_) => None,
        }
    }
}

/// `key` is `<prefix>.<name>.<local>` of `owner` (the dot after the name matters: `tasks` does not own `tasks-extra.x`).
fn owns(owner: &Owner, key: &str) -> bool {
    key.strip_prefix(owner.kind().prefix())
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|r| r.strip_prefix(owner.name()))
        .is_some_and(|r| r.starts_with('.'))
}
