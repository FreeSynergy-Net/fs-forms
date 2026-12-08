//! The style of the window. A description names a style (`style = "default"`) or says nothing; `default` means "the style set
//! for the program" (ADR 0097 E2): the host asks a [`StyleSource`] for it, the setting of the program (today the argument
//! `--style`, later the setting service), with `admin` as the preset. A name is a built-in style or an installed theme. The style
//! is asked at EVERY drawing, not once at start: a change of the setting shows in the next drawing, no restart.
//!
//! Pattern: Port (`StyleSource`) with a cell as the adapter.

use std::sync::{PoisonError, RwLock};

use fs_components_styles::{ChosenStyle, StyleId, StyleName};

use crate::looks::Looks;

/// The word of a description that means "the style set for the program".
pub const DEFAULT_STYLE: &str = "default";

/// Where the style set for the program comes from.
pub trait StyleSource: Send + Sync {
    /// The style set for the program now.
    fn current(&self) -> ChosenStyle;
}

/// A style that can be changed while the window runs (the adapter of the setting; also used by tests).
#[derive(Debug)]
pub struct StyleCell(RwLock<ChosenStyle>);

impl StyleCell {
    /// A cell holding `style`.
    #[must_use]
    pub fn new(style: impl Into<ChosenStyle>) -> Self {
        Self(RwLock::new(style.into()))
    }

    /// Change the style set for the program; the next drawing shows it.
    pub fn set(&self, style: impl Into<ChosenStyle>) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = style.into();
    }
}

impl Default for StyleCell {
    /// The preset: `admin`.
    fn default() -> Self {
        Self::new(StyleId::Admin)
    }
}

impl StyleSource for StyleCell {
    fn current(&self) -> ChosenStyle {
        *self.0.read().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The word of a description when it names a style of its own.
fn own_word(description: Option<&str>) -> Option<&str> {
    description
        .map(str::trim)
        .filter(|w| !w.is_empty() && *w != DEFAULT_STYLE)
}

/// The style a description names for itself, if it is built in or installed.
pub(crate) fn described(looks: &Looks, description: Option<&str>) -> Option<ChosenStyle> {
    let name = StyleName::parse(own_word(description)?)?;
    looks.style(&name).map(|f| f.style)
}

/// The style a description gets: its own when it names one that is there, else the style set for the program (also for a name
/// that is no style; the host says so: [`unknown`]).
#[must_use]
pub fn resolve(description: Option<&str>, program: ChosenStyle) -> ChosenStyle {
    described(&Looks::of_machine(), description).unwrap_or(program)
}

/// The name in a description that is neither `default` nor a style that is there.
#[must_use]
pub fn unknown(description: Option<&str>) -> Option<&str> {
    own_word(description).filter(|_| described(&Looks::of_machine(), description).is_none())
}

#[cfg(test)]
mod tests {
    use super::{StyleCell, StyleSource, resolve, unknown};
    use fs_components_styles::{ChosenStyle, StyleId};

    #[test]
    fn default_is_the_style_set_for_the_program_and_a_name_is_that_style() {
        let apple = ChosenStyle::from(StyleId::Apple);
        for word in [None, Some(""), Some("default"), Some(" default ")] {
            assert_eq!(resolve(word, apple), apple, "{word:?}");
        }
        assert_eq!(resolve(Some("windows"), apple), StyleId::Windows.into());
        assert_eq!(resolve(Some("no-such"), apple), apple);
    }

    #[test]
    fn only_a_word_that_is_no_style_is_unknown() {
        assert_eq!(unknown(Some("no-such")), Some("no-such"));
        for word in [None, Some(""), Some("default"), Some("apple")] {
            assert_eq!(unknown(word), None, "{word:?}");
        }
    }

    #[test]
    fn the_cell_holds_every_style_and_the_preset_is_admin() {
        assert_eq!(StyleCell::default().current(), StyleId::Admin.into());
        let cell = StyleCell::default();
        for id in StyleId::ALL {
            cell.set(id);
            assert_eq!(cell.current(), id.into());
        }
    }
}
