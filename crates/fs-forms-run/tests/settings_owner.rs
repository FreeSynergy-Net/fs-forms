//! E3: the form `settings` is ONE form with two calls: inside a program with the owner filter (only that program's settings, title
//! "Settings – <program>"), in fs-settings without a filter (all settings, the general title). The scope of the filter (program only, or modules
//! and overrides too) is the user's question 61 and stays a parameter. Checked: the title in de and en (the program name filled by the host,
//! no raw `{$program}`), the rows of the two calls differ, the two pictures differ. `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: Specification (checks of the two calls) + Fake Object (the real `SettingsAnswer` over a small catalog of two programs and a module).

mod support;
use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::Limits;
use fs_forms_run::{
    Blocks, FileLink, LayoutLink, NoSources, OwnerFilter, SettingsSources, Sources, run_code_with,
};
use fs_settings::{CatalogFile, Owner, OwnerKind, SettingsAnswer, SettingsView};
use support::out_dir;

const FORM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../forms/settings/S-F1-liste.toml"
);
const CATALOG: &str = include_str!("fixtures/settings/catalog-programs.toml");
const TASKS: &str = "net.freesynergy.Tasks";
const SETTINGS: &str = "net.freesynergy.Settings";
const RANGE: &str = "settings@>=0.1, <0.2";

fn view() -> SettingsView {
    let file = CatalogFile::parse(CATALOG, "mixed").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

fn tasks() -> OwnerFilter {
    OwnerFilter::Owner(Owner::new(OwnerKind::Program, "tasks").expect("a word"))
}

/// The description as a program calls it: its id in `extends` and the title with the program name.
fn for_program(dir: &Path, program: &str) -> std::path::PathBuf {
    let own = dir.join("settings-program.description.toml");
    let text = std::fs::read_to_string(FORM)
        .expect("the form")
        .replace("\r\n", "\n")
        .replace("net.freesynergy.Settings", program)
        .replace(
            "title = \"settings-title\"",
            "title = \"settings-title-program\"",
        );
    std::fs::write(&own, text).unwrap();
    own
}

fn layout() -> fs_forms_layout::Layout {
    let text = std::fs::read_to_string(FORM).expect("the form");
    read_layout(
        &mut text.as_bytes(),
        Path::new("S-F1-liste.toml"),
        Format::Toml,
    )
    .expect("reads")
    .check(&Blocks::rules(), &Limits::declared())
    .unwrap_or_else(|p| panic!("the layout check says {p:?}"))
}

fn title(path: &Path, lang: &str, extends: &str) -> String {
    FileLink::new(path, lang.to_owned())
        .resolve(extends, "settings")
        .expect("loads")
        .title
}

#[test]
fn the_title_names_the_program_in_both_languages_and_the_general_one_has_none() {
    let (_keep, dir) = out_dir();
    let own = for_program(&dir, TASKS);
    assert_eq!(title(&own, "de", TASKS), "Einstellungen \u{2013} Tasks");
    assert_eq!(title(&own, "en", TASKS), "Settings \u{2013} Tasks");
    let general = title(Path::new(FORM), "de", "net.freesynergy.Settings");
    assert_eq!(general, "FreeSynergy Einstellungen");
    assert!(
        !title(&own, "en", TASKS).contains("{$"),
        "no raw placeholder"
    );
}

#[test]
fn the_two_calls_serve_different_rows() {
    let layout = layout();
    let rows = |filter: OwnerFilter| {
        SettingsSources::for_session(view, &layout)
            .only(filter)
            .connect(RANGE, None, Path::new("x"))
            .expect("connects")
            .forms()[0]
            .rows
            .len()
    };
    assert_eq!(rows(OwnerFilter::All), 7, "fs-settings: all");
    assert_eq!(rows(tasks()), 2, "in the program: only its own");
}

/// The host asks `app.settings` with an optional `owner` (fs-settings 0.1.5, `answer_for`): the filter of the form admits exactly the keys
/// that `answer_for(Some(owner), None)` returns, and `None` is the answer for everyone.
#[test]
fn the_filter_agrees_with_the_answer_for_one_owner() {
    let file = CatalogFile::parse(CATALOG, "mixed").expect("parses");
    let answer = SettingsAnswer::from_files(&[&file]).expect("gathers");
    let keys = |v: &SettingsView| -> Vec<String> {
        v.groups
            .iter()
            .flat_map(|g| g.entries.iter().map(|e| e.key.clone()))
            .collect()
    };
    let owner = Owner::new(OwnerKind::Program, "tasks").expect("a word");
    let own = answer.answer_for(Some(&owner), None);
    let all = answer.answer_for(None, None);
    assert_eq!(all, answer.answer(None), "None is the answer for everyone");
    let admitted: Vec<String> = keys(&all)
        .into_iter()
        .filter(|k| {
            let entry = all
                .groups
                .iter()
                .flat_map(|g| &g.entries)
                .find(|e| &e.key == k)
                .expect("listed");
            tasks().admits(entry)
        })
        .collect();
    let mut own_keys = keys(&own);
    own_keys.sort();
    let mut admitted = admitted;
    admitted.sort();
    assert_eq!(own_keys, admitted, "filter and answer name the same keys");
    assert!(own_keys.iter().all(|k| k.starts_with("program.tasks.")));
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_window_of_a_program_and_the_window_of_fs_settings_differ() {
    let (_keep, dir) = out_dir();
    let layout = layout();
    let run = |description: &Path, extends: &str, png: &Path, sources: &dyn Sources| {
        let args: Vec<String> = [
            "--description",
            &description.to_string_lossy(),
            "--extends",
            extends,
            "--frontend",
            "settings",
            "--picture",
            &png.to_string_lossy(),
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        run_code_with(&args, sources)
    };
    let nothing = dir.join("settings-e3-empty.png");
    if run(Path::new(FORM), SETTINGS, &nothing, &NoSources) == 1 {
        eprintln!("skipped: no graphics adapter");
        return;
    }
    let own = for_program(&dir, TASKS);
    let program = dir.join("settings-prog-tasks.png");
    let all = dir.join("settings-all.png");
    let host = SettingsSources::for_session(view, &layout);
    assert_eq!(
        run(
            &own,
            TASKS,
            &program,
            &SettingsSources::for_session(view, &layout).only(tasks())
        ),
        0
    );
    assert_eq!(run(Path::new(FORM), SETTINGS, &all, &host), 0);
    let (p, a) = (
        std::fs::read(&program).unwrap(),
        std::fs::read(&all).unwrap(),
    );
    assert_ne!(p, a, "the two calls must look different");
    assert_ne!(
        p,
        std::fs::read(&nothing).unwrap(),
        "the program window draws rows"
    );
}
