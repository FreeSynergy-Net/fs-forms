//! The looks installed on this machine (styles, icon sets, sound sets), asked by name.
//!
//! Pattern: Facade over two `ThemeRegistry`s (our theme folders; the folders of the Sound Theme Specification). The host holds no
//! list of names: what is installed is what can be chosen, and a new look needs no change here.

use fs_components_sound::FolderSource;
use fs_components_styles::{
    ChosenStyle, Found, StyleName, ThemeKind, ThemeRef, ThemeRegistry, default_registry,
};

/// What can be chosen by name.
pub struct Looks {
    themes: Box<dyn ThemeRegistry>,
    sounds: Box<dyn ThemeRegistry>,
}

impl Looks {
    /// The looks of these two sources (a test gives folders of its own).
    #[must_use]
    pub fn of(themes: Box<dyn ThemeRegistry>, sounds: Box<dyn ThemeRegistry>) -> Self {
        Self { themes, sounds }
    }

    /// The looks of this machine: the system's theme folder and the user's, and the sound themes of the XDG data folders.
    #[must_use]
    pub fn of_machine() -> Self {
        Self::of(
            Box::new(default_registry()),
            Box::new(FolderSource::from_environment()),
        )
    }

    /// The style of this name (built-in or installed), with what its theme file made the reader say.
    #[must_use]
    pub fn style(&self, name: &StyleName) -> Option<Found> {
        ChosenStyle::find(&*self.themes, name)
    }

    /// The style `word` names, or the sentence that lists what there is.
    ///
    /// # Errors
    /// The sentence for the person.
    pub fn style_named(&self, word: &str) -> Result<StyleName, String> {
        StyleName::parse(word)
            .filter(|n| self.style(n).is_some())
            .ok_or_else(|| {
                let known: Vec<String> = StyleName::all(&*self.themes)
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                format!("--style wants one of {}, not {word}", known.join(", "))
            })
    }

    /// The installed icon set `word` names.
    ///
    /// # Errors
    /// The sentence for the person, with the installed sets.
    pub fn icon_set_named(&self, word: &str) -> Result<ThemeRef, String> {
        set_named(&*self.themes, ThemeKind::IconSet, "--icon-set", word)
    }

    /// The installed sound set `word` names.
    ///
    /// # Errors
    /// The sentence for the person, with the installed sets.
    pub fn sound_set_named(&self, word: &str) -> Result<ThemeRef, String> {
        set_named(&*self.sounds, ThemeKind::Sound, "--sound-set", word)
    }
}

fn set_named(
    registry: &dyn ThemeRegistry,
    kind: ThemeKind,
    option: &str,
    word: &str,
) -> Result<ThemeRef, String> {
    let known = registry.names(kind);
    if known.iter().any(|n| n == word) {
        Ok(ThemeRef::any(word.to_owned()))
    } else if known.is_empty() {
        Err(format!("{option}: no set is installed, so not {word}"))
    } else {
        Err(format!(
            "{option} wants one of {}, not {word}",
            known.join(", ")
        ))
    }
}
