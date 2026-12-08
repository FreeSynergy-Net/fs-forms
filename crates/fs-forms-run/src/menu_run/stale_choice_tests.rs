//! A chosen record counts only while the list still has it: after a delete, and after the list source is read again without it, the
//! toolbar and the Edit menu are locked and nothing is sent with the old IRI (review condition K1).
//!
//! Pattern: none (tests; a module whose rows the test replaces, as a re-read or a new connection does).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::manager_tests::{locked, manager, toolbar};
use super::tests::click;
use super::{resolved, run};
use crate::command_params::{Access, DeclaredCommand, declared};
use crate::form_data::FormData;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::MenuState;
use crate::write::fixture::data;
use crate::{FormAt, SourceId};

const UPDATE: &str = "person.profile.update";
const DELETE: &str = "person.profile.delete";

/// The module accepts everything; its rows stay as they are until the test replaces them.
struct Listing(Mutex<Arc<Vec<FormData>>>, Mutex<Vec<String>>);

impl Listing {
    fn new() -> Arc<Self> {
        Arc::new(Self(Mutex::new(Arc::new(vec![data()])), Mutex::default()))
    }
    fn first() -> String {
        data().rows[0].key.clone()
    }
    /// The list source is read again and no longer has the first record.
    fn reread_without_the_first(&self) {
        let mut next = data();
        next.rows.remove(0);
        *self.0.lock().unwrap() = Arc::new(vec![next]);
    }
    fn calls(&self) -> Vec<String> {
        self.1.lock().unwrap().clone()
    }
}

impl Records for Listing {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.0.lock().unwrap())
    }
    fn can_command(&self, _: FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        let mut c = declared(command, Vec::new());
        if command == DELETE {
            c.access = Some(Access::Delete);
        }
        Some(c)
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        command: &str,
        _: Option<&str>,
        _: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.1.lock().unwrap().push(command.to_owned());
        fs_components_kanban::Answer::Accepted
    }
}

#[derive(Default)]
struct Asked(Mutex<Option<AskRequest>>);

impl Overlays for Asked {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, request: AskRequest) {
        *self.0.lock().unwrap() = Some(request);
    }
    fn toast(&self, _: &str, _: bool) {}
}

fn fire(write: &Arc<dyn FormWrite>, command: &str) -> Result<(), String> {
    write
        .fire(Gesture::menu_entry(command).answered(), None, &[])
        .map(|_| ())
        .map_err(|why| why.code)
}

fn is_locked(write: &Arc<dyn FormWrite>, command: &str) -> bool {
    locked(write).iter().any(|(e, l)| e == command && *l)
}

#[test]
fn after_a_delete_the_toolbar_is_locked_even_while_the_list_still_shows_the_row() {
    let module = Listing::new();
    let (write, scope) = toolbar(&module);
    scope.choose("all", Some(&Listing::first()));
    assert_eq!(fire(&write, DELETE), Ok(()));
    assert_eq!(scope.chosen("all"), None, "the choice is cleared");
    for command in [UPDATE, DELETE] {
        assert!(is_locked(&write, command), "{command}");
        assert_eq!(fire(&write, command), Err("context-unbound".to_owned()));
    }
    assert_eq!(module.calls(), [DELETE]);
}

#[test]
fn a_record_the_list_no_longer_has_is_not_chosen_and_nothing_is_sent() {
    let module = Listing::new();
    let (write, scope) = toolbar(&module);
    scope.choose("all", Some(&Listing::first()));
    assert!(!is_locked(&write, DELETE), "a row of the list is chosen");
    module.reread_without_the_first();
    for command in [UPDATE, DELETE] {
        assert!(is_locked(&write, command), "{command}");
        assert_eq!(fire(&write, command), Err("context-unbound".to_owned()));
    }
    let mut menu = click(module.clone());
    menu.scope = scope.clone();
    let items = resolved(&manager(), Some(&menu));
    let line = items.iter().find(|i| i.id == DELETE).expect("the line");
    assert_eq!(line.state, MenuState::Coming, "the Edit menu too");
    assert!(module.calls().is_empty(), "no call");
}

#[test]
fn a_delete_from_the_edit_menu_clears_the_choice_too() {
    let module = Listing::new();
    let (mut menu, scope, asked) = (
        click(module.clone()),
        HostScope::new(),
        Arc::new(Asked::default()),
    );
    menu.scope = scope.clone();
    menu.overlays = asked.clone();
    scope.choose("all", Some(&Listing::first()));
    let items = resolved(&manager(), Some(&menu));
    assert!(run(&items, &menu, DELETE));
    let request = asked.0.lock().unwrap().take().expect("the question");
    (request.on_submit)(Vec::new()).expect("accepted");
    assert_eq!(scope.chosen("all"), None);
    assert_eq!(module.calls(), [DELETE]);
}
