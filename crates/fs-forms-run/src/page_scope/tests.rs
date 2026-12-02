//! Tests: the choice is kept per page, the host word `selected-list` is not empty after a choice, a source follows the choice, the
//! subscriptions are held and let go, the choice wakes the window (count first, then wake), `context-bound` parameters of a question
//! are filled from the page scope and hidden, an unbound scope leaves the field to the reader.
//!
//! Pattern: none (tests). Mutants (by hand, red): `selected_list` always empty; `bind_scope` left out of
//! `ask_of`; the guard dropped at once; `close` without the `closed` flag (the listener still counts after it).
//! The window's own wiring (a scope per page, the menu bar reading the page in front) is tested in `window/menu_scope_tests.rs`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_core::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, WriteValue,
};
use fs_components_core::page_scope::PageScope;

use super::{HostScope, ScopedWrite};
use crate::changes::ChangeCounter;
use crate::feed::Want;
use crate::repaint::Repaint;

const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

#[test]
fn each_page_keeps_its_own_choice() {
    let (a, b) = (HostScope::new(), HostScope::new());
    a.choose("boards", Some(BOARD));
    assert_eq!(a.chosen("boards").as_deref(), Some(BOARD));
    assert_eq!(b.chosen("boards"), None, "the other page chose nothing");
}

#[test]
fn selected_list_is_empty_until_chosen_and_not_empty_after() {
    let s = HostScope::new();
    assert_eq!(s.selected_list("boards"), "");
    s.choose("boards", Some(BOARD));
    assert_eq!(s.selected_list("boards"), BOARD);
    s.choose("boards", None);
    assert_eq!(
        s.selected_list("boards"),
        "",
        "a cleared choice reads everything again"
    );
}

fn want(follows: Option<&str>) -> Want {
    Want {
        n: 1,
        range: "planning@>=0.0.1, <0.1.0".into(),
        data_type: "Task".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: follows.map(str::to_owned),
        template: None,
    }
}

#[test]
fn a_source_that_follows_the_choice_reads_the_chosen_record() {
    let s = HostScope::new();
    let follower = want(Some("boards"));
    assert_eq!(follower.scoped(&*s).scope, "");
    s.choose("boards", Some(BOARD));
    assert_eq!(follower.scoped(&*s).scope, BOARD);
    assert_eq!(
        want(None).scoped(&*s).scope,
        "",
        "a source that follows nothing stays as it is"
    );
}

#[derive(Default)]
struct Woken(AtomicUsize);

impl Repaint for Woken {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_choice_counts_then_wakes_once_and_the_subscription_is_held_until_closed() {
    let s = HostScope::new();
    let (counter, woken) = (ChangeCounter::new(), Arc::new(Woken::default()));
    s.wake_on_change(counter.clone(), woken.clone());
    assert_eq!(s.subscriptions(), 1, "the host holds what listen gave back");
    s.choose("boards", Some(BOARD));
    s.choose("boards", Some(BOARD));
    assert_eq!(
        (counter.get(), woken.0.load(Ordering::SeqCst)),
        (1, 1),
        "an unchanged choice tells nobody"
    );
    s.close();
    assert_eq!(s.subscriptions(), 0);
    s.choose(
        "boards",
        Some("urn:uuid:22222222-2222-2222-2222-222222222222"),
    );
    assert_eq!(
        (counter.get(), woken.0.load(Ordering::SeqCst)),
        (1, 1),
        "a closed page tells nobody any more"
    );
}

#[test]
fn the_active_scope_stands_for_the_page_that_is_shown() {
    let (a, b) = (HostScope::new(), HostScope::new());
    let shown = Arc::new(std::sync::Mutex::new(Some("a".to_owned())));
    let now = Arc::clone(&shown);
    let bar = super::ActiveScope::new(
        vec![("a".into(), a.clone()), ("b".into(), b.clone())],
        Arc::new(move || now.lock().expect("lock").clone()),
    );
    a.choose("boards", Some(BOARD));
    assert_eq!(bar.chosen("boards").as_deref(), Some(BOARD));
    *shown.lock().expect("lock") = Some("b".to_owned());
    assert_eq!(bar.chosen("boards"), None, "page b chose nothing");
    bar.choose("boards", Some(BOARD));
    assert_eq!(b.chosen("boards").as_deref(), Some(BOARD));
}

/// A write port whose question has one `context-bound` parameter (`board`) and one ordinary one.
struct Asking;

impl FormWrite for Asking {
    fn can(&self, _: &str, _: Option<&str>) -> bool {
        false
    }
    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("locked"))
    }
    fn ask_of(&self, _: Gesture<'_>, _: Option<&str>) -> Result<Option<CommandAsk>, WriteRefused> {
        let mut board = AskField::new("board", AskKind::Text, "Board");
        board.context = Some("boards".to_owned());
        board.required = true;
        Ok(Some(CommandAsk {
            title: "New".into(),
            items: vec![
                AskItem::Field(board),
                AskItem::Field(AskField::new("title", AskKind::Text, "Title")),
            ],
            confirm: None,
        }))
    }
}

