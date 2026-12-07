//! Tests: `WriteValue::Clear` (the field has no value any more) goes through the host as an EMPTY text, on the channel way (a drop that
//! takes the lane away) and on the command way (a dialog that cleared a field): the module gets `(name, "")`, never nothing and never
//! the old value. A required parameter cleared is refused at the field (`form-write-missing{field}`) in the gate of the dialog branch
//! (not in this one: the gate here declares no parameters).
//!
//! Pattern: none (tests). Mutant (by hand, red): the arm `WriteValue::Clear` of `text_of` removed (the call is refused as an unknown
//! kind of value).

use crate::FormAt;
use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};

use super::WriteGate;
use super::fire_tests::{PLACE, action, gate, text};
use crate::records::{Records, SideItem};
use crate::write::fixture::{FakeWriter, MOVE as MOVE_KEY, data, field, first, other_column};

fn clear(name: &str) -> WriteArg {
    WriteArg {
        name: name.to_owned(),
        value: WriteValue::Clear,
    }
}

#[test]
fn a_cleared_lane_on_the_channel_way_reaches_the_module_as_an_empty_text() {
    let (d, a) = (data(), first());
    let to = other_column(&d, &a);
    let w = Arc::new(FakeWriter::default());
    let actions = vec![action(Some(PLACE), "drop", MOVE_KEY)];
    gate(actions, &w)
        .fire(
            Gesture::new("drop"),
            Some(&a),
            &[text("column", &to), clear("lane")],
        )
        .expect("accepted");
    let args = w.calls.lock().unwrap()[0].args.clone();
    assert_eq!(
        args,
        [
            (field(&d, "column"), to),
            (field(&d, "lane"), String::new())
        ]
    );
}

/// Records that take every command and keep its arguments.
struct Keeps {
    calls: Mutex<Vec<Vec<(String, String)>>>,
}

impl Records for Keeps {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _command: &str, _record: Option<&str>) -> bool {
        true
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        _command: &str,
        _record: Option<&str>,
        args: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.calls.lock().unwrap().push(args.to_vec());
        fs_components_kanban::Answer::Accepted
    }
}

#[test]
fn a_cleared_field_on_the_command_way_reaches_the_module_as_an_empty_text() {
    let keeps = Arc::new(Keeps {
        calls: Mutex::new(Vec::new()),
    });
    let g = WriteGate {
        source: crate::SourceId::UNSAID,
        records: keeps.clone(),
        actions: Arc::new(vec![action(Some(PLACE), "menu", "x.edit")]),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    };
    g.fire(
        Gesture::menu_entry("x.edit"),
        Some("k"),
        &[text("title", "T"), clear("note")],
    )
    .expect("accepted");
    assert_eq!(
        keeps.calls.lock().unwrap()[0],
        [
            ("title".to_owned(), "T".to_owned()),
            ("note".to_owned(), String::new())
        ]
    );
}
