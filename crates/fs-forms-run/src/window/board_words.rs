//! The words the board and the member list ask for by key.
//!
//! Pattern: Adapter (MF2 files in, a map key to sentence out).

use fs_components_kanban::{WORD_KEYS, WORD_TEXTS, word_id};
use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, Locale, TextId, Words};

/// The head of a column of the member list, by channel (the words come from the MF2 files, `host-channel-*`).
pub(super) const CHANNEL_KEYS: &[&str] = &["channel.label", "channel.role", "channel.level"];

/// The sentence of each key the board asks for: the words of the board come from its own port (`WORD_KEYS`, `WORD_TEXTS`), the
/// heads of the member list from the host's files (MF2 ids carry a hyphen where the key has a dot).
pub(super) fn kanban_words(
    texts: &Mf2Texts,
    locale: &Locale,
    heads: &[(String, String)],
) -> std::collections::HashMap<String, String> {
    let board = Mf2Texts::new(WORD_TEXTS, locale);
    // only the sentences the host HAS: a key it lacks is left to the words of the module (`SayChain`)
    let from = |t: &Mf2Texts, k: &str| {
        let said = t.say(&TextId::new(word_id(k)), &Args::new());
        said.is_found()
            .then(|| (k.to_owned(), said.text().to_owned()))
    };
    WORD_KEYS
        .iter()
        .filter_map(|k| from(&board, k))
        .chain(CHANNEL_KEYS.iter().filter_map(|k| from(texts, k)))
        .chain(crate::overlays_port::reasons(texts))
        // the words of the description come last: they win over the host defaults (`collect` keeps the later one)
        .chain(heads.iter().cloned())
        .collect()
}
