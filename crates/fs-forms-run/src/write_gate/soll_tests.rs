//! Tests of the open points of the reviews of the calendar chain (SOLL cards): a title that itself holds `{$`, a word id the words do not
//! know, a command without parameters whose record is the id, the way of a gesture at a slot with `args` (not answered: the channel; an
//! answered confirmation without fields), and the values of the preset of the calendar (`Time`, `Flag`) through the answered way.
//!
//! Pattern: none (tests). Mutants (by hand, red): the old guard `said.contains("{$")` (the title with `{$` loses its question); the check
//! of `said == id` removed (the raw word id is asked); the early return of `require` back (the id of a command without parameters is
//! sent); `answered` alone choosing the command way (the not answered gesture leaves the channel).

use crate::SourceId;

use std::sync::Arc;

use fs_components_core::form_read::FieldValue;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};

use super::WriteGate;
use super::fire_tests::{PLACE, action, text};
use super::record_params_tests::{ASK, commands, gate, gate_over};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::write::fixture::{
    CREATE, FakeWriter, MOVE, REMOVE, column_of, data, field, first, records,
};

/// The gate of `record_params_tests` over a record whose title is `title`.
fn titled(title: &str) -> WriteGate {
    let mut d = data();
    let field = crate::write::naming_field(&d).expect("a naming field");
    let channel = d
        .declared
        .map
        .iter()
        .find(|(_, f)| f.contains(&field))
        .map(|(c, _)| c.clone())
        .expect("the channel of the naming field");
    let key = first();
    let row = d.rows.iter_mut().find(|r| r.key == key).expect("the row");
    row.values.retain(|(c, _)| *c != channel);
    row.values
        .push((channel.clone(), vec![FieldValue::new(&field, title)]));
    gate_over(&Arc::new(FakeWriter::default()), commands(), d)
}

#[test]
fn a_title_that_holds_a_placeholder_is_text_and_the_question_stays() {
    let g = titled("Kosten {$x}");
    let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
    assert_eq!(
        g.question_text(decl.as_ref(), Some(&first())).as_deref(),
        Some("Delete the card \u{201c}Kosten {$x}\u{201d}?")
    );
}

#[test]
fn a_placeholder_the_message_itself_leaves_open_is_never_shown() {
    let mut g = titled("Plakat");
    g.say = Arc::new(|k: &str| {
        if k == ASK {
            "Delete {$other}?".to_owned()
        } else {
            k.to_owned()
        }
    });
    let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
    assert_eq!(g.question_text(decl.as_ref(), Some(&first())), None);
}

#[test]
fn a_word_id_the_words_do_not_know_is_no_question_the_word_of_the_command_comes() {
    let mut g = gate(&Arc::new(FakeWriter::default()), commands());
    g.say = Arc::new(|k: &str| k.to_owned()); // every id comes back as itself
    let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
    assert_eq!(g.question_text(decl.as_ref(), Some(&first())), None);
    assert_eq!(g.question_text(decl.as_ref(), None), None);
    let ask = g
        .ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
        .unwrap()
        .expect("a delete still asks");
    let message = ask.confirm.expect("a confirmation").message;
    assert_ne!(message, ASK, "never the raw word id as a question");
    assert_ne!(message, "");
}

/// A command with no parameters declared whose id is the record (`one_of`), like a module that says only that.
fn bare_delete() -> Vec<DeclaredCommand> {
    let mut delete = declared(REMOVE, Vec::new());
    delete.one_of = vec![vec!["id".to_owned(), "record".to_owned()]];
    vec![delete]
}

#[test]
fn what_the_record_supplies_is_refused_as_an_argument_even_when_no_parameters_are_declared() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(&w, bare_delete());
    let refused = g
        .fire(
            Gesture::menu_entry(REMOVE).answered(),
            Some(&first()),
            &[text("id", "urn:uuid:other")],
        )
        .unwrap_err();
    assert_eq!(refused.code, "form-write-unknown");
    assert!(w.calls.lock().unwrap().is_empty(), "nothing was sent");
    // a name nobody supplies stays unchecked while the module declares nothing, and the plain call still runs
    g.fire(
        Gesture::menu_entry(REMOVE).answered(),
        Some(&first()),
        &[text("whatever", "x")],
    )
    .expect("no declaration, no check by name");
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}

