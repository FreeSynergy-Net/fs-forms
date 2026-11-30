//! Tests: `slot-args-not-params` -- an argument of the slot an action binds that is not a parameter the module declares for the command
//! is red; when every argument is a parameter (or the module declares none) there is no finding.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use super::tests::{action, view_of};
use crate::command_params::CommandParam;
use crate::write::fixture::{CREATE, FakeWriter, data, field, records};

fn said(params: Vec<CommandParam>) -> Vec<String> {
    let w = Arc::new(FakeWriter::default());
    let mut r = records(&w, data());
    r.command_params = vec![(CREATE.to_owned(), params)];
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
fn an_argument_of_the_slot_that_is_no_parameter_is_red_and_named() {
    let d = data();
    // the module takes only the column: `title` (and `lane`, if the slot carries it) could never be written
    let only_column = vec![CommandParam::new(&field(&d, "column"), true)];
    let found = said(only_column);
    assert!(found.contains(&"title".to_owned()), "{found:?}");
    assert!(!found.contains(&"column".to_owned()), "{found:?}");
}

#[test]
fn when_every_argument_is_a_parameter_or_none_are_declared_nothing_is_said() {
    let d = data();
    let all: Vec<CommandParam> = ["title", "column", "lane"]
        .iter()
        .map(|c| CommandParam::new(&field(&d, c), false))
        .collect();
    assert_eq!(said(all), Vec::<String>::new());
    assert_eq!(
        said(Vec::new()),
        Vec::<String>::new(),
        "no declaration, no check"
    );
}
