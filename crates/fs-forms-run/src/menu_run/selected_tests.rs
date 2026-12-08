//! A line of a selection (`on = "selected"`): open while the page in front has a choice in the scope its command binds, locked again
//! when the choice is cleared; a click runs with the chosen record (the dialog opens once, none without a choice).
//!
//! Pattern: none (tests). Mutants (by hand, red): `chosen_record` never gives a record (the line opens without a choice) ->
//! `a_choice_opens_the_line_and_clearing_it_locks_it` fails; `chosen_record` that ignores the choice (the line never opens) -> the same test
//! fails; `Question::submit` without the record (`create_ask`) -> `the_submitted_question_carries_the_chosen_record` fails.

use crate::{FormAt, SourceId};
use std::sync::{Arc, Mutex};

use fs_components_core::form_write::WriteArg;
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::tests::{click, only};
use super::{Click, resolved, run};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_data::FormData;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::{MenuItem, MenuState};
use crate::write::fixture::data_with;

const RENAME: &str = "board.rename";
const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

/// A module that lets the person run `board.rename` on a record (never without one) and says it binds the scope `boards`.
struct Planning(Arc<Vec<FormData>>, Mutex<Vec<Option<String>>>);

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _command: &str, record: Option<&str>) -> bool {
        record.is_some()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == RENAME)
            .then(|| declared(RENAME, vec![param("board", true).with_context("boards")]))
    }
    fn naming_field(&self, _: FormAt<'_>) -> Option<String> {
        Some("name".to_owned())
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.0)
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        _command: &str,
        record: Option<&str>,
        _args: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.1.lock().unwrap().push(record.map(str::to_owned));
        fs_components_kanban::Answer::Accepted
    }
}

#[derive(Default)]
struct Rec(Mutex<usize>, Mutex<Option<AskRequest>>);

impl Overlays for Rec {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, request: AskRequest) {
        *self.0.lock().unwrap() += 1;
        *self.1.lock().unwrap() = Some(request);
    }
    fn toast(&self, _: &str, _: bool) {}
}

fn setup() -> (Click, Arc<HostScope>, Arc<Rec>, MenuItem) {
    setup_with(&Arc::new(Planning(
        Arc::new(vec![data_with(&[BOARD])]),
        Mutex::default(),
    )))
}

fn setup_with(p: &Arc<Planning>) -> (Click, Arc<HostScope>, Arc<Rec>, MenuItem) {
    let mut c = click(p.clone());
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

/// Opens the dialog of the line now and confirms it, as the reader does.
fn open_and_confirm(c: &Click, rec: &Rec, item: &MenuItem) {
    assert!(run(std::slice::from_ref(item), c, RENAME));
    let request = rec.1.lock().unwrap().take().expect("the dialog opened");
    (request.on_submit)(vec![WriteArg::text("board", BOARD)]).expect("accepted");
}

#[test]
fn the_submitted_question_carries_the_chosen_record_also_after_a_new_choice() {
    let other = "urn:uuid:22222222-2222-2222-2222-222222222222";
    let rows = Arc::new(vec![data_with(&[BOARD, other])]);
    let p = Arc::new(Planning(rows, Mutex::default()));
    let (c, scope, rec, item) = setup_with(&p);
    scope.choose("boards", Some(BOARD));
    open_and_confirm(&c, &rec, &item);
    scope.choose("boards", Some(other));
    open_and_confirm(&c, &rec, &item);
    assert_eq!(
        *p.1.lock().unwrap(),
        [Some(BOARD.to_owned()), Some(other.to_owned())],
        "each call carries the board chosen when its dialog opened"
    );
}
