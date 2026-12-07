//! Tests: a parameter the module gives a `source` (planning 0.3.0: `column` of `task.create` and `card.move`, scope
//! `lanes:column:{board}`) is no free text field in the dialog: the field carries the source and the names it needs, and the options
//! the dialog gets are the columns of the CHOSEN board, read through the records of the module (`todo`, `doing`, `done`, `closed` by
//! key, the column's name as the word). Without `source` the field stays as declared. Mutants (by hand, red): the source dropped from
//! the field; the board not put into the scope (both boards give the same columns); the word taken from the key.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::ask::{AskItem, AskKind};
use fs_components_core::choice_source::{ChoiceRefused, ChoiceSource};
use fs_components_core::form_write::{FormWrite, Gesture};
use fs_module::CommandKind;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::choice_records::RecordChoices;
use crate::form_data::{FormRecords, FormRow};
use crate::write::fixture::{FakeWriter, data};

const CREATE: &str = "task.create";
const ROWS: &str = "rows@1.0.0";

fn columns(of: &[(&str, &str)]) -> Vec<FormRow> {
    of.iter()
        .map(|(k, l)| FormRow::of(k, &[("label", l)]))
        .collect()
}

fn records(catalog: &str) -> (Arc<FormRecords>, Arc<FakeWriter>) {
    let writer = Arc::new(FakeWriter::default());
    let boards = [
        (
            "b1",
            &[
                ("todo", "To do"),
                ("doing", "Doing"),
                ("done", "Done"),
                ("closed", "Closed"),
            ][..],
        ),
        ("b2", &[("backlog", "Backlog"), ("shipped", "Shipped")][..]),
    ];
    *writer.pages.lock().unwrap() = boards
        .iter()
        .map(|(b, c)| (ROWS.to_owned(), format!("lanes:column:{b}"), columns(c)))
        .collect();
    let mut d = data();
    d.commands.push(CREATE.to_owned());
    d.may.push(CREATE.to_owned());
    let declared = fs_module::read_commands(catalog, |_| CommandKind::Set).expect("catalog");
    let records = FormRecords {
        provider: "planning".into(),
        forms: vec![d],
        writer: Some(writer.clone()),
        declared,
        ..FormRecords::default()
    };
    (Arc::new(records), writer)
}

fn gate(records: Arc<FormRecords>) -> WriteGate {
    WriteGate {
        source: crate::SourceId::UNSAID,
        records,
        actions: Arc::new(vec![action(Some(PLACE), "activate", CREATE)]),
        form: "cards-in-columns".into(),
        block: "empty-state".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

const WITH_SOURCE: &str = include_str!("../../tests/fixtures/b8/planning-0.3.0-commands.json");
const WITHOUT_SOURCE: &str = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");

fn column_of(g: &WriteGate) -> fs_components_core::ask::AskField {
    let ask = g.ask_of(Gesture::new("activate"), None).unwrap().unwrap();
    ask.items
        .iter()
        .flat_map(AskItem::fields)
        .find(|f| f.name == "column")
        .cloned()
        .expect("the field column")
}

#[test]
fn the_column_of_new_task_carries_the_source_of_the_module_and_the_board_it_needs() {
    let (r, _) = records(WITH_SOURCE);
    let field = column_of(&gate(r));
    let source = field.source.expect("a source: no free text field");
    assert_eq!(
        (
            source.form.as_str(),
            source.scope.as_str(),
            source.needs.as_slice()
        ),
        (ROWS, "lanes:column:{board}", &["board".to_owned()][..])
    );
}

#[test]
fn without_a_source_the_field_stays_free_text() {
    let (r, _) = records(WITHOUT_SOURCE);
    let field = column_of(&gate(r));
    assert!(field.source.is_none());
    assert!(matches!(field.kind, AskKind::Text));
}

fn choices(
    r: Arc<FormRecords>,
    board: &str,
) -> Result<Option<Vec<(String, String)>>, ChoiceRefused> {
    let source = column_of(&gate(r.clone())).source.expect("a source");
    RecordChoices(r).choices(&source, &[("board".to_owned(), board.to_owned())])
}

#[test]
fn the_options_are_the_columns_of_the_chosen_board_key_and_name() {
    let (r, _) = records(WITH_SOURCE);
    let b1 = choices(r.clone(), "b1").unwrap().unwrap();
    let keys: Vec<&str> = b1.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["todo", "doing", "done", "closed"]);
    assert_eq!(b1[0], ("todo".to_owned(), "To do".to_owned()));
    let b2 = choices(r, "b2").unwrap().unwrap();
    assert_eq!(b2.len(), 2, "the other board has its own columns: {b2:?}");
}

#[test]
fn no_board_chosen_or_a_board_the_module_does_not_know_leaves_the_field_free_text() {
    let (r, _) = records(WITH_SOURCE);
    assert_eq!(choices(r.clone(), "").unwrap_err().code, "scope");
    assert_eq!(
        choices(r, "nope").unwrap_err().code,
        "form-source-unknown-scope"
    );
}

// The whole fs-forms half of the chain, menu path. The board the page chose (an IRI,
// as the select keeps it) reaches the dialog as the hidden `board` field through `ScopedWrite::ask_of` -> `bind_scope`; the dialog
// reads the values of `needs` from its fields (as fs-components 0.2.3 `sourced::value_of` does) and asks `RecordChoices`.
#[test]
fn the_chosen_board_of_the_page_reaches_the_choices_through_bind_scope() {
    use fs_components_core::form_write::{FormWrite, WriteValue};
    use fs_components_core::page_scope::PageScope;
    const IRI: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";
    let (r, w) = records(WITH_SOURCE);
    w.pages.lock().unwrap().push((
        ROWS.to_owned(),
        format!("lanes:column:{IRI}"),
        columns(&[("todo", "To do"), ("done", "Done")]),
    ));
    let scope = crate::page_scope::HostScope::new();
    scope.choose("boards", Some(IRI));
    let scoped = crate::page_scope::ScopedWrite {
        inner: Arc::new(gate(r.clone())),
        scope: scope.clone(),
    };
    let ask = scoped
        .ask_of(Gesture::new("activate"), None)
        .unwrap()
        .unwrap();
    let fields = ask.fields();
    let board = fields.iter().find(|f| f.name == "board").expect("board");
    assert!(board.hidden, "bound to the chosen board: hidden");
    assert_eq!(board.values, vec![WriteValue::Text(IRI.to_owned())]);
    let column = fields.iter().find(|f| f.name == "column").expect("column");
    let source = column.source.clone().expect("source");
    let args: Vec<(String, String)> = source
        .needs
        .iter()
        .map(|n| {
            let v = fields
                .iter()
                .find(|f| &f.name == n)
                .and_then(|f| f.values.first())
                .map(|v| match v {
                    WriteValue::Text(t) => t.clone(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            (n.clone(), v)
        })
        .collect();
    let got = RecordChoices(r).choices(&source, &args).unwrap().unwrap();
    assert_eq!(
        got,
        vec![
            ("todo".to_owned(), "To do".to_owned()),
            ("done".to_owned(), "Done".to_owned())
        ]
    );
}
