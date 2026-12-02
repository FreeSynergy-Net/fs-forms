//! Tests of the adapter `settings_list`: the answer of `app.settings` (real `fs_settings` over a small catalog) becomes the rows of `rows@1.0.0`.
//!
//! Pattern: Specification (small checks over the rows).

use super::*;
use fs_settings::{CatalogFile, SettingsAnswer};

const CATALOG: &str = include_str!("../../tests/fixtures/settings/catalog.toml");

fn view() -> SettingsView {
    let file = CatalogFile::parse(CATALOG, "fs-starter").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

fn no_words() -> Say {
    Arc::new(|_| None)
}

#[test]
fn the_four_groups_become_rows_in_the_order_of_the_answer() {
    let f = form_of(&view(), &no_words());
    assert_eq!(f.declared.form.name, "rows");
    assert_eq!(f.data_type, DATA_TYPE);
    let keys: Vec<&str> = f.rows.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "fs.mcp.enabled",
            "fs.look.theme",
            "fs.look.zoom",
            "fs.open.when-open",
            "fs.rpc.single.ask"
        ]
    );
}

#[test]
fn a_missing_text_shows_its_key_and_nothing_is_made_up() {
    let f = form_of(&view(), &no_words());
    let first = &f.rows[0];
    assert_eq!(first.get("label"), Some("setting-label-fs-mcp-enabled"));
    assert_eq!(first.all("columns")[0], "setting-group-ai");
    assert_eq!(first.get("state"), Some(STATE_KEY));
}

#[test]
fn every_row_is_read_only() {
    let f = form_of(&view(), &no_words());
    assert!(f.may.is_empty() && f.commands.is_empty());
    assert!(
        f.rows
            .iter()
            .all(|r| r.may.is_empty() && r.get("state").is_some())
    );
}

#[test]
fn defaults_and_limits_are_shown_with_the_words_given() {
    let words: Say = Arc::new(|k| match k {
        "setting-yes" => Some("ja".into()),
        "setting-no" => Some("nein".into()),
        _ => None,
    });
    let f = form_of(&view(), &words);
    assert_eq!(f.rows[0].all("columns")[2], "nein");
    assert_eq!(f.rows[2].all("columns")[2], "100 (50..300)");
    assert_eq!(
        f.rows[3].all("columns")[2],
        "ask (ask | switch | tab | window)"
    );
}

#[test]
fn the_source_answers_only_the_contract_settings() {
    let host = SettingsSources::new(view, no_words());
    let ok = host.connect("settings@>=0.1, <0.2", None, Path::new("x"));
    assert!(ok.is_ok());
    let no = host.connect("groups@>=0.1, <0.2", None, Path::new("x"));
    assert!(no.is_err());
}

#[test]
fn an_empty_answer_is_a_valid_empty_list() {
    let f = form_of(&SettingsView::default(), &no_words());
    assert_eq!(f.rows.len(), 0);
}
