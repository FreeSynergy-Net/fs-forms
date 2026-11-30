//! A late `may` (the module connects after the window was built) is read again at the next change: `Attached::refresh_menus` runs the hook
//! that sets the menus again; with no window attached it does nothing.
//!
//! Pattern: none (tests). Mutant (by hand, red): `refresh_menus` without `fire` -> `the_menus_are_set_again_on_request` red.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::Attached;

#[test]
fn the_menus_are_set_again_on_request() {
    let attached = Attached::default();
    attached.refresh_menus(); // nobody listens: nothing happens
    let times = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&times);
    attached.hook().set(move || {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    attached.refresh_menus();
    attached.refresh_menus();
    assert_eq!(times.load(Ordering::SeqCst), 2);
    drop(attached);
}

#[test]
fn a_dropped_window_is_not_refreshed() {
    let attached = Attached::default();
    let hook = attached.hook();
    let times = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&times);
    hook.set(move || {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    drop(attached);
    hook.fire();
    assert_eq!(times.load(Ordering::SeqCst), 0, "the window is gone");
}
