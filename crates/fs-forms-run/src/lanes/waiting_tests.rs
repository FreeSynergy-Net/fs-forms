//! What the window says about heads when it opens, on the REAL description of fs-tasks (`forms/tasks/board.toml`): the column list of
//! the chosen board is not read while nothing is chosen, so the status line must not call `main` locked; a real lack is still said.
//!
//! Pattern: none (tests). Without `waits_for_choice` the first test is red.

use std::path::Path;

use fs_forms_bind::SlotRole;

use crate::blocks::Blocks;
use crate::compose::{Composition, compose};
use crate::file::FileLink;
use crate::form_data::FormRecords;
use crate::link::LayoutLink;
use crate::view::{Coded, View};

fn tasks_board() -> View {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forms/tasks/board.toml");
    FileLink::new(file, "en")
        .resolve("", "")
        .expect("the board")
}

fn opened(mut view: View, records: &FormRecords) -> Composition {
    super::show_notices(&mut view, records);
    compose(&view, &Blocks)
}

#[test]
fn the_columns_of_a_board_nobody_chose_lock_nothing() {
    let comp = opened(tasks_board(), &FormRecords::default());
    assert_eq!(comp.lacking, Vec::<String>::new());
}

#[test]
fn a_column_list_the_module_refused_is_still_a_lock() {
    let records = FormRecords {
        problems: vec![(3, Coded::new("form-source-unknown-scope"))],
        ..FormRecords::default()
    };
    assert_eq!(opened(tasks_board(), &records).lacking, ["main"]);
}

#[test]
fn a_column_list_that_follows_no_choice_and_is_not_there_is_still_a_lock() {
    let mut view = tasks_board();
    for want in &mut view.wants {
        want.follows = None;
    }
    assert_eq!(opened(view, &FormRecords::default()).lacking, ["main"]);
}

#[test]
fn a_plain_selected_list_column_list_that_is_not_there_is_still_a_lock() {
    let mut view = tasks_board();
    for want in &mut view.wants {
        // `selected-list` without a template: it follows the choice and is read while nothing is chosen
        want.template = None;
    }
    assert_eq!(opened(view, &FormRecords::default()).lacking, ["main"]);
}

#[test]
fn a_lock_of_the_plan_on_the_columns_is_still_said_with_its_heading() {
    let mut view = tasks_board();
    let lock = Coded::new("accepts-error-contract-missing")
        .for_slot(SlotRole::Heads)
        .in_slot("columns");
    for place in view.pages.iter_mut().flat_map(|p| p.places.iter_mut()) {
        if place.block == "board" {
            place.slot_locks.push(lock.clone());
        }
    }
    super::show_notices(&mut view, &FormRecords::default());
    let codes: Vec<&str> = view
        .pages
        .iter()
        .flat_map(|p| &p.places)
        .flat_map(|p| &p.slot_locks)
        .map(|c| c.code.as_str())
        .collect();
    assert!(codes.len() > 1, "heading and cause: {codes:?}");
    assert_eq!(compose(&view, &Blocks).lacking, ["main"]);
}
