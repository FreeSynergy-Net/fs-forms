//! The path of a dragged appointment: the month and week descriptions as shipped, the gesture `drop` (what the grid fires with the
//! new `start` and `end`) over the write port of the main block, and a spy as the module.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::form_write::{Gesture, WriteArg, WriteValue};
use fs_components_styles::StyleId;
use fs_forms_bind::Basic;

use super::calendar_add_tests::{records, window_over};
use super::draw_ctx;
use crate::SourceId;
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
    let mut row = FormRow::of(KEY, &[("label", "Dentist")]);
    row.may = vec!["event.update".into()];
    events.rows = vec![row];
    let (ctx, _) = window_over(records, &format!("calendar-{page}"));
    let drawn = draw_ctx(
        &ctx,
        "calendar-grid",
        (&format!("block:{page}/main"), SourceId::from_layout(1)),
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
