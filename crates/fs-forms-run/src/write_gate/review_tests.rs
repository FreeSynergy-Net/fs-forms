//! Tests from the review of B1: the lock of a line stands on what the records say (a fake without any rule of its own), an ambiguous
//! question takes no action, a command twice at a place is one line and a finding, an `open` action stays in the menu as a locked line,
//! values are checked against the declared parameters also without `answered`, and a required parameter no slot argument carries is
//! said.
//!
//! Pattern: none (tests). Mutants (by hand, red): the first action taken when several; the twin line kept; `open` filtered out; the
//! check only when `answered`.

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};

use super::WriteGate;
use super::fire_tests::{PLACE, action, text};
use super::menu_tests::{EDIT, gate, menu};
use crate::command_params::CommandParam;
use crate::records::{Records, SideItem};
use crate::view::ActionView;
use crate::write::fixture::{FakeWriter, REMOVE, field, first};

/// Records with no rule of their own: every command is allowed or not as `allow` says; the calls are counted.
struct Fake {
    allow: bool,
    calls: Mutex<u32>,
    /// The module can take the commands back.
    revert: bool,
    /// The commands declare a parameter.
    params: bool,
}

impl Records for Fake {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _form: &str, _command: &str, _record: Option<&str>) -> bool {
        self.allow
    }
    fn can_revert(&self, _command: &str) -> bool {
        self.revert
    }
    fn command_params(&self, _command: &str) -> Vec<CommandParam> {
        if self.params {
            vec![CommandParam::new("note", false)]
        } else {
            Vec::new()
        }
    }
    fn invoke_command(
        &self,
        _form: &str,
        _command: &str,
        _record: Option<&str>,
        _args: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        *self.calls.lock().unwrap() += 1;
        fs_components_kanban::Answer::Accepted
    }
}

fn over(allow: bool, actions: Vec<ActionView>) -> (WriteGate, Arc<Fake>) {
    over_with(allow, false, false, actions)
}

fn over_with(
    allow: bool,
    revert: bool,
    params: bool,
    actions: Vec<ActionView>,
) -> (WriteGate, Arc<Fake>) {
    let fake = Arc::new(Fake {
        allow,
        calls: Mutex::new(0),
        revert,
        params,
    });
    let g = WriteGate {
        records: fake.clone(),
        actions: Arc::new(actions),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
    };
    (g, fake)
}

#[test]
fn a_line_is_locked_exactly_when_the_records_say_no_and_a_locked_entry_never_calls() {
    let (denied, fake) = over(false, menu());
    let lines = denied.menu_lines(Some("k"));
    assert_eq!(lines.len(), 2);
    assert!(
        lines.iter().all(|l| l.locked.is_some()),
        "every line locked, none left out"
    );
    assert!(
        denied
            .fire(Gesture::menu_entry(EDIT).answered(), Some("k"), &[])
            .is_err()
    );
    assert_eq!(*fake.calls.lock().unwrap(), 0);
    let (allowed, _) = over(true, menu());
    assert!(
        allowed
            .menu_lines(Some("k"))
            .iter()
            .all(|l| l.locked.is_none())
    );
}

#[test]
fn a_question_with_two_actions_of_one_entry_is_ambiguous_and_takes_neither() {
    let mut twice = menu();
    twice.push(action(Some(PLACE), "menu", EDIT));
    let w = Arc::new(FakeWriter::default());
    let g = gate(twice, &[EDIT, REMOVE], &w);
    let refused = g
        .ask_of(Gesture::menu_entry(EDIT), Some(&first()))
        .unwrap_err();
    assert_eq!(refused.code, "gesture-ambiguous");
}

#[test]
fn a_command_twice_at_a_place_is_one_line_and_a_red_finding_when_it_asks() {
    let mut twice = menu();
    twice.push(action(Some(PLACE), "menu", EDIT));
    let w = Arc::new(FakeWriter::default());
    let g = gate(twice.clone(), &[EDIT, REMOVE], &w);
    let names: Vec<_> = g
        .menu_lines(Some(&first()))
        .into_iter()
        .map(|l| l.entry)
        .collect();
    assert_eq!(names, [EDIT, REMOVE], "one line per command");
    // the finding: EDIT declares parameters in `gate(..)`, so a question cannot belong to two actions
    let mut recs = crate::write::fixture::records(&w, crate::write::fixture::data());
    recs.command_params = vec![(EDIT.to_owned(), vec![CommandParam::new("note", false)])];
    let view = super::tests::view_of(twice);
    let said = crate::action_report(&view, &recs);
    assert!(
        said.iter()
            .any(|f| f.red && f.code.code == "action-ask-ambiguous"),
        "{said:?}"
    );
}

#[test]
fn an_open_action_stays_in_the_menu_as_a_locked_line_with_its_reason() {
    let mut open = action(Some(PLACE), "menu", "open");
    open.open = Some("block:detail/main".into());
    let (g, _) = over(true, vec![open]);
    let lines = g.menu_lines(Some("k"));
    assert_eq!(lines.len(), 1, "not filtered out");
    assert_eq!(
        lines[0].locked.as_ref().map(|r| r.code.as_str()),
        Some("open-unsupported")
    );
}

