//! Tests: the three commands of the module `event` as `commands.json` of fs-module-event declares them (branch e2-dienst, 30.11.2026, not
//! on main yet) make the dialogs of the calendar: `event.create` asks title, start, end, all-day, location, note in the order and with the
//! kinds of the declaration (a time = date and time, a flag, a note over several lines), `event.update` asks the same without a required
//! field, `event.delete` asks with danger. What only the running module can say (the answer, the refusal of a skipped hour) is not tested here.
//!
//! Pattern: none (tests). Mutants (by hand, red): `time` mapped to a text; `all-day` not a flag; `note` a single line; order ignored;
//! `required` dropped on title/start/end; delete asking without danger.

use fs_components_core::ask::AskKind;
use fs_components_core::form_write::{FormWrite, Gesture};
use fs_interfaces::forms::Art;

use super::contract_tests::{cmd, fields, gate_of};
use crate::command_params::{Access, DeclaredCommand, Param, ParamKind};

fn p(name: &str, word: &str, required: bool, order: f64) -> Param {
    Param {
        name: name.into(),
        required,
        kind: Some(ParamKind::from_word(word)),
        order: Some(order),
        ..Param::default()
    }
}

/// The parameters of `event.create` (`update` = the same, none required).
fn params(required: bool) -> Vec<Param> {
    vec![
        p("title", "text", required, 1.0),
        p("start", "time", required, 2.0),
        p("end", "time", required, 3.0),
        p("all-day", "flag", false, 4.0),
        p("location", "text", false, 5.0),
        p("note", "multiline", false, 6.0),
    ]
}

#[test]
fn the_declared_words_of_the_event_params_are_the_art_words_the_host_knows() {
    assert_eq!(ParamKind::from_word("time"), ParamKind::Art(Art::Time));
    assert_eq!(ParamKind::from_word("flag"), ParamKind::Art(Art::Flag));
    assert_eq!(ParamKind::from_word("text"), ParamKind::Art(Art::Text));
    assert_eq!(
        ParamKind::from_word("multiline"),
        ParamKind::Other("multiline".into())
    );
}

#[test]
fn event_create_asks_the_six_fields_in_the_declared_order_and_kinds() {
    let (g, _) = gate_of(
        vec![cmd("event.create", params(true))],
        &[],
        "menu",
        "event.create",
    );
    let ask = g
        .ask_of(Gesture::menu_entry("event.create"), None)
        .unwrap()
        .unwrap();
    let got: Vec<_> = fields(&ask)
        .iter()
        .map(|f| (f.name.as_str(), f.kind.clone(), f.required))
        .collect();
    assert_eq!(
        got,
        [
            ("title", AskKind::Text, true),
            ("start", AskKind::DateTime, true),
            ("end", AskKind::DateTime, true),
            ("all-day", AskKind::Flag, false),
            ("location", AskKind::Text, false),
            ("note", AskKind::Multiline, false),
        ]
    );
}

#[test]
fn event_update_asks_the_same_fields_and_none_of_them_is_required() {
    let (g, _) = gate_of(
        vec![cmd("event.update", params(false))],
        &[("title", "Lunch"), ("note", "bring cake")],
        "menu",
        "event.update",
    );
    let ask = g
        .ask_of(Gesture::menu_entry("event.update"), Some("urn:uuid:1"))
        .unwrap()
        .unwrap();
    assert_eq!(fields(&ask).len(), 6);
    assert!(fields(&ask).iter().all(|f| !f.required));
    // the row's own values come in as the start of the dialog (edit, not a blank form)
    assert_eq!(fields(&ask)[0].values.len(), 1);
}

#[test]
fn event_delete_asks_with_danger() {
    let delete = DeclaredCommand {
        access: Some(Access::Delete),
        ..cmd("event.delete", Vec::new())
    };
    let (g, _) = gate_of(vec![delete], &[], "menu", "event.delete");
    let ask = g
        .ask_of(Gesture::menu_entry("event.delete"), Some("urn:uuid:1"))
        .unwrap()
        .unwrap();
    assert_eq!(ask.confirm.as_ref().map(|c| c.danger), Some(true));
}
