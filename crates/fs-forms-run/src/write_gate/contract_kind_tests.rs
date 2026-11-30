//! Tests: the words of a parameter outside the art list (`date`, `time-of-day`, `multiline`, `bool`) are drawn by their own kind of
//! field; `title`, `location` and unknown words stay a text.
//!
//! Pattern: none (tests). Mutants (by hand, red): an arm mapped to the wrong kind; an unknown word not a text.

use fs_components_core::ask::AskKind;
use fs_components_core::form_write::{FormWrite, Gesture};

use super::contract_tests::{cmd, fields, gate_of, typed};
use crate::command_params::ParamKind;

#[test]
fn the_words_outside_the_art_list_are_drawn_by_their_own_kind_and_the_rest_stays_a_text() {
    let words = [
        ("date", AskKind::Date),
        ("time-of-day", AskKind::Time),
        ("multiline", AskKind::Multiline),
        ("bool", AskKind::Flag),
        ("title", AskKind::Text),
        ("location", AskKind::Text),
        ("colour", AskKind::Text),
    ];
    let params = words
        .iter()
        .map(|(w, _)| typed(w, Some(ParamKind::Other((*w).into()))))
        .collect();
    let (g, _) = gate_of(vec![cmd("x.edit", params)], &[], "menu", "x.edit");
    let ask = g
        .ask_of(Gesture::menu_entry("x.edit"), Some("k"))
        .unwrap()
        .unwrap();
    for ((word, want), field) in words.iter().zip(fields(&ask)) {
        assert_eq!(&field.kind, want, "the word `{word}`");
    }
    assert_eq!(fields(&ask).len(), words.len());
}
