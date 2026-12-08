//! A create answered in the dialog of the host ends with the new record chosen in the `select` of the page that offers it; a connection
//! that names no id (the default of `Writer::invoke_made`) keeps the choice where it was.
//!
//! Pattern: none (tests; the real gate, `FormRecords`, `select` view and page scope over a fake writer). Mutants (by hand, red):
//! `choose` out of `draw::mount`; `done` that always gives no record.

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::page_scope::PageScope;

use super::mount;
use super::place_tests::ctx as tests_ctx;
use crate::SourceId;
use crate::create_ask::Question;
use crate::form_data::{FormData, FormRecords};
use crate::page_scope::HostScope;
use crate::place_info::from_set;
use crate::view::{ActionView, Coded};
use crate::write::fixture::{FakeWriter, data};
use crate::write::{Invocation, Writer};
use crate::write_gate::WriteGate;

const MAKE: &str = "x.make";
const NEW: &str = "urn:uuid:the-new-one";

/// A connection that says which record a call made.
#[derive(Debug)]
struct Naming(FakeWriter);

impl Writer for Naming {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.0.invoke(call)
    }
    fn invoke_made(&self, call: &Invocation) -> Result<Option<String>, Coded> {
        self.invoke(call).map(|()| Some(NEW.to_owned()))
    }
    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        self.0.reload()
    }
}

/// Two records, the second one chosen in the `select` of the scope `things`; the module answers a create with a third one.
fn run(writer: impl FnOnce(FakeWriter) -> Arc<dyn Writer>) -> (Option<String>, String) {
    let mut before = data();
    before.declared.form.name = "rows".to_owned();
    before.rows.truncate(2);
    before.commands.push(MAKE.to_owned());
    before.may.push(MAKE.to_owned());
    let mut after = before.clone();
    let mut third = after.rows[1].clone();
    NEW.clone_into(&mut third.key);
    after.rows.push(third);
    let old = before.rows[1].key.clone();
    let fake = FakeWriter::default();
    *fake.after.lock().expect("after") = vec![after];
    let records = Arc::new(FormRecords {
        forms: vec![before],
        writer: Some(writer(fake)),
        ..FormRecords::default()
    });
    let scope = HostScope::new();
    let mut ctx = tests_ctx();
    ctx.records = records.clone();
    ctx.scope = scope.clone();
    let info = from_set([("scope", "things")]);
    let draw = || mount(&ctx, "select", ("side", SourceId::UNSAID), &info).expect("drawn");
    draw();
    scope.choose("things", Some(&old));
    let action = ActionView {
        source: SourceId::UNSAID,
        trigger: "activate".into(),
        at: Some("menu".into()),
        command: MAKE.into(),
        open: None,
        confirm: false,
        label: String::new(),
        hint: String::new(),
    };
    let gate = WriteGate {
        records,
        actions: Arc::new(vec![action.clone()]),
        form: "rows".into(),
        source: SourceId::UNSAID,
        block: "empty-state".into(),
        place: "menu".into(),
        after: ctx.after_write.clone(),
        say: crate::write_gate::identity_say(),
    };
    gate.may_fire(Gesture::new("activate"), None).expect("may");
    let question = Question {
        overlays: ctx.overlays.clone(),
        gate: Arc::new(gate),
        action,
        field: "name".into(),
        origin: "menu".into(),
        scope: scope.clone(),
        record: None,
        selection: None,
    };
    question.submit(&[]).expect("accepted");
    draw();
    (scope.chosen("things"), old)
}

#[test]
fn the_record_a_create_made_is_chosen_where_the_page_offers_it() {
    let (chosen, _) = run(|fake| Arc::new(Naming(fake)));
    assert_eq!(chosen.as_deref(), Some(NEW));
}

#[test]
fn a_connection_that_names_no_id_keeps_the_choice() {
    let (chosen, old) = run(|fake| Arc::new(fake));
    assert_eq!(chosen, Some(old));
}
