//! The manager template (its test fill): change and delete take the chosen record only. The module here would let both through even
//! without a record, so what keeps a call without one back is the host (`on = "selected"` of the Edit menu). The right click on the
//! detail runs from a source that follows the list, so there is a record to click only after a choice.
//!
//! Pattern: none (tests). Mutants (by hand, red): `on = "selected"` taken off a line of `manager.toml` (or `needs_record` ignored in
//! `question`) -> `without_a_choice_the_edit_menu_sends_nothing` fails.

use std::sync::{Arc, Mutex};

use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::tests::click;
use super::{Click, resolved, run};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_data::FormData;
use crate::link::LayoutLink;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::{MenuState, View};
use crate::write::fixture::data;
use crate::{FormAt, SourceId, file::FileLink};

// the command words of the test fill
const LINES: [&str; 2] = ["person.profile.update", "person.profile.delete"];
const ONE: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

type Call = (String, Option<String>);

/// A module that refuses nothing, not even a call without a record.
struct Anything(Arc<Vec<FormData>>, Mutex<Vec<Call>>);

impl Records for Anything {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        true
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        Some(declared(command, vec![param("name", false)]))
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
        command: &str,
        record: Option<&str>,
        _: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.1
            .lock()
            .unwrap()
            .push((command.to_owned(), record.map(str::to_owned)));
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

fn manager() -> View {
    let path = format!(
        "{}/tests/fixtures/templates/manager.fill.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    FileLink::new(path, "en")
        .resolve("", "")
        .expect("the fill reads")
}

fn setup() -> (Click, Arc<HostScope>, Arc<Rec>, Arc<Anything>) {
    let module = Arc::new(Anything(Arc::new(vec![data()]), Mutex::default()));
    let mut click = click(module.clone());
    let (scope, rec) = (HostScope::new(), Arc::new(Rec::default()));
    click.scope = scope.clone();
    click.overlays = rec.clone();
    (click, scope, rec, module)
}

#[test]
fn without_a_choice_the_edit_menu_sends_nothing() {
    let (click, _, rec, module) = setup();
    let items = resolved(&manager(), Some(&click));
    for command in LINES {
        let item = items.iter().find(|i| i.id == command).expect("the line");
        assert_eq!(item.state, MenuState::Coming, "{command}");
        run(&items, &click, command);
    }
    assert!(rec.0.lock().unwrap().is_none(), "no dialog");
    assert!(module.1.lock().unwrap().is_empty(), "no call");
}

#[test]
fn with_a_choice_the_edit_menu_sends_that_record() {
    let (click, scope, rec, module) = setup();
    // the name the list of the template chooses in
    scope.choose("all", Some(ONE));
    let items = resolved(&manager(), Some(&click));
    for command in LINES {
        assert!(run(&items, &click, command));
        let request = rec.0.lock().unwrap().take().expect("the dialog");
        (request.on_submit)(Vec::new()).expect("accepted");
    }
    let sent = LINES.map(|c| (c.to_owned(), Some(ONE.to_owned())));
    assert_eq!(*module.1.lock().unwrap(), sent);
}

#[test]
fn the_right_click_of_the_detail_runs_from_the_source_that_follows_the_list() {
    let view = manager();
    for command in LINES {
        let action = view
            .actions
            .iter()
            .find(|a| a.command == command && a.trigger == "menu")
            .expect("the action of the detail");
        assert_eq!(action.at.as_deref(), Some("block:records/detail"));
        assert_eq!(action.source, SourceId::from_layout(2), "{command}");
    }
}
