//! Tests: a refusal of the module that names a field reaches the dialog with it (`ask_refused`), one that does not has none.
//!
//! Pattern: none (tests).

use crate::FormAt;
use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};

use super::WriteGate;
use super::fire_tests::{PLACE, action};
use super::menu_tests::EDIT;
use super::review_tests::over;
use crate::records::{Records, SideItem};

/// Records whose module refuses the call and names the argument.
struct Names;

impl Records for Names {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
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
        source: crate::SourceId::UNSAID,
        records: Arc::new(Names),
        actions: Arc::new(vec![action(Some(PLACE), "menu", EDIT)]),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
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

/// A writer whose module refuses every call and names the argument it refuses.
#[derive(Debug)]
struct Refuses;

impl crate::write::Writer for Refuses {
    fn invoke(&self, _call: &crate::write::Invocation) -> Result<(), crate::view::Coded> {
        Err(crate::view::Coded::new("bad-arguments").with("field", "note"))
    }
    fn reload(&self) -> Result<Vec<crate::form_data::FormData>, crate::view::Coded> {
        Ok(Vec::new())
    }
}

#[test]
fn a_module_that_names_the_argument_it_refuses_reaches_the_dialog_through_the_real_records() {
    let mut d = crate::write::fixture::data();
    d.commands.push("x.edit".to_owned());
    d.rows[0].may.push("x.edit".to_owned());
    let key = d.rows[0].key.clone();
    let records = crate::form_data::FormRecords {
        provider: "fake".into(),
        forms: vec![d],
        writer: Some(Arc::new(Refuses)),
        ..crate::form_data::FormRecords::default()
    };
    let g = WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(records),
        actions: Arc::new(vec![action(Some(PLACE), "menu", "x.edit")]),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: super::identity_say(),
    };
    let why = g
        .fire(Gesture::menu_entry("x.edit"), Some(&key), &[])
        .unwrap_err();
    assert_eq!(why.code, "bad-arguments");
    assert_eq!(
        crate::ask_refused(&why).field.as_deref(),
        Some("note"),
        "{why:?}"
    );
}
