//! Tests: the dialog of a command is built from the declaration of the module (`commands.json`: art, limits, choices, hint, default,
//! repeats, group, order, title, access, revert, `one_of`) and from nothing else: each mapping has its test, and a mutant on each
//! (by hand, red): art ignored (everything a text), limits dropped, group flattened, order ignored, default over the row, `delete` not
//! asking, `revert` not making a line undoable, `one_of` not asked.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_core::ask::{AskItem, AskKind};
use fs_components_core::form_write::{FormWrite, Gesture, WriteValue};
use fs_interfaces::forms::Art;

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use crate::command_params::{Choice, DeclaredCommand, Param, ParamKind};
use crate::records::{Records, SideItem};

/// One call the fake records kept: command, record, arguments.
type Call = (String, Option<String>, Vec<(String, String)>);

/// Records that declare commands, give a row's values, allow everything and keep the calls.
pub(super) struct Declares {
    decl: Vec<DeclaredCommand>,
    row: Vec<(String, String)>,
    pub(super) calls: Mutex<Vec<Call>>,
}

impl Records for Declares {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _f: &str, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn command_decl(&self, command: &str) -> Option<DeclaredCommand> {
        self.decl.iter().find(|c| c.key == command).cloned()
    }
    fn prefill(&self, _form: &str, _record: &str, field: &str) -> Vec<String> {
        self.row
            .iter()
            .filter(|(k, _)| k == field)
            .map(|(_, v)| v.clone())
            .collect()
    }
    fn invoke_command(
        &self,
        _f: &str,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> fs_components_kanban::Answer {
        self.calls.lock().unwrap().push((
            command.to_owned(),
            record.map(str::to_owned),
            args.to_vec(),
        ));
        fs_components_kanban::Answer::Accepted
    }
}

fn words(id: &str) -> String {
    match id {
        "m.cmd.edit" => "Edit contact".into(),
        "m.group.a" => "Group A".into(),
        "m.group.b" => "Group B".into(),
        "m.hint.size" => "How big".into(),
        "m.choice.red" => "Red".into(),
        other => other.to_owned(),
    }
}

pub(super) fn gate_of(
    decl: Vec<DeclaredCommand>,
    row: &[(&str, &str)],
    trigger: &str,
    command: &str,
) -> (WriteGate, Arc<Declares>) {
    let records = Arc::new(Declares {
        decl,
        row: row
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
        calls: Mutex::new(Vec::new()),
    });
    let g = WriteGate {
        records: records.clone(),
        actions: Arc::new(vec![action(Some(PLACE), trigger, command)]),
        form: "f".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: Arc::new(|id: &str| words(id)),
    };
    (g, records)
}

pub(super) fn typed(name: &str, kind: Option<ParamKind>) -> Param {
    Param {
        name: name.into(),
        kind,
        ..Param::default()
    }
}

pub(super) fn cmd(key: &str, params: Vec<Param>) -> DeclaredCommand {
    DeclaredCommand {
        key: key.into(),
        params,
        ..DeclaredCommand::default()
    }
}

fn fields(ask: &fs_components_core::ask::CommandAsk) -> Vec<&fs_components_core::ask::AskField> {
    ask.fields()
}

#[test]
fn the_words_outside_the_art_list_are_drawn_by_their_own_kind_and_the_rest_stays_a_text() {
    let words = [
        ("date", AskKind::Date),
        ("time-of-day", AskKind::Time),
        ("multiline", AskKind::Multiline),
        ("bool", AskKind::Flag),
        ("title", AskKind::Text),
        ("location", AskKind::Text),
        ("colour", AskKind::Text),
    ];
    let params = words
        .iter()
        .map(|(w, _)| typed(w, Some(ParamKind::Other((*w).into()))))
        .collect();
    let (g, _) = gate_of(vec![cmd("x.edit", params)], &[], "menu", "x.edit");
    let ask = g
        .ask_of(Gesture::menu_entry("x.edit"), Some("k"))
        .unwrap()
        .unwrap();
    for ((word, want), field) in words.iter().zip(fields(&ask)) {
        assert_eq!(&field.kind, want, "the word `{word}`");
    }
    assert_eq!(fields(&ask).len(), words.len());
}

#[test]
fn the_art_of_a_parameter_is_the_kind_of_its_field_and_what_is_not_known_is_a_text() {
    let params = vec![
        typed("a", Some(ParamKind::Art(Art::Number))),
        typed("b", Some(ParamKind::Art(Art::Flag))),
        typed("c", Some(ParamKind::Art(Art::Time))),
        typed("d", Some(ParamKind::Art(Art::Text))),
        typed("e", Some(ParamKind::Art(Art::Reference))),
        typed("f", Some(ParamKind::Other("colour".into()))),
        typed("g", None),
        Param {
            choices: vec![Choice {
                value: "r".into(),
                label: "m.choice.red".into(),
            }],
            ..typed("h", Some(ParamKind::Art(Art::Text)))
        },
    ];
    let (g, _) = gate_of(vec![cmd("x.edit", params)], &[], "menu", "x.edit");
    let ask = g
        .ask_of(Gesture::menu_entry("x.edit"), Some("k"))
        .unwrap()
        .unwrap();
    let kinds: Vec<AskKind> = fields(&ask).iter().map(|f| f.kind.clone()).collect();
    assert_eq!(
        kinds,
        [
            AskKind::Number,
            AskKind::Flag,
            AskKind::DateTime,
            AskKind::Text,
            AskKind::Text,
            AskKind::Text,
            AskKind::Text,
            AskKind::Choice {
                options: vec![("r".into(), "Red".into())]
            },
        ]
    );
}

#[test]
fn limits_hint_default_and_repeats_are_the_declared_ones_and_the_row_has_precedence_over_the_default()
 {
    let p = |name: &str| Param {
        name: name.into(),
        min: Some(1.0),
        max: Some(9.0),
        hint: Some("m.hint.size".into()),
        default: vec!["d1".into(), "d2".into()],
        repeats: true,
        ..Param::default()
    };
    let (g, _) = gate_of(
        vec![cmd("x.edit", vec![p("size"), p("other")])],
        &[("size", "from-row")],
        "menu",
        "x.edit",
    );
    let ask = g
        .ask_of(Gesture::menu_entry("x.edit"), Some("k"))
        .unwrap()
        .unwrap();
    let f = fields(&ask);
    assert_eq!(
        (f[0].min, f[0].max, f[0].repeats),
        (Some(1.0), Some(9.0), true)
    );
    assert_eq!(
        f[0].hint.as_deref(),
        Some("How big"),
        "the hint is a word id, said"
    );
    assert_eq!(
        f[0].values,
        [WriteValue::Text("from-row".into())],
        "the row first"
    );
    assert_eq!(
        f[1].values,
        [WriteValue::Text("d1".into()), WriteValue::Text("d2".into())],
        "no value in the row: the default"
    );
    assert_eq!(f[1].default.len(), 2);
}

#[test]
fn parameters_with_one_group_word_are_one_titled_group_in_the_order_of_order() {
    let g_of = |name: &str, group: Option<&str>, order: f64| Param {
        name: name.into(),
        group: group.map(str::to_owned),
        order: Some(order),
        ..Param::default()
    };
    // declared out of order: order decides; `p` has no group, `a1`/`a2` are group A (with `b1` between them), `b1` is group B
    let params = vec![
        g_of("a2", Some("m.group.a"), 4.0),
        g_of("p", None, 1.0),
        g_of("a1", Some("m.group.a"), 2.0),
        g_of("b1", Some("m.group.b"), 3.0),
    ];
    let (g, _) = gate_of(vec![cmd("x.edit", params)], &[], "menu", "x.edit");
    let ask = g
        .ask_of(Gesture::menu_entry("x.edit"), Some("k"))
        .unwrap()
        .unwrap();
    assert_eq!(ask.items.len(), 3, "the field p, the group A, the group B");
    assert!(matches!(&ask.items[0], AskItem::Field(f) if f.name == "p"));
    let AskItem::Group(a) = &ask.items[1] else {
        panic!("group A first among the groups")
    };
    assert_eq!(a.title, "Group A");
    let names: Vec<_> = a.items.iter().map(|i| i.fields()[0].name.clone()).collect();
    assert_eq!(names, ["a1", "a2"], "inside the group the order of `order`");
    let AskItem::Group(b) = &ask.items[2] else {
        panic!("group B")
    };
    assert_eq!(b.title, "Group B");
}

#[test]
fn the_title_is_the_word_of_the_module_and_the_message_of_the_description_overrides_it() {
    let mut decl = cmd("x.edit", vec![typed("a", None)]);
    decl.label = Some("m.cmd.edit".into());
    let (g, _) = gate_of(vec![decl.clone()], &[], "menu", "x.edit");
    assert_eq!(
        g.ask_of(Gesture::menu_entry("x.edit"), Some("k"))
            .unwrap()
            .unwrap()
            .title,
        "Edit contact"
    );
    assert_eq!(g.menu_lines(Some("k"))[0].label, "Edit contact");
    // the description has its own message for the command
    let mut a = action(Some(PLACE), "menu", "x.edit");
    a.label = "Bearbeiten".into();
    let g = WriteGate {
        actions: Arc::new(vec![a]),
        ..gate_of(vec![decl], &[], "menu", "x.edit").0
    };
    assert_eq!(g.menu_lines(Some("k"))[0].label, "Bearbeiten");
}

#[test]
fn a_create_without_a_required_value_is_refused_at_the_field_and_an_edit_may_leave_it_to_the_row() {
    let decl = cmd(
        "x.create",
        vec![Param {
            name: "name".into(),
            required: true,
            ..Param::default()
        }],
    );
    // create: no record, nothing sent for the required `name`: refused, nothing called
    let (g, records) = gate_of(
        vec![decl.clone()],
        &[("name", "from-row")],
        "activate",
        "x.create",
    );
    let why = g
        .fire(Gesture::new("activate").answered(), None, &[])
        .unwrap_err();
    assert_eq!(why.code, "form-write-missing");
    assert!(
        why.params
            .contains(&("field".to_owned(), "name".to_owned()))
    );
    assert!(records.calls.lock().unwrap().is_empty());
    // an edit that sends nothing for it keeps what the row has
    g.fire(Gesture::new("activate").answered(), Some("k"), &[])
        .expect("the row has a name");
    assert_eq!(records.calls.lock().unwrap().len(), 1);
}
