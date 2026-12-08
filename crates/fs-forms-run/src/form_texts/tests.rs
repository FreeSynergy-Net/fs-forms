//! The texts of a description answer for the reader: own rows, shared names, fallbacks, the view of a window.
//!
//! Pattern: Test Fixture (one description file, one shared set, readers of several languages).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_types::{
    BasicValue, CommonSet, CommonSets, Language, ObjectName, Surroundings, Text, TextObject,
    Translated, Used,
};

use super::{FormTexts, TextKey, languages_of};
use crate::{view_for, view_of};

const FILE: &str = include_str!("../../tests/fixtures/texts/form.toml");

fn layout(file: &str) -> Layout {
    let doc = read_layout(&mut file.as_bytes(), Path::new("form.toml"), Format::Toml);
    let checked = doc
        .expect("the fixture reads")
        .check(&OpenCatalog, &Limits::declared());
    checked.expect("the fixture is sound")
}

fn texts() -> FormTexts {
    FormTexts::of(&layout(FILE))
}

fn shared() -> CommonSets {
    let mut line: Translated<Text> = Translated::default();
    for (tag, word) in [("en", "Delete"), ("de", "Löschen")] {
        line.set(
            Some(Language::parse(tag).unwrap()),
            Text::parse(word).unwrap(),
        );
    }
    let mut set = CommonSet::default();
    set.add(TextObject::new(
        ObjectName::parse("common.delete").unwrap(),
        line,
    ))
    .unwrap();
    CommonSets::default().with(set)
}

fn around(lang: &str) -> Surroundings {
    Surroundings::new(languages_of(lang), shared())
}

fn word(key: &str, lang: &str) -> Option<String> {
    let shown = texts().show(&TextKey::new(key), &around(lang));
    shown.into_value().map(|s| s.as_str().to_owned())
}

#[test]
fn one_text_row_answers_in_every_language_it_carries() {
    assert_eq!(word("menu-event", "de").as_deref(), Some("Termin"));
    assert_eq!(word("menu-event", "de-AT").as_deref(), Some("Termin"));
    assert_eq!(word("menu-event", "en").as_deref(), Some("Event"));
    // a reader whose language the text lacks gets English, not the first language of the row
    assert_eq!(word("menu-event", "fr").as_deref(), Some("Event"));
    // the old spelling of one row per language still reads
    assert_eq!(word("app-title", "de").as_deref(), Some("Kalender"));
}

#[test]
fn a_key_that_is_the_name_of_a_shared_text_is_answered_by_the_shared_set() {
    assert_eq!(word("common.delete", "de").as_deref(), Some("Löschen"));
    assert_eq!(word("common.delete", "en").as_deref(), Some("Delete"));
    assert_eq!(word("common.unknown", "de"), None);
    assert_eq!(word("no-such-key", "de"), None);
}

#[test]
fn a_fallback_is_told_and_listed() {
    let shown = texts().show(&TextKey::new("only-english"), &around("de"));
    assert!(matches!(shown.used(), Used::Fallback(_)), "{shown:?}");
    let missing = texts().untranslated(&around("de"));
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert_eq!(missing[0].key.as_str(), "only-english");
    assert_eq!(missing[0].fallback.wanted().canonical(), "de");
    assert_eq!(missing[0].fallback.used().canonical(), "en");
    assert_eq!(texts().untranslated(&around("en")), Vec::new());
}

#[test]
fn the_view_of_a_window_takes_its_language_and_its_shared_texts() {
    let named = layout(&FILE.replace("title = \"app-title\"", "title = \"common.delete\""));
    assert_eq!(view_for(&named, &around("de")).title, "Löschen");
    assert_eq!(view_for(&named, &around("en")).title, "Delete");
    // without a shared set the name shows, never a blank
    assert_eq!(view_of(&named, "de").title, "common.delete");
    assert_eq!(view_of(&layout(FILE), "de-AT").title, "Kalender");
}
