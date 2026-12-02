//! Tests: the empty state offers "New board" although the page draws TASKS: `board.create` is a command of the boards, so the module says
//! `may` at the form of the boards, not at the form the board block draws (picture of the acceptance of tasks: the select offered
//! "New board", the empty state offered nothing). The gate of the button takes the form the records say yes at, and the call is made on
//! that form.
//!
//! Pattern: none (tests). Mutants (by hand, red): the gate always of the form of the page (no button); the call made on the form of the
//! page (the module gets the wrong form).

use std::sync::{Arc, Mutex};

use fs_components_kanban::Answer;

use super::offers;
use super::tests::{AT, action, ctx};
use crate::command_params::DeclaredCommand;
use crate::form_data::FormData;
use crate::records::{Records, SideItem};

/// Records with two forms: the page's (`cards`), where the module says nothing may be made, and the boards' (`rows`), where it says yes.
struct TwoForms {
    forms: Arc<Vec<FormData>>,
    called_on: Mutex<Vec<String>>,
}

impl Records for TwoForms {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.forms.clone()
    }
    fn can_command(&self, form: &str, _c: &str, _r: Option<&str>) -> bool {
        form == "rows"
    }
    fn command_decl(&self, _c: &str) -> Option<DeclaredCommand> {
        None
    }
    fn invoke_command(
        &self,
        form: &str,
        _c: &str,
        _r: Option<&str>,
        _a: &[(String, String)],
    ) -> Answer {
        self.called_on.lock().unwrap().push(form.to_owned());
        Answer::Accepted
    }
}

fn named(name: &str) -> FormData {
    let mut d = crate::write::fixture::data();
    name.clone_into(&mut d.declared.form.name);
    d
}

fn records() -> Arc<TwoForms> {
    Arc::new(TwoForms {
        forms: Arc::new(vec![named("cards"), named("rows")]),
        called_on: Mutex::default(),
    })
}

#[test]
fn the_button_stands_when_another_form_of_the_module_says_may_and_the_call_goes_there() {
    let r = records();
    let mut c = ctx();
    c.records = r.clone();
    c.actions = Arc::new(vec![action("board.create", "New board")]);
    // the page draws `cards`; the module says yes only at `rows`
    let got = offers(&c, "cards", AT);
    assert_eq!(got.len(), 1, "New board is offered");
    got[0]
        .question
        .submit(&[])
        .expect("the gesture reaches the module");
    assert_eq!(*r.called_on.lock().unwrap(), ["rows"]);
}

#[test]
fn a_command_no_form_says_may_to_is_not_offered() {
    let mut c = ctx();
    c.records = Arc::new(TwoForms {
        forms: Arc::new(vec![named("cards")]),
        called_on: Mutex::default(),
    });
    c.actions = Arc::new(vec![action("board.create", "New board")]);
    assert!(offers(&c, "cards", AT).is_empty());
}
