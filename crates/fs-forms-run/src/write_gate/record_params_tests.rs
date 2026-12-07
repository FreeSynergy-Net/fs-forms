//! Tests: what the chosen record supplies is not asked. The two commands are written by hand after the declaration of the event module
//! (`catalog/commands.json` of fs-event at ff814d68): `event.update` has the parameters `id` (first, order 1), `title`, `start`, ...
//! and `event.delete` has only `id`, `access = delete`, `question = event.ask.delete`; both with `one_of = [["id","record"]]`.
//!
//! Pattern: none (tests). Mutants (by hand, red): `supplied_by_record` returning nothing (the id is a field again, the delete dialog
//! has a field and a plain confirmation turns into the dialog "Save"); the question not filled (a raw `{$name}` or the bare word).

use crate::{FormAt, SourceId};

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::menu::Asks;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{Access, DeclaredCommand, declared, param};
use crate::write::fixture::{FakeWriter, REMOVE, data, first, records};

const EDIT: &str = "x.edit";
pub(super) const ASK: &str = "x.ask.delete";

/// A module's message with a variable: it exists only WITH its value, like a real MF2 message (without it the id comes back).
struct Named;

impl crate::module_words::SayWith for Named {
    fn say_with(&self, k: &str, args: &fs_components_words::Args) -> String {
        match (k == ASK, args.get("name")) {
            (true, Some(fs_components_words::Value::Text(n))) => {
                format!("Delete the card \u{201c}{n}\u{201d}?")
            }
            _ => k.to_owned(),
        }
    }
}

pub(super) fn commands() -> Vec<DeclaredCommand> {
    let one_of = vec![vec!["id".to_owned(), "record".to_owned()]];
    let mut edit = declared(EDIT, vec![param("id", false), param("title", true)]);
    edit.one_of.clone_from(&one_of);
    let mut delete = declared(REMOVE, vec![param("id", false)]);
    delete.one_of = one_of;
    delete.access = Some(Access::Delete);
    delete.question = Some(ASK.to_owned());
    vec![edit, delete]
}

pub(super) fn gate(w: &Arc<FakeWriter>, cmds: Vec<DeclaredCommand>) -> WriteGate {
    gate_over(w, cmds, data())
}

/// The same over the data `d` (a test that needs a record with a title of its own).
pub(super) fn gate_over(
    w: &Arc<FakeWriter>,
    cmds: Vec<DeclaredCommand>,
    mut d: crate::form_data::FormData,
) -> WriteGate {
    d.commands.extend([EDIT.to_owned(), REMOVE.to_owned()]);
    let key = first();
    d.rows
        .iter_mut()
        .find(|r| r.key == key)
        .expect("the first card")
        .may
        .extend([EDIT.to_owned(), REMOVE.to_owned()]);
    let mut recs = records(w, d);
    recs.declared = cmds;
    let say: Arc<dyn crate::module_words::SayWith> = Arc::new(Named);
    let actions = vec![
        action(Some(PLACE), "menu", EDIT),
        action(Some(PLACE), "menu", REMOVE),
    ];
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(recs),
        actions: Arc::new(actions),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say,
    }
}

#[test]
fn the_id_the_record_supplies_is_no_field_of_the_edit_dialog_the_other_parameters_stay() {
    let g = gate(&Arc::new(FakeWriter::default()), commands());
    let ask = g
        .ask_of(Gesture::menu_entry(EDIT), Some(&first()))
        .unwrap()
        .expect("the edit asks");
    let names: Vec<String> = ask.fields().iter().map(|f| f.name.clone()).collect();
    assert_eq!(names, ["title"], "no id field: the record is the id");
}

#[test]
fn without_a_record_nothing_supplies_the_id_so_it_is_still_asked() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(&w, commands());
    assert_eq!(
        g.asked_params(EDIT, None)
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["id", "title"]
    );
}

#[test]
fn the_delete_dialog_is_the_question_of_the_module_with_the_name_of_the_record_and_has_no_field() {
    let g = gate(&Arc::new(FakeWriter::default()), commands());
    let ask = g
        .ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
        .unwrap()
        .expect("a delete asks");
    assert!(ask.items.is_empty(), "no field: {:?}", ask.items);
    let confirm = ask.confirm.expect("a confirmation");
    assert!(confirm.danger);
    let name = g
        .records
        .prefill(
            FormAt::unsaid("cards-in-columns"),
            &first(),
            &g.records
                .naming_field(FormAt::unsaid("cards-in-columns"))
                .expect("a naming field"),
        )
        .remove(0);
    assert_eq!(
        confirm.message,
        format!("Delete the card \u{201c}{name}\u{201d}?")
    );
    // the menu line says the same: a confirmation, not fields
    let lines = g.menu_lines(Some(&first()));
    let line = lines.iter().find(|l| l.entry == REMOVE).unwrap();
    assert_eq!(line.asks, Asks::Confirm { danger: true });
}

#[test]
fn a_question_the_records_cannot_name_is_the_question_without_the_title_never_a_raw_placeholder() {
    let g = gate(&Arc::new(FakeWriter::default()), commands());
    let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
    for record in [Some("no-such-record"), None] {
        let said = g.question_text(decl.as_ref(), record).expect("a question");
        assert!(!said.contains("{$"), "{said}");
        assert!(said.starts_with("Delete the card"), "{said}");
    }
}

#[test]
fn a_question_without_the_variable_is_shown_as_the_module_says_it() {
    let mut g = gate(&Arc::new(FakeWriter::default()), commands());
    g.say = Arc::new(|k: &str| {
        if k == ASK {
            "Really delete?".to_owned()
        } else {
            k.to_owned()
        }
    });
    let ask = g
        .ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
        .unwrap()
        .expect("asks");
    assert_eq!(ask.confirm.expect("confirm").message, "Really delete?");
}

#[test]
fn an_argument_the_record_supplies_is_refused_with_a_record() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(&w, commands());
    let id = fs_components_core::form_write::WriteArg::text("id", "urn:uuid:other");
    let refused = g
        .fire(
            Gesture::menu_entry(REMOVE).answered(),
            Some(&first()),
            &[id],
        )
        .unwrap_err();
    assert_eq!(refused.code, "form-write-unknown");
    assert!(w.calls.lock().unwrap().is_empty());
}

#[test]
fn the_answered_delete_reaches_the_module_with_the_record_and_no_id_argument() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(&w, commands());
    g.fire(Gesture::menu_entry(REMOVE).answered(), Some(&first()), &[])
        .expect("the record is the id: nothing is missing");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].command, REMOVE);
    assert_eq!(calls[0].record.as_deref(), Some(first().as_str()));
    assert!(
        calls[0].args.is_empty(),
        "the id is the record, not an argument"
    );
}
