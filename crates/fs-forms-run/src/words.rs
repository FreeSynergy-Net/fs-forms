//! The words of the host: `MessageFormat` 2 files in German and English (ADR 0057), picked by the language of the session.
//!
//! Pattern: Factory over embedded `.mf2` files; a language without a file comes in English. The sentences of the plan's own codes
//! (`bind-error-*`, `accepts-error-*`, `layout-error-*`) belong to their crates; a code without a sentence here is shown as its code.

use std::sync::Once;

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{LanguageSetting, Locale, ProcessEnv, load_and_resolve};
use fs_types::LanguageChain;

/// The two language files; `fs_components_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("texts/de.mf2"),
    },
];

/// The words in `locale`.
#[must_use]
pub fn words(locale: &Locale) -> Mf2Texts {
    Mf2Texts::new(TEXTS, locale)
}

/// The language of this session, by the ONE chain of every program (`fs_components_words::resolve`): the setting shared by
/// all programs, then `FS_LANG`, `LC_ALL`, `LC_MESSAGES`, `LANGUAGE`, `LANG`, else English. A setting file that cannot be used
/// is said once and passed over.
#[must_use]
pub fn session_locale() -> Locale {
    static SAID: Once = Once::new();
    let shared = LanguageSetting::shared(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    );
    let supported: Vec<&str> = TEXTS.iter().map(|source| source.language).collect();
    let resolved = load_and_resolve(None, shared.as_ref(), &ProcessEnv, &supported);
    if !resolved.problems.is_empty() {
        SAID.call_once(|| {
            for problem in &resolved.problems {
                eprintln!("fs-forms-run: {problem}");
            }
        });
    }
    resolved.chosen.locale
}

/// The languages of this session, most wanted first: what the surroundings of a window are made of.
#[must_use]
pub fn session_languages() -> LanguageChain {
    crate::form_texts::languages_of(session_locale().as_str())
}
