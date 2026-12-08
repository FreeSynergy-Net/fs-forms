//! A line of a selection whose command binds NO scope (`board.rename` takes only a `name`, `board.delete` nothing): it works on the choice
//! in the scope of the SOURCE the entry calls (`MenuItem::source_scope`); the call carries the record as the record of the port and
//! no argument the command does not declare.
//!
//! Pattern: none (tests). Mutants (by hand, red): the fall-back to `source_scope` out of `chosen_record` -> `the_source_scope_opens_the_line_of_a_command_without_context`
//! fails; the record dropped from the call -> `the_call_carries_the_record_and_only_the_declared_argument` fails.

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

type Call = (Option<String>, Vec<(String, String)>);

/// `board.rename` as planning 0.1.4 declares it: one parameter `name`, no `context`.
struct Plain(Arc<Vec<FormData>>, Mutex<Vec<Call>>);

impl Records for Plain {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _command: &str, record: Option<&str>) -> bool {
        record.is_some()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == RENAME).then(|| declared(RENAME, vec![param("name", true)]))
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
        args: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.1
            .lock()
            .unwrap()
            .push((record.map(str::to_owned), args.to_vec()));
        fs_components_kanban::Answer::Accepted
    }
}

#[derive(Default)]
struct Rec(Mutex<Option<AskRequest>>);

impl Overlays for Rec {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, request: AskRequest) {
        *self.0.lock().unwrap() = Some(request);
    }
    fn toast(&self, _: &str, _: bool) {}
}

fn setup(source_scope: Option<&str>) -> (Click, Arc<HostScope>, Arc<Rec>, Arc<Plain>, MenuItem) {
    let p = Arc::new(Plain(Arc::new(vec![data_with(&[BOARD])]), Mutex::default()));
    let mut c = click(p.clone());
    let (scope, rec) = (HostScope::new(), Arc::new(Rec::default()));
    c.scope = scope.clone();
    c.overlays = rec.clone();
    let mut item = MenuItem::new(RENAME, "Rename", MenuState::Coming);
    item.command = Some(RENAME.to_owned());
    item.needs_record = true;
    item.source_scope = source_scope.map(str::to_owned);
    (c, scope, rec, p, item)
}

fn state(c: &Click, item: &MenuItem) -> MenuState {
    resolved(&only(item.clone()), Some(c))[0].state
}

#[test]
fn the_source_scope_opens_the_line_of_a_command_without_context() {
    let (c, scope, _, _, item) = setup(Some("boards"));
    assert_eq!(state(&c, &item), MenuState::Coming, "nothing chosen");
    scope.choose("boards", Some(BOARD));
    assert_eq!(state(&c, &item), MenuState::Enabled, "a board is chosen");
    scope.choose("boards", None);
    assert_eq!(state(&c, &item), MenuState::Coming, "cleared");
}

#[test]
fn without_a_source_scope_a_command_without_context_stays_locked() {
    let (c, scope, _, _, item) = setup(None);
    scope.choose("boards", Some(BOARD));
    assert_eq!(state(&c, &item), MenuState::Coming);
}

#[test]
fn the_call_carries_the_record_and_only_the_declared_argument() {
    let (c, scope, rec, p, item) = setup(Some("boards"));
    scope.choose("boards", Some(BOARD));
    assert!(run(&[item], &c, RENAME));
    let request = rec.0.lock().unwrap().take().expect("the dialog opened");
    (request.on_submit)(vec![WriteArg::text("name", "Work")]).expect("accepted");
    assert_eq!(
        *p.1.lock().unwrap(),
        [(
            Some(BOARD.to_owned()),
            vec![("name".to_owned(), "Work".to_owned())]
        )],
        "the record is the record of the call, `name` the only argument"
    );
}
