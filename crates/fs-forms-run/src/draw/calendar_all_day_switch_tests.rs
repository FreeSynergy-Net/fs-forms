//! The flag switched INSIDE the open dialog: the question of `event.update` as in `calendar_all_day_tests.rs`, the real command
//! dialog on an offscreen surface, a click on the switch, then submit and the spy module. Where the machine has no graphics
//! adapter the tests say so and end green. Last: a command that does not ask the flag has nothing to follow.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_recorder::Headless;
use fs_components::blinc::theme::ColorScheme;
use fs_components_app::{ASK_STYLES, AskEnv, CommandDialog};
use fs_components_core::ask::{AskKind, CommandAsk};
use fs_components_core::form_write::{Gesture, WriteArg};
use fs_components_fields::Look;
use fs_components_styles::StyleId;

use super::DrawCtx;
use super::calendar_add_tests::{records, window_over};
use super::calendar_all_day_tests::{KEY, edited, kinds, question};
use crate::SourceId;
use crate::place_info::PlaceInfo;
use crate::write::fixture::FakeWriter;

/// One surface at a time: Blinc keeps theme and reactive state in process-wide singletons.
static ONE: Mutex<()> = Mutex::new(());

/// What the reader gets after one click on the switch and "Save": saved or not, what stops it, what the host is handed.
type Outcome = (bool, Vec<(String, String)>, Vec<WriteArg>);

fn switched_then_saved(ask: &CommandAsk) -> Option<Outcome> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    if !Headless::available() {
        eprintln!("skipped: no graphics adapter");
        return None;
    }
    let sent: Arc<Mutex<Vec<WriteArg>>> = Arc::default();
    let into = sent.clone();
    let dialog = CommandDialog::from_ask(ask, AskEnv::new(Look::new(StyleId::Admin, false)))
        .on_submit(move |args| {
            *into.lock().unwrap() = args;
            Ok(())
        });
    let dialog = Arc::new(dialog);
    let drawn = dialog.clone();
    let mut ui = Headless::new(1000, 900).expect("a surface");
    let css = format!(
        "{}{}{ASK_STYLES}",
        fs_components_widgets::styles(),
        fs_components_fields::field_styles()
    );
    let bundle = fs_components::blinc::cn::cn_bundle().with_css(&css);
    ui.theme(bundle, ColorScheme::Light);
    ui.mount(move |_| drawn.groups().build());
    ui.settle();
    let switch = (0..8)
        .map(|g| format!("#ask-g{g}-f-all-day-0-flag-track"))
        .find(|id| ui.find(id).is_some())
        .expect("the switch is drawn");
    ui.click(&switch);
    ui.settle();
    let done = dialog.submit();
    let problems = dialog.groups().problems();
    let args = sent.lock().unwrap().clone();
    Some((done, problems, args))
}

/// The arguments of the module call for the interval and its flag.
fn called(drawn: &DrawCtx, writer: &FakeWriter, args: &[WriteArg]) -> Vec<(String, String)> {
    drawn
        .write
        .fire(
            Gesture::menu_entry("event.update").answered(),
            Some(KEY),
            args,
        )
        .expect("accepted");
    writer.calls.lock().unwrap()[0]
        .args
        .iter()
        .filter(|(n, _)| ["start", "end", "all-day"].contains(&n.as_str()))
        .map(|(n, v)| (n.clone(), v.clone()))
        .collect()
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn switched_on_in_the_open_dialog_days_are_sent() {
    let writer = Arc::new(FakeWriter::default());
    let drawn = edited(
        &writer,
        "2026-12-24T09:00:00",
        "2026-12-26T10:00:00",
        "false",
    );
    let Some((done, problems, args)) = switched_then_saved(&question(&drawn)) else {
        return;
    };
    assert!(done, "{problems:?}");
    let want = [
        ("start", "2026-12-24"),
        ("end", "2026-12-26"),
        ("all-day", "true"),
    ]
    .map(|(n, v)| (n.to_owned(), v.to_owned()));
    assert_eq!(called(&drawn, &writer, &args), want);
}

/// A day gets no made up time: the dialog refuses at the two fields and nothing is sent.
#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn switched_off_without_a_time_the_fields_say_so_and_nothing_is_sent() {
    let writer = Arc::new(FakeWriter::default());
    let drawn = edited(&writer, "2026-12-24", "2026-12-26", "true");
    let Some((done, problems, args)) = switched_then_saved(&question(&drawn)) else {
        return;
    };
    assert!(!done, "{args:?}");
    let at: Vec<&str> = problems.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(at, ["start", "end"], "{problems:?}");
    assert_eq!(args, Vec::<WriteArg>::new());
}

/// Nothing in the dialog can switch: the fields are what the record says at the time of asking.
#[test]
fn a_command_that_does_not_ask_the_flag_gets_date_fields() {
    let writer = Arc::new(FakeWriter::default());
    let mut records = records(&writer);
    let events = &mut records.forms[0];
    for (channel, field) in [("all-day", "all-day"), ("open", "event.update")] {
        events
            .declared
            .map
            .push((channel.to_owned(), vec![field.to_owned()]));
    }
    events.commands.push("event.update".into());
    let mut row = crate::form_data::FormRow::of(
        KEY,
        &[
            ("start", "2026-12-24"),
            ("end", "2026-12-24"),
            ("all-day", "true"),
        ],
    );
    row.may = vec!["event.update".into()];
    events.rows = vec![row];
    records
        .declared
        .iter_mut()
        .find(|c| c.key == "event.update")
        .expect("event.update")
        .params
        .retain(|p| p.name != "all-day");
    let (ctx, _) = window_over(records, "calendar-month");
    let drawn = super::draw_ctx(
        &ctx,
        "calendar-grid",
        ("block:month/main", SourceId::from_layout(1)),
        (StyleId::Craft.into(), false),
        &PlaceInfo::default(),
    );
    let ask = question(&drawn);
    assert_eq!(kinds(&ask), [AskKind::Date, AskKind::Date]);
    assert!(ask.fields().iter().all(|f| f.date_while.is_none()));
}
