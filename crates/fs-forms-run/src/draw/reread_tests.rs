//! After a write the options of a `select` are the records of the module AFTER the write: a chosen record that was deleted is no longer
//! chosen (the page scope is cleared or moves to the one record left) and the records are told (`Records::rescope`).
//!
//! Pattern: none (tests; `FormRecords` over a spy writer, the real `select` view and the real page scope). Mutant (by hand, red): the
//! `refresh` of a kept mount out of `mount` -> the choice stays on the deleted record.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::page_scope::PageScope;

use super::mount;
use super::place_tests::ctx as tests_ctx;
use crate::form_data::FormRecords;
use crate::page_scope::HostScope;
use crate::place_info::from_set;
use crate::records::{Records, SideItem};
use crate::write::fixture::{FakeWriter, data, records};

/// The records of the module that also write down which scopes were told of a choice.
struct Told {
    inner: FormRecords,
    seen: Mutex<Vec<Option<String>>>,
}

impl Records for Told {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<crate::form_data::FormData>> {
        self.inner.forms()
    }
    fn rescope(&self, _scope: &str, chosen: Option<&str>) -> bool {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(chosen.map(str::to_owned));
        true
    }
}

#[test]
fn a_deleted_record_is_no_longer_chosen_after_the_window_draws_again() {
    let writer = Arc::new(FakeWriter::default());
    let all = data();
    let (gone, kept) = (all.rows[0].key.clone(), all.rows[1].key.clone());
    let told = Arc::new(Told {
        inner: records(&writer, all.clone()),
        seen: Mutex::default(),
    });
    let scope = HostScope::new();
    scope.rescope_on_change(told.clone(), Arc::new(crate::repaint::BlincRepaint));
    let mut ctx = tests_ctx();
    ctx.records = told.clone();
    ctx.scope = scope.clone();
    let info = from_set([("scope", "boards")]);
    mount(&ctx, "select", "side", &info).expect("the select is drawn");
    scope.choose("boards", Some(&gone));
    // the module deleted the record: the forms read again lack it
    let mut after = all;
    after.rows.retain(|r| r.key == kept);
    after.rows.push(after.rows[0].clone());
    after.rows[1].key = "urn:uuid:other".to_owned();
    *told
        .inner
        .fresh
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(vec![after]));
    mount(&ctx, "select", "side", &info).expect("drawn again");
    assert_ne!(
        scope.chosen("boards").as_deref(),
        Some(gone.as_str()),
        "the deleted record must not stay chosen"
    );
    let seen = told.seen.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(seen.last(), Some(&None), "the records were told: cleared");
}
