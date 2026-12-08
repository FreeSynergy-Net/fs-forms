//! The composite over two modules: routing by source, no "first wins", what is merged, and a module that is missing.

mod composite_support;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use composite_support::{Spy, at, pair, s, taken, window};
use fs_forms_run::{
    Answer, Coded, CompositeRecords, FormAt, FormData, Records, RecordsPart, SourceId, refused,
};

#[test]
fn every_question_goes_to_the_part_of_its_source() {
    let (log, planning, board) = pair();
    let w = window(&planning, &board);
    for (n, name) in [(1, "planning"), (2, "board")] {
        let name_owned = Some(name.to_owned());
        assert_eq!(w.command_of(at(n), "c"), name_owned);
        assert_eq!(w.channel_of(at(n), "c"), name_owned);
        assert_eq!(w.naming_field(at(n)), name_owned);
        assert_eq!(w.prefill(at(n), "r", "f"), vec![name.to_owned()]);
        assert_eq!(w.page(at(n), "x").unwrap().unwrap()[0].key, name);
        assert!(w.can_channel(at(n), "c", None) && w.can_command(at(n), "c", None));
        assert!(w.can_revert(s(n), "task.edit"));
        assert_eq!(
            w.command_decl(s(n), "task.edit").unwrap().revert,
            name_owned
        );
        assert!(w.command_params(s(n), "task.edit").is_empty());
        assert_eq!(w.invoke(at(n), "c", None, &[]), Answer::Accepted);
        assert_eq!(w.invoke_command(at(n), "c", None, &[]), Answer::Accepted);
        assert_eq!(w.invoke_made(at(n), "c", None, &[]).1, name_owned);
        assert_eq!(w.invoke_command_made(at(n), "c", None, &[]).1, name_owned);
        assert_eq!(taken(&log), vec![format!("{name} write"); 4]);
    }
}

#[test]
fn a_source_nobody_serves_and_an_unsaid_source_of_two_answer_nothing() {
    let (log, planning, board) = pair();
    let w = window(&planning, &board);
    for asked in [at(9), FormAt::unsaid("rows")] {
        assert_eq!(w.command_of(asked, "c"), None);
        assert!(!w.can_channel(asked, "c", None));
        assert!(w.page(asked, "x").is_err());
        assert_eq!(
            w.invoke(asked, "c", None, &[]),
            refused("form-source-unknown")
        );
    }
    assert!(w.command_decl(SourceId::UNSAID, "task.edit").is_none());
    // a command only ONE module declares needs no source
    assert!(w.command_decl(SourceId::UNSAID, "board").is_some());
    assert_eq!(taken(&log), Vec::<String>::new());
}

#[test]
fn one_source_in_two_parts_is_refused() {
    let (_log, planning, board) = pair();
    let err = CompositeRecords::new(vec![
        RecordsPart::new([s(1)], planning),
        RecordsPart::new([s(1)], board),
    ])
    .unwrap_err();
    assert_eq!(err.code, "host-notice-source-twice");
}

#[test]
fn rows_are_merged_by_source_and_never_cross_to_another_part() {
    let (log, _, board) = pair();
    // rows without a source (the settings host) are those of the part's own sources only; rows of a foreign source are left out
    let settings = Arc::new(Spy::new("settings", 0, &log));
    let liar = Arc::new(Spy::new("liar", 2, &log));
    let w = CompositeRecords::new(vec![
        RecordsPart::new([s(3)], settings),
        RecordsPart::new([s(2)], board),
        RecordsPart::new([s(1)], liar),
    ])
    .unwrap();
    let forms = w.forms();
    let got: Vec<(u32, &str)> = forms
        .iter()
        .map(|d| (d.source, d.rows[0].key.as_str()))
        .collect();
    assert_eq!(got, vec![(2, "board"), (3, "settings")]);
    assert!(FormData::at(&forms, at(1)).is_none());
    assert_eq!(w.side().len(), 3);
    assert!(w.is_sample());
}

#[test]
fn a_missing_module_is_a_problem_of_its_sources_and_the_rest_works() {
    let (_log, planning, _board) = pair();
    let w = CompositeRecords::new(vec![
        RecordsPart::new([s(1)], planning),
        RecordsPart::failed([s(2), s(3)], Coded::new("host-notice-data-unreachable")),
    ])
    .unwrap();
    let problems: Vec<u32> = w.source_problems().iter().map(|p| p.0).collect();
    assert_eq!(problems, vec![2, 3]);
    assert_eq!(w.unavailable(), None);
    assert_eq!(w.forms().len(), 1);
    assert!(w.can_channel(at(1), "c", None));
    assert!(!w.can_channel(at(2), "c", None));
}

#[test]
fn unavailable_only_when_every_part_is() {
    let (log, planning, _) = pair();
    let mut gone = Spy::new("board", 2, &log);
    gone.unavailable = true;
    let gone = Arc::new(gone);
    let w = window(&planning, &gone);
    assert_eq!(w.unavailable(), None);
    assert_eq!(w.source_problems()[0].0, 2);
    assert_eq!(w.stale().as_deref(), Some("board"));
    let all = CompositeRecords::new(vec![RecordsPart::new([s(2)], gone)]).unwrap();
    assert_eq!(all.unavailable().as_deref(), Some("board is gone"));
}

#[test]
fn a_change_reads_only_the_part_that_changed() {
    let (_log, planning, board) = pair();
    let w = window(&planning, &board);
    let before = w.changed();
    board.counter.fetch_add(1, Ordering::SeqCst);
    assert_eq!(w.changed(), before + 1);
    w.reread().unwrap();
    assert_eq!(planning.reads.load(Ordering::SeqCst), 0);
    assert_eq!(board.reads.load(Ordering::SeqCst), 1);
    // asked without a change: all are read
    w.reread().unwrap();
    assert_eq!(planning.reads.load(Ordering::SeqCst), 1);
    assert_eq!(board.reads.load(Ordering::SeqCst), 2);
}