fn create_gate(w: &Arc<FakeWriter>, params: bool, confirm: bool) -> WriteGate {
    let mut r = records(w, data());
    if params {
        // the dialog asks `title`; the channel way writes the fields of the module, which the command declares too
        let d = data();
        let mut params = vec![param("title", true)];
        params.extend(["title", "column"].map(|c| param(&field(&d, c), false)));
        r.declared = vec![declared(CREATE, params)];
    }
    let mut a = action(Some(PLACE), "quick-add", CREATE);
    a.confirm = confirm;
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(r),
        actions: Arc::new(vec![a]),
        form: "cards-in-columns".into(),
        block: "calendar-grid".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

#[test]
fn a_gesture_not_answered_at_a_slot_with_args_goes_through_the_channel_even_with_declared_parameters()
 {
    let d = data();
    let (title_field, column_field) = (field(&d, "title"), field(&d, "column"));
    let column = column_of(&d, &first());
    let given = [text("title", "A"), text("column", &column)];
    let w = Arc::new(FakeWriter::default());
    create_gate(&w, true, false)
        .fire(Gesture::new("quick-add"), None, &given)
        .expect("the channel way takes the names of the channels");
    assert_eq!(
        w.calls.lock().unwrap()[0].args,
        [(title_field, "A".to_owned()), (column_field, column)],
        "named as the module names the fields of the channels, not as the dialog names them"
    );
    // the same values answered go as they are named (the declared name), the way the dialog sends them
    let w = Arc::new(FakeWriter::default());
    create_gate(&w, true, false)
        .fire(
            Gesture::new("quick-add").answered(),
            None,
            &[text("title", "A")],
        )
        .expect("accepted");
    assert_eq!(
        w.calls.lock().unwrap()[0].args,
        [("title".to_owned(), "A".to_owned())]
    );
}

#[test]
fn an_answered_confirmation_without_fields_at_a_slot_with_args_still_reaches_the_module_once() {
    let w = Arc::new(FakeWriter::default());
    let mut a = action(Some(PLACE), "drop", MOVE);
    a.confirm = true;
    let mut g = create_gate(&w, false, false);
    g.actions = Arc::new(vec![a]);
    g.block = "board".into();
    let col = text(
        "column",
        &crate::write::fixture::other_column(&data(), &first()),
    );
    let refused = g
        .fire(
            Gesture::new("drop"),
            Some(&first()),
            std::slice::from_ref(&col),
        )
        .unwrap_err();
    assert_eq!(refused.code, "confirm-needed");
    assert!(w.calls.lock().unwrap().is_empty());
    g.fire(Gesture::new("drop").answered(), Some(&first()), &[col])
        .expect("after the answer");
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}

#[test]
fn the_preset_of_the_calendar_with_a_time_and_a_flag_is_carried_as_text_to_the_module() {
    let w = Arc::new(FakeWriter::default());
    let mut r = records(&w, data());
    r.declared = vec![declared(
        CREATE,
        vec![
            param("title", true),
            param("start", true),
            param("all-day", false),
        ],
    )];
    let mut g = create_gate(&w, false, false);
    g.records = Arc::new(r);
    let arg = |n: &str, v: WriteValue| WriteArg {
        name: n.into(),
        value: v,
    };
    g.fire(
        Gesture::new("quick-add").answered(),
        None,
        &[
            text("title", "Plakat"),
            arg("start", WriteValue::Time("2026-11-27T09:00:00Z".into())),
            arg("all-day", WriteValue::Flag(true)),
        ],
    )
    .expect("a time and a flag are values the host knows");
    assert_eq!(
        w.calls.lock().unwrap()[0].args,
        [
            ("title".to_owned(), "Plakat".to_owned()),
            ("start".to_owned(), "2026-11-27T09:00:00Z".to_owned()),
            ("all-day".to_owned(), "true".to_owned()),
        ]
    );
}
