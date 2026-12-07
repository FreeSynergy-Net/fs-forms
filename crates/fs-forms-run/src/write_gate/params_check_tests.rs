//! Tests: `slot-args-not-params` -- red only when the command declares NONE of the values the gesture of the action carries; one
//! declared value (the others are bound for display) or no declaration is no finding.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use super::tests::{action, view_of};
use crate::command_params::{Param, declared, param};
use crate::write::fixture::{CREATE, FakeWriter, data, field, records};

fn said(params: Vec<Param>) -> Vec<String> {
    let w = Arc::new(FakeWriter::default());
    let mut r = records(&w, data());
    r.declared = vec![declared(CREATE, params)];
    let view = view_of(vec![action("quick-add", CREATE)]);
    crate::action_report(&view, &r)
        .into_iter()
        .filter(|f| f.code.code == "slot-args-not-params")
        .map(|f| {
            assert!(f.red);
            f.code
                .params
                .iter()
                .find(|(k, _)| k == "arg")
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        })
        .collect()
}

#[test]
fn a_gesture_whose_command_declares_none_of_its_values_is_red_and_named() {
    // a typo: the module declares nothing the gesture can change
    let found = said(vec![param("mistyped", true)]);
    for arg in ["title", "column"] {
        assert!(found.contains(&arg.to_owned()), "{found:?}");
    }
}

#[test]
fn a_value_bound_for_display_only_is_not_red() {
    let d = data();
    // the module takes the column: what else the gesture carries is shown, not written
    let only_column = vec![param(&field(&d, "column"), true)];
    assert_eq!(said(only_column), Vec::<String>::new());
}

#[test]
fn when_every_argument_is_a_parameter_or_none_are_declared_nothing_is_said() {
    let d = data();
    let all: Vec<Param> = ["title", "column", "lane"]
        .iter()
        .map(|c| param(&field(&d, c), false))
        .collect();
    assert_eq!(said(all), Vec::<String>::new());
    assert_eq!(
        said(Vec::new()),
        Vec::<String>::new(),
        "no declaration, no check"
    );
}
