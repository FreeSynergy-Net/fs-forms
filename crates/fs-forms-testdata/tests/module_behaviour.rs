//! `SampleModule` as a `ModuleCore`, called directly (no wrapper): what the commands do, from the declaration only.
#![allow(clippy::many_single_char_names)] // a, b, m, n, p: two calls, one module, a count, a page

mod module_support;

use fs_forms_testdata::SAMPLE_PROVIDER;
use fs_interfaces::module::{ChangeKind, ModuleRead, ProviderKind, StepRef};
use fs_types::Utc;
use module_support::{
    BARS, LANE, MOVE, TITLE, apply, at, bars_with_writes, board, calendar, calendar_module, call,
    cx, module, page, refused, run, take_back, text,
};

#[test]
fn the_page_shows_times_with_the_offset_of_the_zone_and_whole_days_as_dates() {
    let p = page(&calendar_module(Vec::new()), BARS);
    assert_eq!(
        p.records.len(),
        9,
        "8 events (2 of them whole days) + 1 broken row"
    );
    assert_eq!(p.total, Some(9));
    let starts: Vec<&str> = p
        .records
        .iter()
        .flat_map(|r| {
            r.values
                .iter()
                .filter(|v| v.path == "start")
                .map(|v| v.text.as_str())
        })
        .collect();
    assert!(
        starts.iter().any(|s| s.len() == 10 && !s.contains('T')),
        "a whole day is a full-date: {starts:?}"
    );
    assert!(
        starts.iter().any(|s| s.ends_with("+02:00")),
        "May in Berlin is +02:00: {starts:?}"
    );
    assert!(
        p.records
            .iter()
            .all(|r| r.may == ["move", "create"].map(String::from)[..1]),
        "move is offered on a record"
    );
    assert_eq!(p.may, ["create"], "create is offered on the set");
}

#[test]
fn move_writes_start_end_and_lane_from_the_declaration_and_revert_takes_it_back() {
    let m = calendar_module(Vec::new());
    let before = page(&m, BARS);
    let key = before.records[0].id.clone();
    let done = run(apply(&m, call("move", Some(&key), &MOVE))).expect("move");
    let after = page(&m, BARS);
    assert_eq!(text(&after, &key, "start"), Some(MOVE[0].1));
    assert_eq!(text(&after, &key, "end"), Some(MOVE[1].1));
    assert_eq!(text(&after, &key, LANE), Some("moved"));
    let change = done.change.expect("a change was recorded");
    assert_eq!(change.kind, ChangeKind::Update);
    assert_eq!(
        (change.before.as_str(), change.revision.as_str()),
        ("1", "2")
    );
    let undo = run(take_back(
        &m,
        &cx("p"),
        &change.activity,
        StepRef::default(),
        at(),
    ))
    .expect("revert");
    assert_eq!(undo.change.as_ref().map(|c| c.kind), Some(ChangeKind::Undo));
    let back = page(&m, BARS);
    assert_eq!(
        back.records, before.records,
        "the page is as before the move"
    );
    let redo = undo.change.expect("undo change");
    run(take_back(
        &m,
        &cx("p"),
        &redo.activity,
        StepRef::default(),
        at(),
    ))
    .expect("redo");
    assert_eq!(
        page(&m, BARS).records,
        after.records,
        "taking back the undo makes the move again"
    );
}

#[test]
fn a_create_makes_a_record_and_taking_it_back_removes_it() {
    let m = calendar_module(Vec::new());
    let n = page(&m, BARS).records.len();
    let args = [
        ("start", "2026-05-30T09:00:00+02:00"),
        ("end", "2026-05-30T09:30:00+02:00"),
        (TITLE, "Made"),
    ];
    let a = run(apply(&m, call("create", None, &args))).expect("create");
    let b = run(apply(&m, call("create", None, &args))).expect("create");
    assert_ne!(
        a.record, b.record,
        "two creates, two keys (no key of a seed is reused)"
    );
    assert_eq!(page(&m, BARS).records.len(), n + 2);
    run(take_back(
        &m,
        &cx("p"),
        &b.change.unwrap().activity,
        StepRef::default(),
        at(),
    ))
    .expect("revert");
    let p = page(&m, BARS);
    assert_eq!(p.records.len(), n + 1);
    assert!(p.records.iter().all(|r| r.id != b.record));
}

#[test]
fn a_command_runs_from_writes_whatever_its_name_is() {
    // Cards of a board: `move` writes column! order lane, `create` writes title! column! lane (the pinned catalog), no code names them.
    let m = module(&board(Vec::new()));
    let key = "cards-in-columns@1.1.0";
    let p = page(&m, key);
    assert_eq!(p.records.len(), 6);
    let card = p.records[0].id.clone();
    let args = [("column", "done"), ("order", "3"), ("lane", "l9")];
    run(apply(&m, call("move", Some(&card), &args))).expect("move");
    let p = page(&m, key);
    assert_eq!(text(&p, &card, "column"), Some("done"));
    assert_eq!(text(&p, &card, "order"), Some("3"));
    let made = run(apply(
        &m,
        call("create", None, &[("title", "T"), ("column", "todo")]),
    ))
    .expect("create");
    assert!(page(&m, key).records.iter().any(|r| r.id == made.record));
}

#[test]
fn the_provider_says_test_data() {
    let m = calendar_module(Vec::new());
    assert_eq!(m.provider(), SAMPLE_PROVIDER);
    assert_eq!(
        ProviderKind::of(m.provider()),
        ProviderKind::Sample,
        "a host recognises example data by the provider text"
    );
    assert_eq!(
        ProviderKind::of("net.freesynergy.Planning"),
        ProviderKind::Module
    );
    assert_eq!(m.level(), 2);
    let r = refused(run(m.blob(&cx("p"), "x", "image")));
    assert_eq!(r.kind, "unsupported");
}

#[test]
fn every_command_channel_is_declared_and_a_change_carries_the_instant_of_its_stamp() {
    let m = module(&calendar(false, 0, Vec::new())).declare(&bars_with_writes());
    let form = bars_with_writes();
    let channels: std::collections::BTreeSet<&str> = form
        .channels
        .iter()
        .filter(|c| c.arts.first() == Some(&fs_interfaces::forms::Art::Command))
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(
        m.declared()
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        channels
    );
    let facts = |key: &str| {
        let f = m.declared().get(key).expect("declared");
        (f.kind.as_str(), f.activity.as_str(), f.human_only)
    };
    assert_eq!(facts("create"), ("Event", "Create", false));
    assert_eq!(facts("move"), ("Event", "Update", false));
    let key = page(&m, BARS).records[0].id.clone();
    let done = run(apply(&m, call("move", Some(&key), &MOVE))).expect("move");
    let change = done.change.unwrap();
    assert_eq!(change.at, at());
    let later = Utc::from_millis(1_900_000_000_000);
    let undo = run(take_back(
        &m,
        &cx("p"),
        &change.activity,
        StepRef::default(),
        later,
    ))
    .expect("undo");
    assert_eq!(undo.change.unwrap().at, later);
}
