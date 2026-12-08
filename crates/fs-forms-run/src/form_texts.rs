//! The texts of one description as objects: one key, all its languages inside; the reader answers for the surroundings of the
//! window. A key with no text of its own that is the name of a shared text (`common.new`) is answered by the shared set: the
//! description points to it and never copies it.
//!
//! Pattern: Chain of Responsibility (the description's own text, then the shared text of that name) over the Value Object
//! `Translated` of `fs-types`. A switch of the language builds new [`Surroundings`]; nothing here is looked up by language.

use std::collections::BTreeMap;

use fs_forms_layout::Layout;
use fs_types::{
    BasicValue, Fallback, Language, LanguageChain, ObjectName, Ref, Shown, Surroundings,
    TextObject, Translated,
};

/// The key a part of a description asks its words by (`menu-new`), or the name of a shared text (`common.new`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextKey(String);

impl TextKey {
    /// The key as the description writes it.
    #[must_use]
    pub fn new(written: &str) -> Self {
        Self(written.to_owned())
    }

    /// As written, for the outer edge only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The shared text this key names, when it is a name (`namespace.path`).
    fn shared(&self) -> Option<Ref<TextObject>> {
        ObjectName::parse(&self.0).ok().map(Ref::new)
    }
}

/// The words of a text in one language as a person reads them: a stand-in until TX-2 (`Message`/`Said`) lands, replaced
/// in TX-4c.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormWords(String);

impl FormWords {
    /// As text, for the component that draws it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A text a reader did not get in the language they asked for: the input of the list of missing translations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Untranslated {
    /// Which text.
    pub key: TextKey,
    /// What was wanted and what was shown.
    pub fallback: Fallback,
}

/// The texts of one description, one per key, all languages inside.
#[derive(Clone, Debug, Default)]
pub struct FormTexts(BTreeMap<TextKey, Translated<FormWords>>);

impl FormTexts {
    /// The texts `layout` brings (a checked description: its languages are well formed).
    #[must_use]
    pub fn of(layout: &Layout) -> Self {
        let mut texts: BTreeMap<TextKey, Translated<FormWords>> = BTreeMap::new();
        for m in &layout.doc().messages {
            if let Ok(language) = Language::parse(&m.v.lang) {
                texts
                    .entry(TextKey::new(&m.v.key))
                    .or_default()
                    .set(Some(language), FormWords(m.v.message.clone()));
            }
        }
        Self(texts)
    }

    /// The keys the description brings words for.
    pub fn keys(&self) -> impl Iterator<Item = &TextKey> {
        self.0.keys()
    }

    /// The text of `key` for these surroundings, and how it was chosen; missing = neither the description nor the shared
    /// set has it (the caller shows the key, never a blank).
    #[must_use]
    pub fn show(&self, key: &TextKey, around: &Surroundings) -> Shown<FormWords> {
        if let Some(own) = self.0.get(key) {
            return own.show(around.languages()).map(Clone::clone);
        }
        match key.shared() {
            Some(shared) => shared
                .find(around)
                .show(around)
                .map(|text| FormWords(text.canonical())),
            None => Shown::missing(),
        }
    }

    /// The texts of the description that fell back for this reader.
    #[must_use]
    pub fn untranslated(&self, around: &Surroundings) -> Vec<Untranslated> {
        self.0
            .keys()
            .filter_map(|key| {
                let fallback = self.show(key, around).fallback()?.clone();
                Some(Untranslated {
                    key: key.clone(),
                    fallback,
                })
            })
            .collect()
    }
}

/// The chain of a reader of `lang`, with English behind it (ADR 0057: the language every text has).
#[must_use]
pub fn languages_of(lang: &str) -> LanguageChain {
    let english = fs_components_words::Locale::english();
    LanguageChain::new(
        [lang, english.as_str()]
            .into_iter()
            .filter_map(|tag| Language::parse(tag).ok())
            .collect(),
    )
}

/// Pattern: Facade – the texts of a description told to one reader (what the view builder asks).
#[derive(Clone, Debug)]
pub(crate) struct Reader {
    texts: FormTexts,
    around: Surroundings,
}

impl Reader {
    pub(crate) fn new(layout: &Layout, around: &Surroundings) -> Self {
        Self {
            texts: FormTexts::of(layout),
            around: around.clone(),
        }
    }

    /// The sentence of `key`; `None` when there is none (never the key).
    pub(crate) fn said(&self, key: &str) -> Option<String> {
        let shown = self.texts.show(&TextKey::new(key), &self.around);
        shown.into_value().map(|s| s.0)
    }

    /// The sentence of `key`, else the key itself (a visible gap, not a blank).
    pub(crate) fn text(&self, key: &str) -> String {
        self.said(key).unwrap_or_else(|| key.to_owned())
    }

    pub(crate) fn texts(&self) -> &FormTexts {
        &self.texts
    }

    /// The primary subtag of the reader's first language (the words of the host exist per primary subtag).
    pub(crate) fn primary(&self) -> String {
        let tag = self.around.languages().first().canonical();
        tag.split('-').next().unwrap_or_default().to_owned()
    }
}

#[cfg(test)]
mod tests;
