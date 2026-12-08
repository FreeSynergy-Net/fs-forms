//! Tests: the two new things the host reads from `commands.json` (fs-interfaces 0.5.0 and the dialog of fs-components 0.1.4): a
//! parameter `color` becomes `AskKind::Color` (calendar.create of the REAL commands.json of fs-module-event 0.1.0,
//! `tests/fixtures/b8/event-0.1.0-commands.json`), and `context` of a parameter goes 1:1 into `AskField.context` (task.create of
//! planning 0.1.0 with `"context": "boards"` at `board` as decision C3 P4 puts it: `tests/fixtures/b8/planning-0.1.1-commands.json`).
//!
//! Pattern: none (tests). Mutants (by hand, red): `color` falls back to a text; the palette of the choices dropped; `context_of` returns
//! `None`; the scope bound but the field left visible.

use std::sync::Arc;

use fs_components_core::ask::AskKind;
use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_module::CommandKind;

use super::contract_tests::{fields, gate_in};
use crate::command_params::{Choice, DeclaredCommand, Param};
use crate::page_scope::ScopedWrite;

fn read(text: &str) -> Vec<DeclaredCommand> {
    fs_module::read_commands(text, |_| CommandKind::Set).expect("a commands.json of a module")
}

fn event() -> Vec<DeclaredCommand> {
    read(include_str!(
        "../../tests/fixtures/b8/event-0.1.0-commands.json"
    ))
}

fn planning() -> Vec<DeclaredCommand> {
    read(include_str!(
        "../../tests/fixtures/b8/planning-0.1.1-commands.json"
    ))
}

#[test]
fn calendar_create_asks_the_title_as_text_and_the_color_as_a_colour_with_the_default_palette() {
    let (g, _) = gate_in("select", event(), &[], "create", "calendar.create");
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let kinds: Vec<_> = fields(&ask)
        .iter()
        .map(|f| (f.name.clone(), f.kind.clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("title".to_owned(), AskKind::Text),
            ("color".to_owned(), AskKind::Color { palette: vec![] }),
        ]
    );
}

#[test]
fn the_choices_of_a_colour_parameter_are_its_palette_with_the_words_of_the_module() {
    let mut color = Param::new("color");
    for (value, label) in [("color-0", "m.colour.red"), ("#00ff00", "m.colour.green")] {
        color.choices.push(Choice::new(value, label));
    }
    let mut other = Param::new("shade"); // not named `color`, but every choice is a colour
    other.choices = color.choices.clone();
    let mut text = Param::new("mood"); // an ordinary choice stays a choice
    text.choices = vec![Choice::new("sad", "m.mood.sad")];
    let decl = crate::command_params::declared("x.paint", vec![color, other, text]);
    let (g, _) = gate_in("select", vec![decl], &[], "create", "x.paint");
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let kinds: Vec<_> = fields(&ask).iter().map(|f| f.kind.clone()).collect();
    let palette = vec![
        ("color-0".to_owned(), "m.colour.red".to_owned()),
        ("#00ff00".to_owned(), "m.colour.green".to_owned()),
    ];
    assert_eq!(kinds.len(), 3);
    assert_eq!(kinds[0], AskKind::Color { palette });
    assert_eq!(kinds[1], kinds[0], "all choices colours = a colour");
    assert!(matches!(kinds[2], AskKind::Choice { .. }));
}

#[test]
fn task_create_takes_the_context_of_the_board_into_the_field() {
    let (g, _) = gate_in("select", planning(), &[], "create", "task.create");
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let got: Vec<_> = fields(&ask)
        .iter()
        .map(|f| (f.name.clone(), f.context.clone(), f.hidden))
        .collect();
    assert_eq!(got[0], ("title".into(), None, false));
    assert_eq!(got[1], ("board".into(), Some("boards".into()), false));
    assert!(got[2..].iter().all(|(_, c, _)| c.is_none()));
}

#[test]
fn with_a_chosen_board_the_dialog_binds_and_hides_the_field_and_without_it_the_field_stays() {
    let (g, _) = gate_in("select", planning(), &[], "create", "task.create");
    let scope = MemoryScope::default();
    let w = ScopedWrite {
        inner: Arc::new(g),
        scope: Arc::new(scope.clone()),
    };
    let ask = w.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    assert!(
        !fields(&ask)[1].hidden,
        "no board chosen: the reader sees the field"
    );
    scope.choose("boards", Some("urn:uuid:board-1"));
    let ask = w.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let board = &fields(&ask)[1];
    assert!(board.hidden);
    assert_eq!(
        board.values,
        [fs_components_core::form_write::WriteValue::Text(
            "urn:uuid:board-1".to_owned()
        )]
    );
}

#[test]
fn the_type_word_color_makes_a_colour_even_when_the_choices_are_no_colour_codes() {
    let mut shade = Param::new("shade");
    shade.kind = Some(crate::command_params::ParamKind::Other("color".to_owned()));
    shade.choices = vec![Choice::new("sea", "m.colour.sea")];
    let decl = crate::command_params::declared("x.paint", vec![shade]);
    let (g, _) = gate_in("select", vec![decl], &[], "create", "x.paint");
    let ask = g.ask_of(Gesture::new("create"), None).unwrap().unwrap();
    let palette = vec![("sea".to_owned(), "m.colour.sea".to_owned())];
    assert_eq!(fields(&ask)[0].kind, AskKind::Color { palette });
}
