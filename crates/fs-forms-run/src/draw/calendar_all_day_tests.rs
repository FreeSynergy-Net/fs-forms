//! The path of editing an appointment: the month description as shipped, the question of `event.update` over the write port of the
//! main block, the REAL command dialog on it, its submit and a spy as the module. Rows and map as the module `event` gives them
//! (an all-day appointment: `full-date`, the flag under the name of the parameter).
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_app::{AskEnv, CommandDialog};
use fs_components_core::ask::{AskItem, AskKind, CommandAsk};
use fs_components_core::form_write::{Gesture, WriteArg, WriteValue};
use fs_components_fields::Look;
use fs_components_styles::StyleId;

use super::calendar_add_tests::{records, window_over};
use super::{DrawCtx, draw_ctx};
use crate::SourceId;
use crate::form_data::FormRow;
use crate::place_info::PlaceInfo;
use crate::write::fixture::FakeWriter;

pub(super) const KEY: &str = "urn:uuid:event-1";

pub(super) fn edited(writer: &Arc<FakeWriter>, start: &str, end: &str, all_day: &str) -> DrawCtx {
    let mut records = records(writer);
    let events = &mut records.forms[0];
    for (channel, field) in [("all-day", "all-day"), ("open", "event.update")] {
        events
            .declared
            .map
            .push((channel.to_owned(), vec![field.to_owned()]));
    }
    events.commands.push("event.update".into());
    let mut row = FormRow::of(
        KEY,
        &[
            ("label", "Holiday"),
            ("start", start),
            ("end", end),
            ("all-day", all_day),
        ],
    );
    row.may = vec!["event.update".into()];
    events.rows = vec![row];
    let (ctx, _) = window_over(records, "calendar-month");
    draw_ctx(
        &ctx,
        "calendar-grid",
        ("block:month/main", SourceId::from_layout(1)),
        (StyleId::Craft.into(), false),
        &PlaceInfo::default(),
    )
}

pub(super) fn question(drawn: &DrawCtx) -> CommandAsk {
    drawn
        .write
        .ask_of(Gesture::menu_entry("event.update"), Some(KEY))
        .expect("allowed")
        .expect("a dialog")
}

/// Whether the dialog lets the reader save, what stops it, and what it hands the host.
fn saved(ask: &CommandAsk) -> (bool, Vec<(String, String)>, Vec<WriteArg>) {
    let sent: Arc<Mutex<Vec<WriteArg>>> = Arc::default();
    let into = sent.clone();
    let dialog = CommandDialog::from_ask(ask, AskEnv::new(Look::new(StyleId::Admin, false)))
        .on_submit(move |args| {
            *into.lock().unwrap() = args;
            Ok(())
        });
    let done = dialog.submit();
    let problems = dialog.groups().problems();
    let args = sent.lock().unwrap().clone();
    (done, problems, args)
}

/// The values of `start` and `end` as if the reader had typed them: the field starts with them and has none of the record.
fn typed(items: &mut [AskItem]) {
    for item in items {
        match item {
            AskItem::Field(f) if f.name == "start" || f.name == "end" => {
                f.default = std::mem::take(&mut f.values);
            }
            AskItem::Field(_) => {}
            AskItem::Group(g) => typed(&mut g.items),
        }
    }
}

pub(super) fn kinds(ask: &CommandAsk) -> Vec<AskKind> {
    ask.fields()
        .into_iter()
        .filter(|f| f.name == "start" || f.name == "end")
        .map(|f| f.kind.clone())
        .collect()
}

/// The flag each of the two fields follows (`AskField::date_while`).
fn follows<'a>(ask: &'a CommandAsk, names: [&str; 2]) -> Vec<Option<&'a str>> {
    ask.fields()
        .into_iter()
        .filter(|f| names.contains(&f.name.as_str()))
        .map(|f| f.date_while.as_deref())
        .collect()
}

