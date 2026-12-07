//! After a write the options of a `select` are the records of the module AFTER the write: a chosen record that was deleted is no longer
//! chosen; with fs-components 0.2.3 the page scope moves to the first record left (one left: that one; none left: cleared; Decision 8e)
//! and the records are told (`Records::rescope`). The fixture is the form `rows` the block `select` reads (a form of another name would
//! give the select no option at all and prove nothing).
//!
//! Pattern: none (tests; `FormRecords` over a spy writer, the real `select` view and the real page scope). Mutant (by hand, red): the
//! `refresh` of a kept mount out of `mount` -> the choice stays on the deleted record.

use crate::SourceId;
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

/// The module's records as the form `rows` (what the block `select` reads), two records, and a page with the select drawn once.
fn page(keep: usize) -> (Arc<Told>, Arc<HostScope>, super::Ctx, String, Vec<String>) {
    let writer = Arc::new(FakeWriter::default());
    let mut all = data();
    all.declared.form.name = "rows".to_owned();
    let gone = all.rows[0].key.clone();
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
    mount(&ctx, "select", ("side", SourceId::UNSAID), &info).expect("the select is drawn");
    scope.choose("boards", Some(&gone));
    // the module deleted the record: the forms read again lack it; `keep` records are left (new keys after the first one)
    let mut after = all;
    after.rows.remove(0);
    let left: Vec<String> = (0..keep)
        .map(|n| {
            if n > 0 {
                let mut more = after.rows[0].clone();
                more.key = format!("urn:uuid:other-{n}");
                after.rows.push(more);
            }
            after.rows[n].key.clone()
        })
        .collect();
    after.rows.truncate(keep);
    *told
        .inner
        .fresh
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(vec![after]));
    mount(&ctx, "select", ("side", SourceId::UNSAID), &info).expect("drawn again");
    (told, scope, ctx, gone, left)
}

#[test]
fn a_deleted_record_is_no_longer_chosen_after_the_window_draws_again() {
    // two records left: the first one left is chosen (components 0.2.3, Decision 8e), never the deleted one, never empty
    let (told, scope, _ctx, gone, left) = page(2);
    assert_ne!(scope.chosen("boards").as_deref(), Some(gone.as_str()));
    assert_eq!(scope.chosen("boards"), Some(left[0].clone()));
    let seen = told.seen.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(
        seen.last(),
        Some(&Some(left[0].clone())),
        "the records were told the new scope"
    );
}

#[test]
fn one_record_left_is_the_choice_and_none_left_clears_the_scope() {
    let (told, scope, _ctx, _gone, left) = page(1);
    assert_eq!(scope.chosen("boards"), Some(left[0].clone()));
    assert_eq!(
        told.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last(),
        Some(&Some(left[0].clone()))
    );
    let (told, scope, _ctx, _gone, _left) = page(0);
    assert_eq!(scope.chosen("boards"), None);
    assert_eq!(
        told.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last(),
        Some(&None),
        "the records were told: cleared"
    );
}
