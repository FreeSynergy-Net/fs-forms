//! The names of the parts of ONE window. Blinc matches the parts of a drawing by these names; two windows of one description in one
//! process must not share them.
//!
//! Pattern: Value Object (the mark of a window; the window holds it in its `Ctx`, its pages ask it for every name). It keeps no
//! register, so a closed window leaves nothing behind.

use std::sync::atomic::{AtomicU64, Ordering};

/// The next mark: `AppWidget` keeps its own number to itself, so the mark is counted here.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// Pattern: Value Object - the part names of one window; `default` is the mark of a new window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PartNames(u64);

impl Default for PartNames {
    fn default() -> Self {
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl PartNames {
    /// The name of the part `elem` drawn as `kind` in this window.
    pub(crate) fn of(self, elem: &str, kind: &str) -> String {
        format!("part:{}:{elem}:{kind}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::PartNames;

    #[test]
    fn two_windows_of_one_description_name_their_parts_apart_and_one_window_stays_the_same() {
        let (one, two) = (PartNames::default(), PartNames::default());
        let page_of_one = one;
        assert_eq!(one.of("a", "grid"), page_of_one.of("a", "grid"));
        assert_ne!(one.of("a", "grid"), two.of("a", "grid"));
    }
}