#[test]
fn an_all_day_appointment_can_be_saved_and_its_days_are_sent_as_dates() {
    let writer = Arc::new(FakeWriter::default());
    let drawn = edited(&writer, "2026-12-24", "2026-12-26", "true");
    let mut ask = question(&drawn);
    let (done, problems, _) = saved(&ask);
    assert!(done, "{problems:?}");

    typed(&mut ask.items);
    let (done, problems, args) = saved(&ask);
    assert!(done, "{problems:?}");
    drawn
        .write
        .fire(
            Gesture::menu_entry("event.update").answered(),
            Some(KEY),
            &args,
        )
        .expect("accepted");
    let calls = writer.calls.lock().unwrap();
    let days: Vec<(&str, &str)> = calls[0]
        .args
        .iter()
        .filter(|(n, _)| n == "start" || n == "end")
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    assert_eq!(days, [("start", "2026-12-24"), ("end", "2026-12-26")]);
}

#[test]
fn a_timed_appointment_stays_a_day_and_a_time() {
    let writer = Arc::new(FakeWriter::default());
    let drawn = edited(
        &writer,
        "2026-12-24T09:00:00",
        "2026-12-24T10:00:00",
        "false",
    );
    let mut ask = question(&drawn);
    assert_eq!(kinds(&ask), [AskKind::DateTime, AskKind::DateTime]);
    assert_eq!(follows(&ask, ["start", "end"]), [Some("all-day"); 2]);
    typed(&mut ask.items);
    let (done, problems, args) = saved(&ask);
    assert!(done, "{problems:?}");
    assert!(
        args.iter().any(|a| a.name == "start"
            && a.value == WriteValue::Time("2026-12-24T09:00:00".into())),
        "{args:?}"
    );
    // a date without a time is still no value here
    let bare = edited(&writer, "2026-12-24", "2026-12-24", "false");
    assert!(!saved(&question(&bare)).0);
}

/// The names come from the form and the map of the module: other names work the same.
#[test]
fn the_flag_and_the_ends_are_the_fields_the_module_maps_to_the_relation() {
    let writer = Arc::new(FakeWriter::default());
    let mut records = records(&writer);
    let events = &mut records.forms[0];
    events.declared.map = [
        ("start", "from"),
        ("end", "till"),
        ("all-day", "whole"),
        ("open", "event.update"),
    ]
    .map(|(c, f)| (c.to_owned(), vec![f.to_owned()]))
    .to_vec();
    events.commands.push("event.update".into());
    let mut row = FormRow::from_values(
        KEY,
        Vec::new(),
        &events.declared.map,
        [
            ("from", "2026-12-24"),
            ("till", "2026-12-24"),
            ("whole", "true"),
        ],
    );
    row.may = vec!["event.update".into()];
    events.rows = vec![row];
    let update = records
        .declared
        .iter_mut()
        .find(|c| c.key == "event.update")
        .expect("event.update");
    for p in &mut update.params {
        p.name = match p.name.as_str() {
            "start" => "from".into(),
            "end" => "till".into(),
            "all-day" => "whole".into(),
            _ => p.name.clone(),
        };
    }
    let (ctx, _) = window_over(records, "calendar-month");
    let drawn = draw_ctx(
        &ctx,
        "calendar-grid",
        ("block:month/main", SourceId::from_layout(1)),
        (StyleId::Craft.into(), false),
        &PlaceInfo::default(),
    );
    let mut ask = question(&drawn);
    assert_eq!(follows(&ask, ["from", "till"]), [Some("whole"); 2]);
    let got: Vec<_> = ask
        .fields()
        .into_iter()
        .filter(|f| f.name == "from" || f.name == "till")
        .map(|f| f.kind.clone())
        .collect();
    assert_eq!(got, [AskKind::DateTime, AskKind::DateTime]);
    // the flag is on: the dialog shows days and saves them as days
    for item in &mut ask.items {
        defaults(item);
    }
    let (done, problems, args) = saved(&ask);
    assert!(done, "{problems:?}");
    for name in ["from", "till"] {
        let day = WriteValue::Time("2026-12-24".into());
        assert!(
            args.iter().any(|a| a.name == name && a.value == day),
            "{args:?}"
        );
    }
}

/// As `typed`, for every field: what the record holds counts as entered.
fn defaults(item: &mut AskItem) {
    match item {
        AskItem::Field(f) => f.default = std::mem::take(&mut f.values),
        AskItem::Group(g) => g.items.iter_mut().for_each(defaults),
    }
}
