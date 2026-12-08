//! The words a module brings (its `catalog/texts/`), and the one rule that puts them behind the words of the host: what `ctx.say` answers.
//!
//! Pattern: Chain of Responsibility (the host's words ask first, the module's words second, the key itself last; the chain is the
//! existing `fs_components_words::Fallback`) behind the Port [`ModuleWords`]. The host never reads a module's files (the starter
//! does, `Mf2Texts::from_packed`), it is handed the words.

// `Fallback` is deprecated since fs-components 0.5.4; its replacement (text objects, `Readable::read`) is a port of its own, not this pin.
#![expect(
    deprecated,
    reason = "Fallback until the module words are text objects"
)]

use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;

use fs_components_words::{Args, Fallback, Locale, Said, TextId, Words};

/// Pattern: Port + Factory Method – the words of a connected module, made per language (`in_locale`); ADR 0057: the module's own
/// `texts/`, ids like `person.emails`.
pub trait ModuleWords: Send + Sync + Debug {
    /// The words of the module for `locale` (a language the module has no file for answers in its own fallback language).
    fn in_locale(&self, locale: &Locale) -> Arc<dyn Words>;
}

/// The sentences the host has, by key (a key it lacks is missing, so the next in the chain asks).
struct HostWords(HashMap<String, String>);

impl Words for HostWords {
    fn say(&self, id: &TextId, _args: &Args) -> Said {
        self.0
            .get(id.as_str())
            .map_or_else(|| Said::missing(id), |text| Said::found(id, text.clone()))
    }
}

/// The words of the module, or none (every key missing).
struct Brought(Option<Arc<dyn Words>>);

impl Words for Brought {
    fn say(&self, id: &TextId, args: &Args) -> Said {
        self.0
            .as_ref()
            .map_or_else(|| Said::missing(id), |w| w.say(id, args))
    }
}

/// The sentence of a key: the sentences of the host (by key), else the module's words, else the key.
pub(crate) struct SayChain(Fallback<HostWords, Brought>);

impl SayChain {
    pub(crate) fn new(host: HashMap<String, String>, module: Option<Arc<dyn Words>>) -> Self {
        Self(Fallback::new(HostWords(host), Brought(module)))
    }

    /// The sentence of `key` filled with `args` (a message of the module with a variable only exists WITH its value).
    pub(crate) fn sentence_with(&self, key: &str, args: &Args) -> String {
        self.0.say(&TextId::new(key), args).text().to_owned()
    }
}

impl SayWith for SayChain {
    fn say_with(&self, key: &str, args: &Args) -> String {
        self.sentence_with(key, args)
    }
}

/// Pattern: Adapter (extends the `Say` of the components, which knows no variables) – a key turned into text, with or without the
/// values the message names. A plain `Fn(&str) -> String` is one that ignores the values.
pub trait SayWith: Send + Sync {
    /// The text for `key` filled with `args`; a missing one comes back as the key.
    fn say_with(&self, key: &str, args: &Args) -> String;

    /// The text for `key` without values.
    fn say(&self, key: &str) -> String {
        self.say_with(key, &Args::new())
    }
}

impl<F: Fn(&str) -> String + Send + Sync> SayWith for F {
    fn say_with(&self, key: &str, _args: &Args) -> String {
        self(key)
    }
}

#[cfg(test)]
mod tests;
