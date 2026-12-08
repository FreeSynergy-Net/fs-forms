//! A command without parameters that asks first (`board.delete`, `access = delete`, no `revert`) opens the QUESTION only: no text field
//! (not even the naming field of the form), and the confirmed call carries the chosen record and no argument (the module refuses an
//! argument the command does not declare). Cancelling calls nothing.
//!
//! Pattern: none (tests). Mutants (by hand, red): the `confirm` branch out of `Question::ask` -> `the_dialog_is_the_question_only_without_a_text_field`
//! fails; the `confirm` check out of `menu_run::question` -> `the_line_is_open_without_a_naming_field` fails.

use crate::{FormAt, SourceId};
use std::sync::{Arc, Mutex};

use fs_components_core::ask::AskItem;
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::tests::click;
use super::{Click, run};
use crate::command_params::{Access, DeclaredCommand, declared};
use crate::form_data::FormData;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::{MenuItem, MenuState};
use crate::write::fixture::data_with;

const DELETE: &str = "board.delete";
const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

type Call = (Option<String>, Vec<(String, String)>);

/// `board.delete` as planning declares it: no parameters, `access = delete`, no `revert`.
struct Deleting(Arc<Vec<FormData>>, Mutex<Vec<Call>>, Option<String>);

impl Records for Deleting {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _command: &str, record: Option<&str>) -> bool {
        record.is_some()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == DELETE).then(|| {
            let mut d = declared(DELETE, Vec::new());
            d.access = Some(Access::Delete);
            d
        })
    }
    fn naming_field(&self, _: FormAt<'_>) -> Option<String> {
        self.2.clone()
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

fn setup(naming: Option<&str>) -> (Click, Arc<Rec>, Arc<Deleting>, MenuItem) {
    let p = Arc::new(Deleting(
        Arc::new(vec![data_with(&[BOARD])]),
        Mutex::default(),
        naming.map(str::to_owned),
    ));
    let mut c = click(p.clone());
    let (scope, rec) = (HostScope::new(), Arc::new(Rec::default()));
    scope.choose("boards", Some(BOARD));
    c.scope = scope;
    c.overlays = rec.clone();
    let mut item = MenuItem::new(DELETE, "Delete board", MenuState::Coming);
    item.command = Some(DELETE.to_owned());
    item.needs_record = true;
    item.source_scope = Some("boards".to_owned());
    (c, rec, p, item)
}

#[test]
fn the_dialog_is_the_question_only_without_a_text_field() {
    let (c, rec, _, item) = setup(Some("label"));
    assert!(run(&[item], &c, DELETE));
    let request = rec.0.lock().unwrap().take().expect("the dialog opened");
    assert!(request.ask.confirm.is_some(), "it asks first");
    assert!(
        !request
            .ask
            .items
            .iter()
            .any(|i| matches!(i, AskItem::Field(_))),
        "no field, not even the naming field"
    );
}

#[test]
fn confirming_calls_the_command_with_the_record_and_no_argument() {
    let (c, rec, p, item) = setup(Some("label"));
    assert!(run(&[item], &c, DELETE));
    let request = rec.0.lock().unwrap().take().expect("the dialog opened");
    (request.on_submit)(Vec::new()).expect("accepted");
    assert_eq!(*p.1.lock().unwrap(), [(Some(BOARD.to_owned()), Vec::new())]);
}

#[test]
fn cancelling_calls_nothing() {
    let (c, rec, p, item) = setup(Some("label"));
    assert!(run(&[item], &c, DELETE));
    let request = rec.0.lock().unwrap().take().expect("the dialog opened");
    (request.on_cancel)();
    assert!(p.1.lock().unwrap().is_empty());
}

#[test]
fn the_line_is_open_without_a_naming_field() {
    let (c, rec, _, item) = setup(None);
    assert!(run(&[item], &c, DELETE));
    assert!(rec.0.lock().unwrap().is_some(), "the question opened");
}

/// The manager template says `confirm` once, at the detail menu action of the delete command: the line of the Edit menu calls the
/// same command, so it asks too, though the module declares nothing about it. The choice is put in by hand (`source_scope`): the
/// template's list does not report one yet.
#[test]
fn a_command_the_description_confirms_asks_in_the_program_menu_too() {
    const FILL: &str = include_str!("../../tests/fixtures/templates/manager.fill.toml");
    let path = std::path::Path::new("t.fill.toml");
    let layout =
        fs_forms_exchange::read_layout(&mut FILL.as_bytes(), path, fs_forms_exchange::Format::Toml)
            .expect("expand")
            .check(
                &crate::Blocks::rules(),
                &fs_forms_layout::Limits::declared(),
            )
            .expect("check");
    let view = crate::from_layout::view_of(&layout, "en");
    for (command, asks) in [
        ("person.profile.delete", true),
        ("person.profile.update", false),
    ] {
        let (c, rec, p, _) = setup(None);
        let line = view.menu.iter().find(|m| m.id == command);
        let mut item = line.expect("the line").clone();
        item.source_scope = Some("boards".to_owned());
        assert!(run(&[item], &c, command));
        let request = rec.0.lock().unwrap().take();
        assert_eq!(request.is_some_and(|r| r.ask.confirm.is_some()), asks);
        assert!(p.1.lock().unwrap().is_empty(), "nothing before the answer");
    }
}
