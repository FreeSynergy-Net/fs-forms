//! A line of a selection (`on = "selected"`): open while the page in front has a choice in the scope its command binds, locked again
//! when the choice is cleared; a click runs with the chosen record (the dialog opens once, none without a choice).
//!
//! Pattern: none (tests). Mutants (by hand, red): `chosen_record` always `Some(None)` -> `a_choice_opens_the_line_and_clearing_it_locks_it` fails
//! (open without a choice); `chosen_record` that ignores the choice -> the same test fails (never open).

use std::sync::{Arc, Mutex};

use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::tests::{click, only};
use super::{Click, resolved, run};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_data::FormData;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::{MenuItem, MenuState};
use crate::write::fixture::data;

const RENAME: &str = "board.rename";
const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

/// A module that lets the person run `board.rename` on a record (never without one) and says it binds the scope `boards`.
struct Planning(Arc<Vec<FormData>>);

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _form: &str, _command: &str, record: Option<&str>) -> bool {
        record.is_some()
    }
    fn command_decl(&self, command: &str) -> Option<DeclaredCommand> {
        (command == RENAME)
            .then(|| declared(RENAME, vec![param("board", true).with_context("boards")]))
    }
    fn naming_field(&self, _form: &str) -> Option<String> {
        Some("name".to_owned())
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.0)
    }
}

#[derive(Default)]
struct Rec(Mutex<usize>);

impl Overlays for Rec {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, _: AskRequest) {
        *self.0.lock().unwrap() += 1;
    }
    fn toast(&self, _: &str, _: bool) {}
}

fn setup() -> (Click, Arc<HostScope>, Arc<Rec>, MenuItem) {
    let mut c = click(Arc::new(Planning(Arc::new(vec![data()]))));
    let (scope, rec) = (HostScope::new(), Arc::new(Rec::default()));
    c.scope = scope.clone();
    c.overlays = rec.clone();
    let mut item = MenuItem::new(RENAME, "Rename", MenuState::Coming);
    item.command = Some(RENAME.to_owned());
    item.needs_record = true;
    (c, scope, rec, item)
}

fn state(c: &Click, item: &MenuItem) -> MenuState {
    resolved(&only(item.clone()), Some(c))[0].state
}

#[test]
fn a_choice_opens_the_line_and_clearing_it_locks_it() {
    let (c, scope, _, item) = setup();
    assert_eq!(state(&c, &item), MenuState::Coming, "nothing chosen");
    scope.choose("boards", Some(BOARD));
    assert_eq!(state(&c, &item), MenuState::Enabled, "a board is chosen");
    scope.choose("boards", None);
    assert_eq!(state(&c, &item), MenuState::Coming, "the choice is cleared");
}

#[test]
fn a_click_runs_only_with_a_choice_and_the_choice_of_another_scope_does_not_count() {
    let (c, scope, rec, item) = setup();
    assert!(run(std::slice::from_ref(&item), &c, RENAME), "taken");
    assert_eq!(*rec.0.lock().unwrap(), 0, "no choice: no dialog");
    scope.choose("lanes", Some(BOARD));
    assert!(run(std::slice::from_ref(&item), &c, RENAME));
    assert_eq!(*rec.0.lock().unwrap(), 0, "a choice in another scope");
    scope.choose("boards", Some(BOARD));
    assert!(run(&[item], &c, RENAME));
    assert_eq!(*rec.0.lock().unwrap(), 1, "the board is chosen: one dialog");
}
