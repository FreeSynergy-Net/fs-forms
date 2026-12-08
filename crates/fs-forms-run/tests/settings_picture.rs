//! The form `settings` (`forms/settings/S-F1-liste.toml`): it passes the strict check of the real block catalog, has its words in both
//! languages, names the program in its title, and the window of the settings program draws the rows of a settings module. `FS_PICTURE_OUT=<dir>`
//! keeps the pictures.
//!
//! Pattern: Specification (checks of the read description) + Fake Object (the settings module).

mod settings_module;
mod support;

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::Limits;
use fs_forms_run::{Blocks, FileLink, LayoutLink, NoSources, run_code_with};
use settings_module::Host;
use support::out_dir;

const FORM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../forms/settings/S-F1-liste.toml"
);

fn title(path: &Path, lang: &str, extends: &str) -> String {
    FileLink::new(path, lang.to_owned())
        .resolve(extends, "settings")
        .expect("loads")
        .title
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
fn every_word_of_the_page_is_there_in_both_languages() {
    let l = layout(&text());
    for lang in ["de", "en"] {
        for k in [
            "settings-title",
            "settings-title-program",
            "channel-label",
            "field-group",
            "field-key",
            "field-value",
            "field-state",
            "setting-group-ai",
            "setting-group-look",
            "setting-group-open",
            "setting-group-system",
            "value-set",
            "value-reset",
            "setting-reason-settings-locked",
            "setting-reason-settings-global-only",
            "setting-reason-settings-no-right",
            "setting-reason-owner-not-known-yet",
            "setting-reason-in-settings",
        ] {
            assert!(has_word(&l, k, lang), "{lang}: {k}");
        }
    }
}

#[test]
fn the_title_names_the_program_in_both_languages_and_the_general_one_has_none() {
    let (_keep, dir) = out_dir();
    let tasks = "net.freesynergy.Tasks";
    let own = dir.join("settings-program.description.toml");
    let program = text().replace("net.freesynergy.Settings", tasks).replace(
        "title = \"settings-title\"",
        "title = \"settings-title-program\"",
    );
    std::fs::write(&own, program).unwrap();
    assert_eq!(title(&own, "de", tasks), "Einstellungen \u{2013} Tasks");
    assert_eq!(title(&own, "en", tasks), "Settings \u{2013} Tasks");
    assert_eq!(
        title(Path::new(FORM), "de", "net.freesynergy.Settings"),
        "FreeSynergy Einstellungen"
    );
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
fn the_window_of_the_settings_program_draws_the_rows_of_the_module() {
    let (_keep, dir) = out_dir();
    let nothing = dir.join("settings-empty.png");
    if run(Path::new(FORM), &nothing, &NoSources) == 1 {
        eprintln!("skipped: no graphics adapter");
        return;
    }
    let png = dir.join("settings-all.png");
    assert_eq!(run(Path::new(FORM), &png, &Host::default()), 0);
    assert_ne!(
        std::fs::read(&png).unwrap(),
        std::fs::read(&nothing).unwrap(),
        "the rows are drawn"
    );
}
