//! A choice on a page tells the records ([`Records::rescope`]): `Some(iri)` for a record, `None` when cleared; when the records read
//! again, the page counts it and THEN wakes the window; records that read nothing (the default) cost no count and no wake.
//!
//! Pattern: none (tests; a Test Double stands for the records). Mutants (by hand, red): `rescope_on_change` out of the wiring -> the
//! fake is never called; wake before count -> `counted_before_wake` is 0; count although `rescope` said `false` -> the null test fails.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::page_scope::PageScope;

use super::HostScope;
use crate::records::{Records, SideItem};
use crate::repaint::Repaint;

pub(crate) const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

/// Records that remember every call of `rescope` and answer `reads`.
pub(crate) struct RescopeFake {
    pub calls: Mutex<Vec<(String, Option<String>)>>,
    pub reads: bool,
}

impl RescopeFake {
    pub(crate) fn new(reads: bool) -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::default(),
            reads,
        })
    }

    pub(crate) fn seen(&self) -> Vec<(String, Option<String>)> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Records for RescopeFake {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((scope.to_owned(), chosen.map(str::to_owned)));
        self.reads
    }
}

/// Wakes: remembers how many changes were counted at the moment of each wake.
struct Woken {
    scope: Arc<HostScope>,
    counted_before_wake: AtomicUsize,
    wakes: AtomicUsize,
}

impl Repaint for Woken {
    fn wake(&self) {
        self.counted_before_wake.store(
            usize::try_from(self.scope.rescopes()).unwrap_or(0),
            Ordering::SeqCst,
        );
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

fn woken(scope: &Arc<HostScope>) -> Arc<Woken> {
    Arc::new(Woken {
        scope: Arc::clone(scope),
        counted_before_wake: AtomicUsize::new(0),
        wakes: AtomicUsize::new(0),
    })
}

#[test]
fn a_choice_and_clearing_it_reach_the_records_then_count_then_wake() {
    let (s, fake) = (HostScope::new(), RescopeFake::new(true));
    let wake = woken(&s);
    s.rescope_on_change(fake.clone(), wake.clone());
    s.choose("boards", Some(BOARD));
    s.choose("boards", None);
    assert_eq!(
        fake.seen(),
        vec![
            ("boards".to_owned(), Some(BOARD.to_owned())),
            ("boards".to_owned(), None)
        ]
    );
    assert_eq!((s.rescopes(), wake.wakes.load(Ordering::SeqCst)), (2, 2));
    assert_eq!(
        wake.counted_before_wake.load(Ordering::SeqCst),
        2,
        "the count was in before the last wake"
    );
}

#[test]
fn records_that_read_nothing_cost_no_count_and_no_wake() {
    let (s, fake) = (HostScope::new(), RescopeFake::new(false));
    let wake = woken(&s);
    s.rescope_on_change(fake.clone(), wake.clone());
    s.choose("boards", Some(BOARD));
    assert_eq!(fake.seen().len(), 1, "they were told");
    assert_eq!((s.rescopes(), wake.wakes.load(Ordering::SeqCst)), (0, 0));
    // the default of the port: nothing read again
    assert!(!crate::records::NoRecords.rescope("boards", Some(BOARD)));
}

#[test]
fn an_unchanged_choice_and_a_closed_page_tell_the_records_nothing() {
    let (s, fake) = (HostScope::new(), RescopeFake::new(true));
    s.rescope_on_change(fake.clone(), woken(&s));
    s.choose("boards", Some(BOARD));
    s.choose("boards", Some(BOARD));
    assert_eq!(fake.seen().len(), 1);
    s.close();
    s.choose("boards", None);
    assert_eq!(fake.seen().len(), 1, "closed: nobody is told");
}
