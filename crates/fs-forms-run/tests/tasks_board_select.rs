//! The board description of fs-tasks 0.0.15 (`fixtures/b7/tasks-board-4ad14bd.toml`, byte copy of `forms/board.toml` at 4ad14bd) against this
//! host: the strict check of the real catalog passes with NO problem (`select` known, drawn and placed at `side`), the command bound to
//! the slot `create` of the select is a gesture of that place with its words, nothing that has an `[[action]]` is doubled, and the test
//! data are derived for the type `Board` too (rows for the select).
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, OpenCatalog};
use fs_forms_run::{Blocks, Catalog, CatalogBlockForms, view_of};
use fs_forms_testdata::SampleSpec;

const TEXT: &str = include_str!("fixtures/b7/tasks-board-4ad14bd.toml");

fn doc() -> fs_forms_layout::LayoutDoc {
    read_layout(&mut TEXT.as_bytes(), Path::new("board.toml"), Format::Toml).expect("reads")
}

#[test]
fn the_strict_check_finds_no_problem_and_the_host_draws_the_select() {
    let found = doc().check(&Blocks::rules(), &Limits::declared());
    assert!(found.is_ok(), "{:?}", found.err());
    assert!(Blocks.built("select"), "the host draws the select");
}

#[test]
fn the_command_bound_to_the_slot_create_is_a_gesture_of_the_select_with_its_words() {
    let layout = doc()
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let actions = view_of(&layout, "en").actions;
    let create: Vec<_> = actions.iter().filter(|a| a.trigger == "create").collect();
    assert_eq!(create.len(), 1, "{actions:?}");
    assert_eq!(create[0].at.as_deref(), Some("block:board/boards"));
    assert_eq!(create[0].command, "board.create");
    assert_eq!(create[0].label, "New board");
    // German words too
    let de = view_of(&layout, "de").actions;
    assert!(
        de.iter()
            .any(|a| a.trigger == "create" && a.label == "Neues Board")
    );
}

#[test]
fn slots_that_have_an_action_are_not_doubled() {
    let layout = doc()
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let written = TEXT.matches("[[action]]").count();
    let actions = view_of(&layout, "en").actions;
    assert_eq!(actions.len(), written + 1, "only `create` is new");
}

#[test]
fn the_test_data_have_rows_for_the_boards_of_the_select() {
    let d = doc();
    let sample = d.sample.clone();
    let layout = d.check(&OpenCatalog, &Limits::declared()).expect("checks");
    let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
        .expect("specs");
    let mut boards = Vec::new();
    for s in &specs {
        let set = s.build().expect("builds");
        for slice in set.slices.iter().filter(|l| l.data_type == "Board") {
            boards.push(set.rows(&slice.form).expect("rows").len());
        }
    }
    assert!(
        !boards.is_empty() && boards.iter().all(|n| *n >= 3),
        "rows per Board slice: {boards:?}"
    );
}

#[test]
fn the_source_of_selected_list_follows_the_select_of_the_boards() {
    let layout = doc()
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let wants = fs_forms_run::wants_of(&layout);
    assert!(wants.len() >= 2, "{wants:?}");
    assert_eq!(
        wants[0].follows.as_deref(),
        Some("boards"),
        "source 1 reads `selected-list`"
    );
    assert_eq!(wants[1].follows, None, "source 2 feeds the select itself");
}

/// The word of the select ("No board yet - create one", "New board") is said by the description: `what = "board-what"` is a message key
/// of `forms/tasks/board.toml`; the place the component reads carries the WORD in the language of the reader, never the key.
#[test]
fn the_option_what_of_the_select_is_the_word_of_the_description_not_its_key() {
    let path = format!(
        "{}/../../forms/tasks/board.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("reads");
    let doc =
        read_layout(&mut text.as_bytes(), Path::new("board.toml"), Format::Toml).expect("reads");
    let layout = doc
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    for (lang, word) in [("en", "Board"), ("de", "Board")] {
        let view = view_of(&layout, lang);
        let select = view
            .pages
            .iter()
            .flat_map(|p| &p.places)
            .find(|p| p.block == "select")
            .expect("the select is placed");
        assert_eq!(select.info.option("what"), Some(word), "{lang}");
    }
}
