//! The views carry the source (MW-1b), on the shipped tasks descriptions: tasks and boards are both `rows`, and the board menu reaches
//! the Board rows, also where another `rows` source stands before them (`list.toml`: Task; `board-swimlanes.toml`: Lane). The
//! question of a gate takes the source to the options of its fields, and two placements of one block are fed each by their source.
//!
//! Pattern: none (tests). Mutants (by hand, red): `from_layout` drops the source of a menu line; `bound_to` sets no token.

use std::sync::{Arc, Mutex};

use fs_components_core::ask::AskSource;
use fs_components_core::choice_source::ChoiceSource;
use fs_components_core::form_write::WriteArg;
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_core::page_scope::PageScope;

use super::{FormAt, SourceId};
use crate::choice_records::{RecordChoices, bound_to};
use crate::command_params::{Access, declared, param};
use crate::feed::Feed;
use crate::file::FileLink;
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::link::LayoutLink;
use crate::menu_run::{resolved, run};
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::{Coded, MenuState, View};
use crate::write::fixture::{FakeWriter, data};

const RENAME: &str = "board.rename";
const DELETE: &str = "board.delete";
const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

fn tasks(file: &str) -> View {
    let path = format!("{}/../../forms/tasks/{file}", env!("CARGO_MANIFEST_DIR"));
    FileLink::new(path, "en")
        .resolve("", "")
        .expect("the description reads")
}

/// `rows` of one source: one row `key` that may be renamed and deleted when it is a board.
fn rows(source: u32, data_type: &str, key: &str) -> FormData {
    let mut d = data();
    "rows".clone_into(&mut d.declared.form.name);
    d.source = source;
    data_type.clone_into(&mut d.data_type);
    d.commands = vec![RENAME.to_owned(), DELETE.to_owned()];
    let mut row = FormRow::of(key, &[("label", key)]);
    if data_type == "Board" {
        row.may.clone_from(&d.commands);
    }
    d.rows = vec![row];
    d
}

fn records(writer: &Arc<FakeWriter>, forms: Vec<FormData>) -> FormRecords {
    let mut delete = declared(DELETE, Vec::new());
    delete.access = Some(Access::Delete);
    FormRecords {
        forms,
        writer: Some(writer.clone()),
        declared: vec![declared(RENAME, vec![param("name", true)]), delete],
        ..FormRecords::default()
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

/// Chooses the board, uses the menu line `command` and answers its dialog: the call the module gets.
fn use_line(view: &View, forms: Vec<FormData>, command: &str) -> (u32, String, Option<String>) {
    let writer = Arc::new(FakeWriter::default());
    let mut click = crate::menu_run::tests::click(Arc::new(records(&writer, forms)));
    let (scope, asked) = (HostScope::new(), Arc::new(Asked::default()));
    scope.choose("boards", Some(BOARD));
    click.scope = scope;
    click.overlays = asked.clone();
    let lines = resolved(view, Some(&click));
    let line = lines.iter().find(|l| l.id == command).expect("the line");
    assert_eq!(line.state, MenuState::Enabled, "{command} is open");
    assert!(run(&lines, &click, command));
    let request = asked.0.lock().unwrap().take().expect("the dialog");
    let args = if command == RENAME {
        vec![WriteArg::text("name", "Work")]
    } else {
        Vec::new()
    };
    (request.on_submit)(args).expect("accepted");
    let call = writer.calls.lock().unwrap().remove(0);
    (call.source.number(), call.command, call.record)
}

#[test]
fn board_rename_and_delete_reach_the_board_rows_of_the_tasks_descriptions() {
    let list = vec![rows(1, "Task", "task"), rows(2, "Board", BOARD)];
    let swimlanes = vec![
        rows(1, "Task", "task"),
        rows(2, "Lane", "lane"),
        rows(3, "Board", BOARD),
    ];
    for (file, board, forms) in [
        ("list.toml", 2, list),
        ("board-swimlanes.toml", 3, swimlanes),
    ] {
        let view = tasks(file);
        for command in [RENAME, DELETE] {
            assert_eq!(
                use_line(&view, forms.clone(), command),
                (board, command.to_owned(), Some(BOARD.to_owned())),
                "{file}"
            );
        }
        let w = Arc::new(FakeWriter::default());
        assert_eq!(
            crate::unsaid::notices(&view, &records(&w, forms)),
            Vec::<Coded>::new(),
            "{file}: every asker says its source"
        );
    }
}

/// Records that keep which source a page was asked for.
#[derive(Default)]
struct Pages(Mutex<Vec<(u32, String)>>);

impl Records for Pages {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn page(&self, at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        let asked = (at.source.number(), scope.to_owned());
        self.0.lock().unwrap().push(asked);
        Ok(None)
    }
}

#[test]
fn the_options_of_a_field_are_asked_of_the_source_whose_gate_built_the_question() {
    let pages = Arc::new(Pages::default());
    let plain = AskSource::new("rows@1.0.0", "lanes:column:{board}", &["board"]);
    let args = [("board".to_owned(), "b1".to_owned())];
    let choices = RecordChoices(pages.clone());
    for source in [SourceId::from_layout(2), SourceId::UNSAID] {
        let ask = bound_to(source, plain.clone());
        assert_eq!(ask.scope, plain.scope, "nothing is coded into the scope");
        assert_eq!(choices.choices(&ask, &args), Ok(None));
    }
    let scope = "lanes:column:b1".to_owned();
    assert_eq!(*pages.0.lock().unwrap(), [(2, scope.clone()), (0, scope)]);
}

#[test]
fn two_placements_of_one_block_are_fed_each_by_their_source() {
    let writer = Arc::new(FakeWriter::default());
    let forms = vec![rows(1, "Task", "task"), rows(2, "Board", BOARD)];
    let r = records(&writer, forms);
    let feed = |source: u32, data_type: &str| Feed {
        block: "select".to_owned(),
        source,
        data_type: data_type.to_owned(),
        heads: Vec::new(),
        slot_locks: Vec::new(),
    };
    let feeds = [feed(1, "Task"), feed(2, "Board")];
    let keys = |source: u32| -> Vec<String> {
        let at = ("select", SourceId::from_layout(source));
        let input = crate::lanes::placed_at(&r, at, &feeds).input;
        input.rows.into_iter().map(|row| row.key).collect()
    };
    assert_eq!(keys(1), ["task"]);
    assert_eq!(keys(2), [BOARD]);
    assert_eq!(keys(0), Vec::<String>::new(), "no word which: nothing");
}