#[test]
fn values_are_checked_against_the_declared_parameters_with_or_without_answered() {
    let w = Arc::new(FakeWriter::default());
    let g = gate(menu(), &[EDIT], &w);
    let title = field(&crate::write::fixture::data(), "title");
    // an unknown name
    let unknown = g
        .fire(
            Gesture::menu_entry(EDIT),
            Some(&first()),
            &[text("bogus", "x")],
        )
        .unwrap_err();
    assert_eq!(unknown.code, "form-write-unknown");
    assert!(
        unknown
            .params
            .contains(&("field".to_owned(), "bogus".to_owned()))
    );
    // a required one sent empty (cleared), no `answered`
    let cleared = g
        .fire(
            Gesture::menu_entry(EDIT),
            Some(&first()),
            &[text(&title, "")],
        )
        .unwrap_err();
    assert_eq!(cleared.code, "form-write-missing");
    assert!(w.calls.lock().unwrap().is_empty());
    // not sent at all: an edit sends only what changed, the row has the title, so the call goes
    g.fire(
        Gesture::menu_entry(EDIT),
        Some(&first()),
        &[text("note", "n")],
    )
    .expect("unchanged required field");
    w.calls.lock().unwrap().clear();
    // a call reloads the forms (and their `may`): the next one gets a fresh gate
    let g = gate(menu(), &[EDIT], &w);
    // no values at all (a record-only call) is not checked here; and a complete one is sent
    g.fire(
        Gesture::menu_entry(EDIT),
        Some(&first()),
        &[WriteArg::text(&title, "T")],
    )
    .expect("complete");
    assert_eq!(w.calls.lock().unwrap().len(), 1);
}

#[test]
fn a_required_parameter_no_argument_of_the_slot_carries_is_said_yellow() {
    use crate::write::fixture::{CREATE, FakeWriter as W, data, records};
    let w = Arc::new(W::default());
    let mut r = records(&w, data());
    r.command_params = vec![(
        CREATE.to_owned(),
        vec![CommandParam::new("not_a_channel_field", true)],
    )];
    let view = super::tests::view_of(vec![super::tests::action("quick-add", CREATE)]);
    let said = crate::action_report(&view, &r);
    let found: Vec<_> = said
        .iter()
        .filter(|f| f.code.code == "slot-params-not-args")
        .collect();
    assert_eq!(found.len(), 1, "{said:?}");
    assert!(!found[0].red);
}

#[test]
fn a_command_the_module_can_take_back_runs_at_once_and_is_marked_undoable_unless_it_asks_or_has_fields()
 {
    use fs_components_core::menu::Asks;
    let asks = |revert: bool, params: bool, confirm: bool| {
        let mut a = action(Some(PLACE), "menu", REMOVE);
        a.confirm = confirm;
        let (g, _) = over_with(true, revert, params, vec![a]);
        g.menu_lines(Some("k"))[0].asks
    };
    assert_eq!(asks(true, false, false), Asks::Undoable);
    assert_eq!(
        asks(false, false, false),
        Asks::None,
        "no revert: nothing marks it"
    );
    assert_eq!(asks(true, true, false), Asks::Fields, "fields come first");
    assert_eq!(
        asks(true, false, true),
        Asks::Confirm { danger: false },
        "the description asked"
    );
}

/// Records whose module refuses the call and names the argument.
struct Names;

impl Records for Names {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _f: &str, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn invoke_command(
        &self,
        _f: &str,
        _c: &str,
        _r: Option<&str>,
        _a: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        crate::records::refused_field("bad-arguments", "note")
    }
}

#[test]
fn a_refusal_that_names_a_field_reaches_the_dialog_with_it_and_one_that_does_not_has_none() {
    let g = WriteGate {
        records: Arc::new(Names),
        actions: Arc::new(vec![action(Some(PLACE), "menu", EDIT)]),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
    };
    let why = g
        .fire(Gesture::menu_entry(EDIT).answered(), Some("k"), &[])
        .unwrap_err();
    assert_eq!(why.code, "bad-arguments");
    assert!(
        why.params
            .contains(&("field".to_owned(), "note".to_owned()))
    );
    assert_eq!(crate::ask_refused(&why).field.as_deref(), Some("note"));
    let (plain, _) = over(true, vec![action(Some(PLACE), "menu", EDIT)]);
    assert!(
        plain
            .fire(Gesture::menu_entry(EDIT), Some("k"), &[])
            .is_ok()
    );
}

#[test]
fn a_cleared_field_is_an_empty_text_when_it_is_not_required_and_a_refusal_at_the_field_when_it_is()
{
    use fs_components_core::form_write::WriteValue;
    let w = Arc::new(FakeWriter::default());
    let title = field(&crate::write::fixture::data(), "title");
    let clear = |name: &str| WriteArg {
        name: name.to_owned(),
        value: WriteValue::Clear,
    };
    // `note` is not required: the module gets an empty text and takes the field away
    let g = gate(menu(), &[EDIT], &w);
    g.fire(
        Gesture::menu_entry(EDIT).answered(),
        Some(&first()),
        &[text(&title, "T"), clear("note")],
    )
    .expect("clear of an optional field");
    assert_eq!(
        w.calls.lock().unwrap()[0].args,
        [
            (title.clone(), "T".to_owned()),
            ("note".to_owned(), String::new())
        ]
    );
    // the title is required: clearing it is refused at the field, nothing is sent
    w.calls.lock().unwrap().clear();
    let g = gate(menu(), &[EDIT], &w);
    let why = g
        .fire(
            Gesture::menu_entry(EDIT).answered(),
            Some(&first()),
            &[clear(&title)],
        )
        .unwrap_err();
    assert_eq!(why.code, "form-write-missing");
    assert!(why.params.contains(&("field".to_owned(), title)));
    assert!(w.calls.lock().unwrap().is_empty());
}