fn ask_through(scope: &Arc<HostScope>) -> CommandAsk {
    let w = ScopedWrite {
        inner: Arc::new(Asking),
        scope: scope.clone(),
    };
    w.ask_of(Gesture::new("quick-add"), None)
        .expect("allowed")
        .expect("asks")
}

#[test]
fn a_context_bound_parameter_is_filled_from_the_page_and_hidden() {
    let s = HostScope::new();
    s.choose("boards", Some(BOARD));
    let ask = ask_through(&s);
    let fields = ask.fields();
    assert_eq!(fields[0].values, [WriteValue::Text(BOARD.to_owned())]);
    assert!(
        fields[0].hidden,
        "the reader is not asked for what the page already says"
    );
    assert!(!fields[1].hidden, "an ordinary field stays");
    assert_eq!(fields[1].values, []);
}

#[test]
fn without_a_choice_the_context_bound_field_stays_for_the_reader() {
    let ask = ask_through(&HostScope::new());
    let board = &ask.fields()[0];
    assert!(
        !board.hidden && board.values.is_empty(),
        "a required value is never lost behind a hidden field"
    );
}

#[test]
fn the_other_page_does_not_fill_it() {
    let (a, b) = (HostScope::new(), HostScope::new());
    a.choose("boards", Some(BOARD));
    assert!(!ask_through(&b).fields()[0].hidden);
}

/// A listener a VIEW puts in with `listen` (like `Select::scope`), counting the calls.
fn counting(
    scope: &HostScope,
) -> (
    Arc<AtomicUsize>,
    fs_components_core::page_scope::Subscription,
) {
    let seen = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&seen);
    let guard = scope.listen(Arc::new(move |_scope, _iri| {
        count.fetch_add(1, Ordering::SeqCst);
    }));
    (seen, guard)
}

#[test]
fn dropping_the_guard_of_a_listener_signs_it_off() {
    let s = HostScope::new();
    let (seen, guard) = counting(&s);
    s.choose("boards", Some(BOARD));
    assert_eq!(seen.load(Ordering::SeqCst), 1, "told while the guard lives");
    drop(guard);
    s.choose("boards", None);
    assert_eq!(
        seen.load(Ordering::SeqCst),
        1,
        "the guard is gone: not told"
    );
}

#[test]
fn after_close_no_listener_fires_even_while_a_view_still_holds_its_guard() {
    let s = HostScope::new();
    let (seen, _guard) = counting(&s);
    s.close();
    s.choose("boards", Some(BOARD));
    assert_eq!(
        seen.load(Ordering::SeqCst),
        0,
        "the page is torn down: nothing fires"
    );
}

#[test]
fn a_choice_runs_the_hook_that_sets_the_menus_again() {
    let (scope, after) = (HostScope::new(), crate::after_write::AfterWrite::default());
    let runs = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&runs);
    after.set(move || {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    scope.menus_on_change(after);
    scope.choose("boards", Some(BOARD));
    scope.choose("boards", None);
    assert_eq!(runs.load(Ordering::SeqCst), 2, "set and cleared");
}
