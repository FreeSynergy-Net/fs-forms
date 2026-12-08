//! The one history of a window over two modules, and a part that connects again.

mod composite_support;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use composite_support::{Spy, at, pair, s, taken, window};
use fs_forms_run::{Answer, Coded, CompositeRecords, FormAt, Records, RecordsPart, refused};

fn write(w: &CompositeRecords, source: u32) {
    assert_eq!(w.invoke(at(source), "c", None, &[]), Answer::Accepted);
}

fn depth(w: &CompositeRecords) -> (usize, usize) {
    let h = w.history();
    (h.undoable, h.redoable)
}

#[test]
fn undo_and_redo_follow_the_order_of_the_window_across_modules() {
    let (log, planning, board) = pair();
    let w = window(&planning, &board);
    write(&w, 1);
    write(&w, 2);
    write(&w, 1);
    taken(&log);
    for _ in 0..3 {
        assert_eq!(w.step_back(false), Answer::Accepted);
    }
    assert_eq!(
        taken(&log),
        ["planning undo", "board undo", "planning undo"]
    );
    assert_eq!(depth(&w), (0, 3));
    assert_eq!(w.step_back(true), Answer::Accepted);
    assert_eq!(w.step_back(true), Answer::Accepted);
    assert_eq!(taken(&log), ["planning redo", "board redo"]);
    // a new write ends what could be done again
    write(&w, 2);
    assert_eq!(depth(&w), (3, 0));
}

#[test]
fn a_refused_undo_is_the_answer_and_nothing_is_skipped() {
    let (log, planning, board) = pair();
    let w = window(&planning, &board);
    write(&w, 1);
    write(&w, 2);
    taken(&log);
    board.refuse_undo.store(true, Ordering::SeqCst);
    for _ in 0..2 {
        assert_eq!(w.step_back(false), refused("host-notice-undo-conflict"));
    }
    assert_eq!(depth(&w), (2, 0));
    assert!(
        taken(&log).is_empty(),
        "the older step of planning is not taken instead"
    );
}

#[test]
fn a_step_the_module_lost_is_said_once() {
    let (_log, planning, board) = pair();
    let w = window(&planning, &board);
    write(&w, 1);
    write(&w, 2);
    board.done.store(0, Ordering::SeqCst);
    assert_eq!(w.step_back(false), refused("host-notice-undo-lost"));
    assert_eq!(depth(&w), (1, 0));
    assert_eq!(w.step_back(false), Answer::Accepted);
}

#[test]
fn a_module_without_history_makes_no_step() {
    let (log, planning, _) = pair();
    let mut plain = Spy::new("board", 2, &log);
    plain.plain = true;
    let w = window(&planning, &Arc::new(plain));
    write(&w, 1);
    write(&w, 2);
    taken(&log);
    assert_eq!(depth(&w), (1, 0));
    assert_eq!(w.step_back(false), Answer::Accepted);
    assert_eq!(taken(&log), ["planning undo"]);
    assert_eq!(w.step_back(false), refused("host-notice-undo-empty"));
}

#[test]
fn a_part_that_connects_again_keeps_the_object_drops_its_steps_and_learns_the_choice() {
    let (log, planning, board) = pair();
    let w = window(&planning, &board);
    assert!(w.rescope("selected-list", Some("b1")));
    write(&w, 1);
    write(&w, 2);
    board.counter.store(5, Ordering::SeqCst);
    w.reread().unwrap();
    let before = w.changed();
    taken(&log);

    let again = Arc::new(Spy::new("board2", 2, &log));
    assert!(!w.reconnect(s(7), again.clone()));
    assert!(w.reconnect(s(2), again.clone()));
    assert_eq!(taken(&log), ["board2 scope selected-list b1"]);
    assert!(w.changed() > before, "the counter never falls back");
    assert_eq!(depth(&w), (1, 0));
    assert_eq!(w.forms()[1].rows[0].key, "board2");
    let planning_reads = planning.reads.load(Ordering::SeqCst);
    w.reread().unwrap();
    assert_eq!(again.reads.load(Ordering::SeqCst), 1);
    assert_eq!(planning.reads.load(Ordering::SeqCst), planning_reads);
}

#[test]
fn a_write_routed_before_a_new_connection_never_reaches_the_old_one() {
    let (log, _, board) = pair();
    let w = Arc::new(
        CompositeRecords::new(vec![
            RecordsPart::failed([s(1)], Coded::new("host-notice-data-unreachable")),
            RecordsPart::new([s(2)], board.clone()),
        ])
        .unwrap(),
    );
    let (window, again) = (w.clone(), Arc::new(Spy::new("board2", 2, &log)));
    // an unsaid source is routed by asking for the rows: the part connects again right there, before the call is sent
    *board.on_forms.lock().unwrap() = Some(Box::new(move || {
        assert!(window.reconnect(s(2), again));
    }));
    assert_eq!(
        w.invoke(FormAt::unsaid("rows"), "c", None, &[]),
        refused("host-notice-data-reconnected")
    );
    assert_eq!(taken(&log), Vec::<String>::new());
    assert_eq!(depth(&w), (0, 0));
    write(&w, 2);
    assert_eq!(taken(&log), ["board2 write"]);
}
