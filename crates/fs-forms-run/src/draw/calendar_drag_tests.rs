//! The path of a dragged appointment: the month and week views of the shipped description, the gesture `drop` (what the grid fires with the
//! new `start` and `end`) over the write port of the main block, and a spy as the module. The module also binds a DISPLAY field
//! (the lane of the form) its update command does not declare.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{Gesture, WriteArg, WriteValue};
use fs_components_styles::StyleId;
use fs_forms_bind::Basic;

use super::calendar_add_tests::{records, window_over};
use super::draw_ctx;
use crate::SourceId;
use crate::command_params::{declared, param};
use crate::form_data::FormRow;
use crate::place_info::PlaceInfo;
use crate::write::fixture::FakeWriter;

const KEY: &str = "urn:uuid:event-1";

/// The records with ONE appointment the person may change; the module binds `open` (first) and, when `moves`, `move` to `event.update`.
fn dragged(
    writer: &Arc<FakeWriter>,
    page: &str,
    moves: bool,
) -> (super::DrawCtx, Gesture<'static>) {
    let mut records = records(writer);
    let events = &mut records.forms[0];
    let channels: &[&str] = if moves { &["open", "move"] } else { &["open"] };
    for channel in channels {
        events
            .declared
            .map
            .push(((*channel).to_owned(), vec!["event.update".to_owned()]));
    }
    events
        .declared
        .fields
        .push(("start".into(), Basic::DateTime));
    events.commands.push("event.update".into());
    events
        .declared
        .map
        .push(("lane".into(), vec!["calendar".into()]));
    let mut row = FormRow::of(KEY, &[("label", "Dentist"), ("lane", "Private")]);
    row.may = vec!["event.update".into()];
    events.rows = vec![row];
    records.declared.retain(|c| c.key != "event.update");
    let params = ["id", "title", "start", "end"].map(|n| param(n, n == "id"));
    records
        .declared
        .push(declared("event.update", params.to_vec()));
    let (ctx, _) = window_over(records, "calendar");
    assert!(ctx.views.show(page), "{page} is a view of the calendar");
    let drawn = draw_ctx(
        &ctx,
        "calendar-grid",
        ("block:calendar/main", SourceId::from_layout(1)),
        (StyleId::Craft, false),
        &PlaceInfo::default(),
    );
    (drawn, Gesture::new("drop"))
}

fn new_times() -> Vec<WriteArg> {
    ["start", "end"]
        .into_iter()
        .map(|name| WriteArg {
            name: name.to_owned(),
            value: WriteValue::Time("2026-12-09T10:00:00".into()),
        })
        .collect()
}

#[test]
fn a_dragged_appointment_is_updated_with_its_new_times() {
    for page in ["month", "week"] {
        let writer = Arc::new(FakeWriter::default());
        let (drawn, drop) = dragged(&writer, page, true);
        assert!(drawn.write.may_fire(drop, Some(KEY)).is_ok(), "{page}");
        drawn
            .write
            .fire(drop, Some(KEY), &new_times())
            .unwrap_or_else(|e| panic!("{page}: {e:?}"));
        let calls = writer.calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "{page}: {calls:?}");
        assert_eq!(calls[0].command, "event.update");
        let names: Vec<&str> = calls[0].args.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["start", "end"], "{page}");
    }
}

/// Without the channel `move` the drag is locked: `open` writes nothing and must not carry it.
#[test]
fn without_a_move_channel_a_drag_is_locked_and_sends_nothing() {
    let writer = Arc::new(FakeWriter::default());
    let (drawn, drop) = dragged(&writer, "month", false);
    assert!(drawn.write.may_fire(drop, Some(KEY)).is_err());
    assert!(drawn.write.fire(drop, Some(KEY), &new_times()).is_err());
    assert!(writer.calls.lock().unwrap().is_empty());
}

fn with_lane(lane: &str) -> Vec<WriteArg> {
    let mut args = new_times();
    args.push(WriteArg {
        name: "lane".to_owned(),
        value: WriteValue::Text(lane.to_owned()),
    });
    args
}

#[test]
fn a_drop_within_the_same_lane_sends_the_times_only() {
    let writer = Arc::new(FakeWriter::default());
    let (drawn, drop) = dragged(&writer, "week", true);
    drawn
        .write
        .fire(drop, Some(KEY), &with_lane("Private"))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let calls = writer.calls.lock().unwrap();
    let names: Vec<&str> = calls[0].args.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["start", "end"]);
}

/// A drop that would change what the command does not declare is refused as a whole, with a sentence: never the times alone.
#[test]
fn a_drop_into_another_lane_is_refused_and_nothing_is_sent() {
    for lane in ["Work", ""] {
        let writer = Arc::new(FakeWriter::default());
        let (drawn, drop) = dragged(&writer, "week", true);
        let refused = drawn
            .write
            .fire(drop, Some(KEY), &with_lane(lane))
            .expect_err(lane);
        assert_eq!(refused.code, "form-write-undeclared", "{lane}");
        assert!(writer.calls.lock().unwrap().is_empty(), "{lane}");
        // the grid shows `say(code)` as its toast
        assert_eq!(
            (drawn.say)(&refused.code),
            "This cannot be changed by dragging; nothing was changed",
            "{lane}"
        );
    }
}
