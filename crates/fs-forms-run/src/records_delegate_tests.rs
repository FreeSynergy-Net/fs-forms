//! `delegate_gestures!`: a wrapper of records that forwards the gesture side answers exactly like the records inside (a board drop finds
//! its channel, a create is allowed by the `may` of the page, the line that names a record has its field, a call reaches the module). The starter's `HeldRecords` once forwarded only `command_of` and `can_channel`: the
//! board said "No action is bound to this gesture here" and the empty state had no "New" button.
//!
//! Pattern: none (tests). Mutant (by hand, red): one forwarded method left out of the macro.

use crate::FormAt;
use std::sync::Arc;

use crate::form_data::FormRecords;
use crate::records::{Records, SideItem};
use crate::write::fixture::{FakeWriter, MOVE, data, field, first, other_column, records};

const MAKE: &str = "x.make";

/// Wraps records and forwards the gesture side with the macro; the rest by hand, as a host does.
struct Wrapper {
    records: FormRecords,
}

impl Records for Wrapper {
    fn side(&self) -> Vec<SideItem> {
        self.records.side()
    }
    fn forms(&self) -> Arc<Vec<crate::form_data::FormData>> {
        self.records.forms()
    }
    crate::delegate_gestures!(me => me.records);
}

#[test]
fn a_wrapper_with_the_macro_answers_the_gesture_side_like_the_records_inside() {
    let w = Arc::new(FakeWriter::default());
    let mut d = data();
    d.commands.push(MAKE.to_owned());
    d.may.push(MAKE.to_owned());
    // a call reloads the forms, so each call gets its own wrapper over fresh records
    let fresh = || Wrapper {
        records: records(&w, d.clone()),
    };
    let title = field(&data(), "title");
    let form = "cards-in-columns";
    let wrapped = fresh();

    assert_eq!(
        wrapped.channel_of(FormAt::unsaid(form), MOVE).as_deref(),
        Some("move"),
        "the drop finds its channel"
    );
    assert_eq!(
        wrapped.command_of(FormAt::unsaid(form), "move").as_deref(),
        Some(MOVE)
    );
    assert!(
        wrapped.can_command(FormAt::unsaid(form), MAKE, None),
        "the page may create"
    );
    assert_eq!(
        wrapped.naming_field(FormAt::unsaid(form)),
        Some(title.clone())
    );
    // the drop way: the channel may be used on the card, and the call by channel reaches the module
    let (card, to) = (first(), other_column(&data(), &first()));
    assert!(
        wrapped.can_channel(FormAt::unsaid(form), "move", Some(&card)),
        "the card may be moved"
    );
    assert_eq!(
        wrapped.invoke(
            FormAt::unsaid(form),
            "move",
            Some(&card),
            &[("column".to_owned(), to)]
        ),
        fs_components_kanban::Answer::Accepted
    );
    assert_eq!(
        w.calls.lock().unwrap().len(),
        1,
        "the drop reached the module"
    );
    let answer =
        fresh().invoke_command(FormAt::unsaid(form), MAKE, None, &[(title, "T".to_owned())]);
    assert_eq!(answer, fs_components_kanban::Answer::Accepted);
    assert_eq!(
        w.calls.lock().unwrap().len(),
        2,
        "the call reached the module"
    );
}

/// What the starter's `HeldRecords` forwarded (pin-18): `command_of`, `can_channel`, `invoke`, `forms`, and not `channel_of`,
/// `can_command`, `invoke_command`, `naming_field`.
struct Held {
    records: FormRecords,
}

impl Records for Held {
    fn side(&self) -> Vec<SideItem> {
        self.records.side()
    }
    fn forms(&self) -> Arc<Vec<crate::form_data::FormData>> {
        self.records.forms()
    }
    fn command_of(&self, form_at: FormAt<'_>, channel: &str) -> Option<String> {
        self.records.command_of(form_at, channel)
    }
    fn can_channel(&self, form_at: FormAt<'_>, channel: &str, record: Option<&str>) -> bool {
        self.records.can_channel(form_at, channel, record)
    }
}

#[test]
fn records_that_forward_only_part_of_the_gesture_side_show_the_symptom_of_the_starter() {
    use crate::view::ActionView;
    use crate::write_gate::WriteGate;
    use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};
    let w = Arc::new(FakeWriter::default());
    let mut d = data();
    d.commands.push(MAKE.to_owned());
    d.may.push(MAKE.to_owned());
    let place = "block:board/main";
    let act = |at: &str, trigger: &str, command: &str| ActionView {
        source: crate::SourceId::UNSAID,
        trigger: trigger.into(),
        at: Some(at.into()),
        command: command.into(),
        open: None,
        confirm: false,
        label: String::new(),
        hint: String::new(),
    };
    let gate = WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(Held {
            records: records(&w, d),
        }),
        actions: Arc::new(vec![
            act(place, "drop", MOVE),
            act("block:board/empty", "activate", MAKE),
        ]),
        form: "cards-in-columns".into(),
        block: "board".into(),
        place: place.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    };
    // the drop: the description is right, the records give no channel for the command
    let refused = gate
        .fire(
            Gesture::new("drop"),
            Some(&crate::write::fixture::first()),
            &[WriteArg::text("column", "x")],
        )
        .unwrap_err();
    assert_eq!(refused.code, "gesture-unbound");
    assert!(
        refused
            .params
            .contains(&("why".to_owned(), "no-channel".to_owned())),
        "{refused:?}"
    );
    // the create: the module's `may` of the page names it, the records cannot say so
    let empty = WriteGate {
        source: crate::SourceId::UNSAID,
        place: "block:board/empty".into(),
        block: "empty-state".into(),
        ..gate
    };
    assert!(
        empty.may_fire(Gesture::new("activate"), None).is_err(),
        "no button"
    );
    assert!(w.calls.lock().unwrap().is_empty());
}
