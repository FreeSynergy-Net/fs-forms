//! Tests: every key of the board has a sentence in both languages.
//!
//! Pattern: none (tests).

use super::*;
use crate::words::words;
use fs_components_kanban::WORD_KEYS;

#[test]
fn every_key_of_the_board_has_a_sentence_in_both_languages_never_its_raw_key() {
    for lang in ["en", "de"] {
        let locale = Locale::from_posix(lang).expect("a locale");
        let said = kanban_words(&words(&locale), &locale, &[]);
        // plus the host's refusal sentences, for the codes the board has no word of its own for
        let reasons = crate::overlays_port::reasons(&words(&locale)).count();
        assert_eq!(said.len(), WORD_KEYS.len() + CHANNEL_KEYS.len() + reasons);
        for key in WORD_KEYS.iter().chain(CHANNEL_KEYS) {
            let text = &said[*key];
            assert!(
                !text.is_empty()
                    && text != key
                    && text != &crate::word_key::word_key(key)
                    && !text.contains("kanban")
                    && !text.contains("channel"),
                "{lang}: `{key}` shows raw as `{text}`"
            );
        }
    }
}
