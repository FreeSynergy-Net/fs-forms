//! A blueprint with a LIST of frontends (`[[frontend]]`), a broken neighbour description and a folder with several frontends and no
//! standard: with `--frontend` only the chosen file counts, without one the choice is an error that names the candidates.
//!
//! Pattern: example-based tests on real files; the loaded FILE and the error code are checked.
//! Mutants: every file is read although a frontend was asked for (the broken neighbour locks the chosen one); several frontends
//! without a choice are `layout-missing`; the list is not read (the first entry is not the standard).

use std::fs;
use std::path::PathBuf;

use fs_forms_run::{FileLink, HostError};

const BOARD: &str = include_str!("fixtures/board.toml");

/// A folder with the frontends `board` and `board-wip`; `scaffold` is the text of `scaffold.toml` (none = no blueprint).
fn program(name: &str, scaffold: Option<&str>) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("flist")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("forms")).unwrap();
    if let Some(text) = scaffold {
        fs::write(d.join("scaffold.toml"), text).unwrap();
    }
    fs::write(d.join("forms/board.toml"), BOARD).unwrap();
    let wip = BOARD.replacen("id = \"board\"", "id = \"board-wip\"", 1);
    fs::write(d.join("forms/board-wip.toml"), wip).unwrap();
    d
}

const LIST: &str = "[[frontend]]\nstandard = \"board-wip\"\nlayout = \"forms/board-wip.toml\"\n\n[[frontend]]\nstandard = \"board\"\nlayout = \"forms/board.toml\"\n";

#[test]
fn a_list_of_frontends_gives_the_first_as_standard_and_each_by_its_id() {
    let d = program("list", Some(LIST));
    let link = FileLink::new(&d, "en");
    assert_eq!(
        link.load("", "").unwrap().file,
        PathBuf::from("forms/board-wip.toml"),
        "the first entry is the standard"
    );
    assert_eq!(
        link.load("", "board").unwrap().file,
        PathBuf::from("forms/board.toml")
    );
}

#[test]
fn a_broken_neighbour_does_not_lock_the_chosen_frontend() {
    let d = program("broken", None);
    fs::write(
        d.join("forms/zz-broken.toml"),
        "this is = not [ a description",
    )
    .unwrap();
    let link = FileLink::new(&d, "en");
    assert_eq!(
        link.load("", "board").unwrap().file,
        PathBuf::from("forms/board.toml")
    );
    // control: without a choice every file is read and the broken one is said
    assert_eq!(
        link.load("", "").unwrap_err().code(),
        "layout-unreadable",
        "reading all stays strict"
    );
}

#[test]
fn a_broken_file_is_said_when_nothing_else_carries_the_id() {
    let d = program("chosen-broken", None);
    fs::write(
        d.join("forms/zz-broken.toml"),
        "this is = not [ a description",
    )
    .unwrap();
    let e = FileLink::new(&d, "en").load("", "nope").unwrap_err();
    assert_eq!(
        e.code(),
        "layout-unreadable",
        "it may have been the one asked for"
    );
}

#[test]
fn several_frontends_and_no_choice_are_ambiguous_with_the_candidates() {
    let d = program("many", None);
    let e = FileLink::new(&d, "en").load("", "").unwrap_err();
    assert_eq!(e.code(), "layout-ambiguous");
    assert!(e.fatal());
    assert!(matches!(e, HostError::LayoutAmbiguous { .. }));
    let text = e.to_string();
    assert!(text.contains("candidates=[board, board-wip]"), "{text}");
    // the words exist in both languages
    for lang in [
        include_str!("../src/texts/en.mf2"),
        include_str!("../src/texts/de.mf2"),
    ] {
        assert!(lang.contains("host-error-layout-ambiguous ="));
    }
}

#[test]
fn an_empty_folder_is_still_missing_not_ambiguous() {
    let d = program("none", None);
    fs::remove_file(d.join("forms/board.toml")).unwrap();
    fs::remove_file(d.join("forms/board-wip.toml")).unwrap();
    let e = FileLink::new(&d, "en").load("", "").unwrap_err();
    assert_eq!(e.code(), "layout-missing");
}
