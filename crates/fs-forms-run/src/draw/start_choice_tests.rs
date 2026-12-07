//! At the start of a page a `select` with several records stands on the first one and the records are told, so the board is read for
//! ONE record and `task.create` finds its `board` (acceptance round 11: two boards, "Nothing chosen", cards of all boards mixed). It
//! is done once per page: a choice that went later is the business of the component (`after-removal`).
//!
//! Pattern: none (tests; `FormRecords` over a spy writer, the real `select` view and the real page scope). Mutants (by hand, red): no
//! call of `start_choice` in `mount` -> nothing is chosen; the call before the `select` has the records -> the empty start stays empty; the `started` mark out -> `after-removal = "none"` is chosen over again.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::page_scope::PageScope;

use super::mount;
use super::place_tests::ctx as tests_ctx;
use crate::form_data::{FormData, FormRecords};
use crate::page_scope::HostScope;
use crate::place_info::{PlaceInfo, from_set};
use crate::records::{Records, SideItem};
use crate::write::fixture::{FakeWriter, data, records};

/// The records of the module that also write down which choices they were told of.
struct Told {
    inner: FormRecords,
    seen: Mutex<Vec<Option<String>>>,
}

impl Records for Told {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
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

/// The form `rows` with `n` records (`urn:board:0` ...).
fn boards(n: usize) -> FormData {
    let mut all = data();
    all.declared.form.name = "rows".to_owned();
    let one = all.rows[0].clone();
    all.rows = (0..n)
        .map(|i| {
            let mut row = one.clone();
            row.key = format!("urn:board:{i}");
            row
        })
        .collect();
    all
}

struct Page {
    told: Arc<Told>,
    scope: Arc<HostScope>,
    ctx: super::Ctx,
    info: PlaceInfo,
}

impl Page {
    fn new(n: usize, set: &[(&str, &str)]) -> Self {
        let told = Arc::new(Told {
            inner: records(&Arc::new(FakeWriter::default()), boards(n)),
            seen: Mutex::default(),
        });
        let scope = HostScope::new();
        scope.rescope_on_change(told.clone(), Arc::new(crate::repaint::BlincRepaint));
        let mut ctx = tests_ctx();
        ctx.records = told.clone();
        ctx.scope = scope.clone();
        let info = from_set(set.iter().copied().chain([("scope", "boards")]));
        Self {
            told,
            scope,
            ctx,
            info,
        }
    }

    fn draw(&self) {
        mount(&self.ctx, "select", "side", &self.info).expect("the select is drawn");
    }

    /// The module's records are now these.
    fn now(&self, data: FormData) {
        *self
            .told
            .inner
            .fresh
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(vec![data]));
    }

    fn chosen(&self) -> Option<String> {
        self.scope.chosen("boards")
    }

    fn seen(&self) -> Vec<Option<String>> {
        self.told
            .seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[test]
fn two_records_at_start_the_first_is_chosen_and_the_records_are_told_once() {
    let page = Page::new(2, &[]);
    page.draw();
    page.draw();
    assert_eq!(page.chosen().as_deref(), Some("urn:board:0"));
    assert_eq!(page.seen(), vec![Some("urn:board:0".to_owned())]);
}

#[test]
fn a_choice_that_is_already_there_stays() {
    let page = Page::new(3, &[]);
    page.scope.choose("boards", Some("urn:board:2"));
    page.draw();
    assert_eq!(page.chosen().as_deref(), Some("urn:board:2"));
}

#[test]
fn a_page_that_started_empty_still_takes_the_first_when_records_arrive() {
    let page = Page::new(0, &[]);
    page.draw();
    assert_eq!(page.chosen(), None);
    page.now(boards(2));
    page.draw();
    assert_eq!(page.chosen().as_deref(), Some("urn:board:0"));
}

#[test]
fn only_the_start_a_later_removal_follows_the_attribute() {
    let page = Page::new(3, &[("after-removal", "none")]);
    page.draw();
    assert_eq!(page.chosen().as_deref(), Some("urn:board:0"));
    let mut left = boards(3);
    left.rows.remove(0);
    page.now(left);
    page.draw();
    page.draw();
    assert_eq!(page.chosen(), None);
}

#[test]
fn several_choices_are_no_page_scope() {
    let page = Page::new(2, &[("multiple", "true")]);
    page.draw();
    assert_eq!(page.chosen(), None);
    assert_eq!(page.seen(), Vec::<Option<String>>::new());
}
