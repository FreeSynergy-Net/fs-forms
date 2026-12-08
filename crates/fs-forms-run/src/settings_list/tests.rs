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

const PROGRAMS: &str = include_str!("../../tests/fixtures/settings/catalog-programs.toml");

fn mixed() -> SettingsView {
    let file = CatalogFile::parse(PROGRAMS, "mixed").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

fn keys_of(f: &FormData) -> Vec<String> {
    f.rows.iter().map(|r| r.key.clone()).collect()
}

fn tasks() -> OwnerFilter {
    OwnerFilter::Owner(fs_settings::Owner::new(fs_settings::OwnerKind::Program, "tasks").unwrap())
}

#[test]
fn without_a_filter_every_owner_is_listed() {
    assert_eq!(
        keys_of(&form_for(&mixed(), &no_words(), &OwnerFilter::All)).len(),
        7
    );
    assert_eq!(OwnerFilter::default(), OwnerFilter::All);
}

#[test]
fn a_program_lists_only_its_own_settings() {
    let f = form_for(&mixed(), &no_words(), &tasks());
    assert_eq!(
        keys_of(&f),
        ["program.tasks.week-start", "program.tasks.confirm-delete"]
    );
}

#[test]
fn another_owner_gives_other_rows_and_an_unknown_one_none() {
    let groups = fs_settings::Owner::new(fs_settings::OwnerKind::Program, "groups").unwrap();
    let f = form_for(&mixed(), &no_words(), &OwnerFilter::Owner(groups));
    assert_eq!(keys_of(&f), ["program.groups.show-empty"]);
    let nobody = fs_settings::Owner::new(fs_settings::OwnerKind::Program, "task").unwrap();
    assert_eq!(
        form_for(&mixed(), &no_words(), &OwnerFilter::Owner(nobody))
            .rows
            .len(),
        0
    );
}

#[test]
fn many_owners_add_up_and_the_name_is_matched_whole() {
    let o = |k, n| fs_settings::Owner::new(k, n).unwrap();
    let many = OwnerFilter::Many(vec![
        o(fs_settings::OwnerKind::Program, "groups"),
        o(fs_settings::OwnerKind::Module, "vault"),
    ]);
    assert_eq!(
        keys_of(&form_for(&mixed(), &no_words(), &many)),
        ["program.groups.show-empty", "module.vault.lock-after"]
    );
    assert!(OwnerFilter::Many(Vec::new()).single().is_none());
    assert!(tasks().single().is_some());
}

#[test]
fn the_kind_of_the_owner_counts_program_tasks_is_not_module_tasks() {
    let o = |k, n| fs_settings::Owner::new(k, n).unwrap();
    let program = form_for(&mixed(), &no_words(), &tasks());
    assert!(!keys_of(&program).contains(&"module.tasks.sync-interval".to_string()));
    let many = OwnerFilter::Many(vec![
        o(fs_settings::OwnerKind::Program, "tasks"),
        o(fs_settings::OwnerKind::Module, "tasks"),
    ]);
    assert_eq!(
        keys_of(&form_for(&mixed(), &no_words(), &many)),
        [
            "program.tasks.week-start",
            "program.tasks.confirm-delete",
            "module.tasks.sync-interval"
        ]
    );
}

#[test]
fn the_source_serves_the_filter_it_was_given() {
    let host = SettingsSources::new(mixed, no_words()).only(tasks());
    let records = host
        .connect("settings@>=0.1, <0.2", None, Path::new("x"))
        .expect("connects");
    assert_eq!(records.forms()[0].rows.len(), 2);
}

#[test]
fn as_one_part_among_several_the_rows_stand_at_the_source_of_the_part() {
    let host = SettingsSources::new(view, no_words());
    let records = host
        .connect("settings@>=0.1, <0.2", None, Path::new("x"))
        .expect("connects");
    let at = crate::SourceId::from_layout(3);
    let window = crate::CompositeRecords::new(vec![crate::RecordsPart::new([at], records)])
        .expect("one part");
    let got: Vec<(u32, usize)> = window
        .forms()
        .iter()
        .map(|d| (d.source, d.rows.len()))
        .collect();
    assert_eq!(got, [(3, 5)]);
}
