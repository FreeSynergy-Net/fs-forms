//! E2: the form `settings` (`forms/settings/S-F1-liste.toml`) drawn from the answer of `app.settings` (the real `fs_settings` answer over a
//! small starter catalog, `tests/fixtures/settings/catalog.toml`), through the port `SettingsAsk`. Checked: (1) the description passes the strict
//! check of the real block catalog and carries `[sample]`; (2) every key of the four groups has its words de + en in the description (else the
//! key would be shown); (3) the window draws and differs from the empty one; the same form for two programs (`extends` of tasks and of groups).
//! Mutant: the rows are not drawn (the picture equals the empty one). `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: Specification (checks of the read description) + Fake Object (the answer of the real `SettingsAnswer`).

mod support;
use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::Limits;
use fs_forms_run::{Blocks, NoSources, SettingsSources, Sources, run_code_with};
use fs_settings::{CatalogFile, SettingsAnswer, SettingsView};
use support::out_dir;

const FORM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../forms/settings/S-F1-liste.toml"
);
const CATALOG: &str = include_str!("fixtures/settings/catalog.toml");

fn view() -> SettingsView {
    let file = CatalogFile::parse(CATALOG, "fs-starter").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

fn text() -> String {
    std::fs::read_to_string(FORM)
        .expect("the form")
        .replace("\r\n", "\n")
}

fn layout(text: &str) -> fs_forms_layout::Layout {
    read_layout(
        &mut text.as_bytes(),
        Path::new("S-F1-liste.toml"),
        Format::Toml,
    )
    .expect("the exchange reader")
    .check(&Blocks::rules(), &Limits::declared())
    .unwrap_or_else(|p| panic!("the layout check says {p:?}"))
}

#[test]
fn the_description_passes_the_strict_check_and_has_sample() {
    let doc = read_layout(&mut text().as_bytes(), Path::new("x"), Format::Toml).expect("reads");
    assert!(doc.sample.is_some(), "no [sample]");
    layout(&text());
}

/// EXACTLY in `lang`: no fall back to English (the host's `said` would hide a missing German word).
fn has_word(l: &fs_forms_layout::Layout, key: &str, lang: &str) -> bool {
    l.doc()
        .messages
        .iter()
        .any(|m| m.v.key == key && m.v.lang == lang && !m.v.message.is_empty())
}

#[test]
fn every_key_of_the_four_groups_has_words_in_both_languages() {
    let l = layout(&text());
    for lang in ["de", "en"] {
        for g in &view().groups {
            assert!(has_word(&l, &g.label_key, lang), "{lang}: {}", g.label_key);
        }
        for k in [
            "settings-title",
            "settings-title-program",
            "channel-label",
            "field-group",
            "field-key",
            "field-default",
            "field-state",
            "setting-state-readonly",
            "setting-yes",
            "setting-no",
        ] {
            assert!(has_word(&l, k, lang), "{lang}: {k}");
        }
    }
    let v = view();
    let ids: Vec<&str> = v.groups.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(ids, ["ai", "look", "open", "system"]);
}

#[test]
fn the_source_delivers_one_row_per_entry_of_the_answer() {
    let l = layout(&text());
    let host = SettingsSources::for_session(view, &l);
    let records = host
        .connect("settings@>=0.1, <0.2", None, Path::new("x"))
        .expect("connects");
    let forms = records.forms();
    let want: usize = view().groups.iter().map(|g| g.entries.len()).sum();
    assert!(want > 0);
    assert_eq!(forms[0].rows.len(), want, "the rows of the answer");
}

fn run(description: &Path, png: &Path, sources: &dyn fs_forms_run::Sources) -> i32 {
    let args: Vec<String> = [
        "--description",
        &description.to_string_lossy(),
        "--picture",
        &png.to_string_lossy(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    run_code_with(&args, sources)
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_window_lists_the_four_groups_for_two_programs() {
    let (_keep, dir) = out_dir();
    let l = layout(&text());
    let host = SettingsSources::for_session(view, &l);
    let nothing = dir.join("settings-empty.png");
    if run(Path::new(FORM), &nothing, &NoSources) == 1 {
        eprintln!("skipped: no graphics adapter");
        return;
    }
    let size = |p: &Path| std::fs::read(p).expect("png").len();
    for (program, name) in [
        ("net.freesynergy.Tasks", "tasks"),
        ("net.freesynergy.Groups", "groups"),
    ] {
        let own = dir.join(format!("settings-{name}.description.toml"));
        std::fs::write(&own, text().replace("net.freesynergy.Settings", program)).unwrap();
        let png = dir.join(format!("settings-{name}.png"));
        assert_eq!(run(&own, &png, &host), 0, "{program}");
        assert_ne!(
            std::fs::read(&png).unwrap(),
            std::fs::read(&nothing).unwrap(),
            "{program}: the rows are drawn"
        );
        assert!(size(&png) > 0);
    }
}
