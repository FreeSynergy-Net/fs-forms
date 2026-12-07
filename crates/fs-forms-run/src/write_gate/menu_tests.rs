//! Tests: the lines of the menu (one per command of the place, in order; a locked line says why and is never left out; what choosing it
//! asks first), the question before a command (the parameters the module declares, filled from the record, the confirmation), and the
//! answer of the dialog (a required parameter without a value is never sent; a refusal names its field only when it carries one).
//!
//! Pattern: none (tests). Mutants (by hand, red): a locked line left out; a locked entry fires; `answered` ignored; the required
//! check removed.

use std::sync::Arc;

use fs_components_core::ask::{AskItem, AskKind};
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};
use fs_components_core::menu::Asks;

use super::WriteGate;
use super::fire_tests::{PLACE, action, text};
use crate::command_params::{declared, param};
use crate::write::fixture::{FakeWriter, REMOVE, data, field, first, records};

pub(super) const EDIT: &str = "x.edit";

/// A gate with the menu actions `actions`, the params of `EDIT` (`title` required, `note` optional), and the commands the module has;
/// the first card may what `row_may` names.
pub(super) fn gate(
    actions: Vec<crate::view::ActionView>,
    row_may: &[&str],
    w: &Arc<FakeWriter>,
) -> WriteGate {
    let mut d = data();
    d.commands.extend([EDIT.to_owned(), REMOVE.to_owned()]);
    let key = first();
    d.rows
        .iter_mut()
        .find(|r| r.key == key)
        .expect("the first card")
        .may
        .extend(row_may.iter().map(|m| (*m).to_owned()));
    let mut recs = records(w, d);
    let title = field(&data(), "title");
    recs.declared = vec![declared(
        EDIT,
        vec![param(&title, true), param("note", false)],
    )];
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(recs),
        actions: Arc::new(actions),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

pub(super) fn menu() -> Vec<crate::view::ActionView> {
    let mut edit = action(Some(PLACE), "menu", EDIT);
    edit.label = "Edit".into();
    let mut delete = action(Some(PLACE), "menu", REMOVE);
    delete.confirm = true;
    delete.label = "Delete".into();
    vec![
        edit,
        delete,
        action(Some("block:other/x"), "menu", "x.other"),
    ]
}

#[test]
fn the_lines_are_the_menu_actions_of_the_place_in_order_with_words_and_what_they_ask() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT, REMOVE], &w);
    let lines = g.menu_lines(Some(&first()));
    let names: Vec<_> = lines.iter().map(|l| l.entry.as_str()).collect();
    assert_eq!(
        names,
        [EDIT, REMOVE],
        "another place's action is not a line"
    );
    assert_eq!(lines[0].label, "Edit");
    assert_eq!(lines[0].asks, Asks::Fields);
    assert_eq!(lines[1].asks, Asks::Confirm { danger: false });
    assert!(lines.iter().all(|l| l.locked.is_none()));
}

#[test]
fn a_line_the_module_does_not_allow_is_locked_with_its_reason_never_left_out_and_never_fires() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT], &w);
    let lines = g.menu_lines(Some(&first()));
    assert_eq!(lines.len(), 2, "a locked line stays");
    let delete = lines.iter().find(|l| l.entry == REMOVE).unwrap();
    assert_eq!(
        delete.locked.as_ref().map(|r| r.code.as_str()),
        Some("locked")
    );
    assert!(
        g.fire(Gesture::menu_entry(REMOVE).answered(), Some(&first()), &[])
            .is_err()
    );
    assert!(
        w.calls.lock().unwrap().is_empty(),
        "a locked entry never reaches the module"
    );
}

#[test]
fn the_question_has_the_parameters_of_the_module_filled_from_the_row_and_the_title_is_the_word() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT], &w);
    let ask = g
        .ask_of(Gesture::menu_entry(EDIT), Some(&first()))
        .unwrap()
        .expect("a command with parameters asks");
    assert_eq!(ask.title, "Edit");
    assert!(ask.confirm.is_none());
    let fields = ask.fields();
    let title = field(&data(), "title");
    assert_eq!(
        fields
            .iter()
            .map(|f| (f.name.as_str(), f.required))
            .collect::<Vec<_>>(),
        [(title.as_str(), true), ("note", false)]
    );
    assert!(
        fields.iter().all(|f| f.kind == AskKind::Text),
        "no kind is invented"
    );
    assert!(matches!(ask.items[0], AskItem::Field(_)));
    let shown = &fields[0].values;
    assert_eq!(shown.len(), 1, "the title of the row is the value now");
    assert!(matches!(&shown[0], WriteValue::Text(t) if !t.is_empty()));
    // a create (no record) has nothing to fill
    let none = g.ask_of(Gesture::menu_entry(EDIT), None);
    assert!(none.is_err(), "a row command needs a record: {none:?}");
}

#[test]
fn a_confirmation_is_a_question_without_fields_and_a_plain_command_asks_nothing() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT, REMOVE], &w);
    let ask = g
        .ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
        .unwrap()
        .expect("confirm asks");
    assert_eq!(ask.items, Vec::new());
    assert_eq!(
        ask.confirm.as_ref().map(|c| c.message.as_str()),
        Some("Delete")
    );
    let mut plain = menu();
    plain[1].confirm = false;
    let g = gate(plain, &[EDIT, REMOVE], &w);
    assert_eq!(
        g.ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
            .unwrap(),
        None
    );
}

#[test]
fn an_answer_without_a_required_value_is_not_sent_and_names_the_field() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT], &w);
    let title = field(&data(), "title");
    let refused = g
        .fire(
            Gesture::menu_entry(EDIT).answered(),
            Some(&first()),
            &[WriteArg::text("note", "n"), text(&title, "")],
        )
        .unwrap_err();
    assert_eq!(refused.code, "form-write-missing");
    let ask = crate::ask_refused(&refused);
    assert_eq!(ask.field.as_deref(), Some(title.as_str()));
    assert!(w.calls.lock().unwrap().is_empty(), "nothing is sent");
    g.fire(
        Gesture::menu_entry(EDIT).answered(),
        Some(&first()),
        &[text(&title, "New title")],
    )
    .expect("filled: sent");
    let calls = w.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].args, [(title, "New title".to_owned())]);
}

#[test]
fn a_refusal_of_the_module_has_no_field_the_gate_does_not_make_one_up() {
    let why = fs_components_core::form_write::WriteRefused::new("some-module-code");
    let ask = crate::ask_refused(&why);
    assert_eq!(ask.field, None);
    assert_eq!(ask.reason, "some-module-code");
}
