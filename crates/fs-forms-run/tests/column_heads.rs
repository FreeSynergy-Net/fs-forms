//! The heads of a list come from the description: its messages `channel-<channel>` and `field-<field>` reach the view (in the language
//! asked, else English), and every field of a form is asked as `field.<name>` so the chain of words can answer it; a description
//! without such words gives none (nothing of the generator is made up).
//!
//! Pattern: Characterization test (the facts of the wiring, stated once).

mod sample_source;

use std::path::{Path, PathBuf};

use fs_forms_run::{Config, FileLink, LayoutLink, input_of, open_described, words};
use sample_source::Derived;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn heads(lang: &str, file: PathBuf) -> Vec<(String, String)> {
    FileLink::new(file, lang)
        .resolve("", "")
        .expect("the description reads")
        .heads
}

fn get<'a>(heads: &'a [(String, String)], key: &str) -> Option<&'a str> {
    heads
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn the_messages_of_the_description_become_the_heads_in_the_language_asked() {
    let list = fixture("tests/fixtures/heads/list.toml");
    let en = heads("en", list.clone());
    assert_eq!(get(&en, "channel.label"), Some("Name"));
    assert_eq!(get(&en, "field.columns"), Some("Created"));
    assert_eq!(get(&en, "field.state"), Some("State"));
    let de = heads("de", list);
    assert_eq!(get(&de, "channel.label"), Some("Bezeichnung"));
    // no German word for the column: the English one, never the key
    assert_eq!(get(&de, "field.columns"), Some("Created"));
}

#[test]
fn a_description_without_head_words_gives_none() {
    assert_eq!(
        heads("en", fixture("tests/fixtures/package/forms/list.toml")),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn every_field_of_the_list_is_asked_as_field_name() {
    let file = fixture("tests/fixtures/heads/list.toml");
    let c = Config {
        description: Some(file.clone()),
        sample_data: true,
        ..Config::default()
    };
    let loaded = FileLink::new(file, "en").load("", "").expect("read");
    let layout = Some(loaded.layout);
    let texts = words(&fs_components_words::Locale::english());
    let o = open_described(
        &c,
        &loaded.view,
        layout.as_ref(),
        &texts,
        Path::new("x"),
        &Derived,
    );
    let forms = o.records.forms();
    let rows = forms
        .iter()
        .find(|f| f.declared.form.name == "rows")
        .expect("rows");
    let input = input_of(rows);
    let labels: Vec<String> = input
        .channels
        .iter()
        .flat_map(|c| c.fields.iter().map(|f| f.label.clone()))
        .collect();
    assert_ne!(labels, Vec::<String>::new());
    for (channel, f) in input
        .channels
        .iter()
        .flat_map(|c| c.fields.iter().map(move |f| (&c.name, f)))
    {
        assert_eq!(f.label, format!("field.{}", f.name), "{channel}");
    }
}

#[test]
fn an_empty_sentence_is_no_head_the_name_stays() {
    let en = heads("en", fixture("tests/fixtures/heads/list.toml"));
    assert_eq!(get(&en, "field.blank"), None);
}
