//! The page of a window the owner opens (`HostWindows`) sets the lines of its menus again at every choice, also the page made by a change
//! of the frontend (a new page has a new scope).
//!
//! Pattern: none (tests). Mutant (by hand, red): `menus_on_change` out of `root_page` -> both tests fail (the hook never fires).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_core::page_scope::PageScope;
use fs_components_words::Locale;

use super::root_page;
use crate::after_write::AfterWrite;
use crate::compose::{Composition, HostState};
use crate::page::Page;
use crate::records::NoRecords;
use crate::style::StyleCell;
use crate::view::View;
use crate::words::words;

const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

fn page(after: &AfterWrite) -> Page {
    let loc = Locale::english();
    let comp = Composition {
        state: HostState::Ready,
        screens: Vec::new(),
        lacking: Vec::new(),
        notices: Vec::new(),
    };
    root_page(
        &words(&loc),
        &loc,
        &View::default(),
        &comp,
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        &std::collections::HashMap::default(),
        after.clone(),
    )
}

fn counting() -> (AfterWrite, Arc<AtomicUsize>) {
    let (after, n) = (AfterWrite::default(), Arc::new(AtomicUsize::new(0)));
    let c = n.clone();
    after.set(move || {
        c.fetch_add(1, Ordering::SeqCst);
    });
    (after, n)
}

#[test]
fn a_choice_on_the_page_sets_the_menus_again_and_so_does_clearing_it() {
    let (after, n) = counting();
    let p = page(&after);
    p.ctx.scope.choose("boards", Some(BOARD));
    assert_eq!(n.load(Ordering::SeqCst), 1);
    p.ctx.scope.choose("boards", None);
    assert_eq!(n.load(Ordering::SeqCst), 2);
}

#[test]
fn the_page_after_a_change_of_the_frontend_is_signed_up_too() {
    let (after, n) = counting();
    let _old = page(&after);
    let new = page(&after); // what `switch` does: a new page over the same window hook
    new.ctx.scope.choose("boards", Some(BOARD));
    assert_eq!(n.load(Ordering::SeqCst), 1, "only the new page chose");
}
