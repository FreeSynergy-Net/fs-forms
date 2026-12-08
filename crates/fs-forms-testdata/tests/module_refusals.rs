//! What `SampleModule` refuses, called directly (no wrapper): not declared, bad calls, a stale expectation, forbidden by the spec.

mod module_support;

use fs_forms_testdata::Forbid;
use fs_interfaces::module::{Ask, Invocation, ModuleRead, Refusal, StepRef};
use fs_types::Utc;
use module_support::{
    BARS, MOVE, apply, at, bars_with_writes, board, calendar, calendar_module, call, cx, module,
    page, refused, run, take_back,
};

#[test]
fn what_the_declaration_does_not_say_is_refused_with_a_code_never_guessed() {
    // A declaration of the form without `writes` on `move` (the real 1.1.0 has them): it cannot be run from the declaration.
    let text = "bars-in-time@1.1.0 | Bars in time | planned | without writes\n\
        > items | records | ! | 1\n> start | time | ! | 1\n> end | time | ! | 1\n> label | text | ! | 1\n> lane | text | - | 0..1\n\
        > move | command | - | 0..1\n";
    let plain = module(&calendar(false, 0, Vec::new()))
        .declare(&fs_interfaces::forms::parse(text).expect("parses").remove(0));
    let key = page(&plain, BARS).records[0].id.clone();
    let r = refused(run(apply(&plain, call("move", Some(&key), &MOVE))));
    assert_eq!(
        (r.kind.as_str(), r.status, r.detail.as_str()),
        ("unsupported", 501, "sample-error-writes-unknown")
    );
    // `remove` (empty writes) looks like `open`: no effect to run.
    let m = module(&board(Vec::new()));
    let card = page(&m, "cards-in-columns@1.1.0").records[0].id.clone();
    let r = refused(run(apply(&m, call("remove", Some(&card), &[]))));
    assert_eq!(
        (r.kind.as_str(), r.detail.as_str()),
        ("unsupported", "sample-error-effect-unknown")
    );
}

#[test]
fn bad_calls_are_refusals_with_the_kinds_of_the_contract() {
    let m = calendar_module(Vec::new());
    let key = page(&m, BARS).records[0].id.clone();
    let kind = |r: Refusal| (r.kind, r.status);
    let go = |c: Invocation| kind(refused(run(apply(&m, c))));
    assert_eq!(
        go(call("nothing", None, &[])),
        ("unknown-command".into(), 404)
    );
    assert_eq!(
        go(call("move", Some("urn:none"), &MOVE)),
        ("unknown-record".into(), 404)
    );
    assert_eq!(
        go(call("move", Some(&key), &[("zz", "x")])),
        ("bad-arguments".into(), 400)
    );
    assert_eq!(
        go(call("move", Some(&key), &[MOVE[0], MOVE[0], MOVE[1]])),
        ("bad-arguments".into(), 400)
    );
    assert_eq!(
        go(call("move", Some(&key), &[MOVE[0]])),
        ("bad-arguments".into(), 400),
        "end is required"
    );
    assert_eq!(
        go(call("move", Some(&key), &[("start", "tomorrow"), MOVE[1]])),
        ("bad-arguments".into(), 400)
    );
    assert_eq!(
        go(call("move", None, &MOVE)),
        ("bad-arguments".into(), 400),
        "move needs a record"
    );
    assert_eq!(
        go(call("create", Some(&key), &MOVE)),
        ("bad-arguments".into(), 400),
        "create names no record"
    );
    assert_eq!(
        page(&m, BARS).records.len(),
        9,
        "nothing was changed by the refusals"
    );
}

#[test]
fn a_stale_expect_is_a_conflict_and_only_the_latest_change_of_a_record_is_taken_back() {
    let m = calendar_module(Vec::new());
    let key = page(&m, BARS).records[0].id.clone();
    let first = run(apply(&m, call("move", Some(&key), &MOVE)))
        .unwrap()
        .change
        .unwrap();
    let mut stale = call("move", Some(&key), &MOVE);
    stale.expect = Some("1".into());
    let r = refused(run(apply(&m, stale)));
    assert_eq!((r.kind.as_str(), r.status), ("conflict", 409));
    assert_eq!(r.conflict.expect("typed").by.activity, first.activity);
    let second = [
        ("start", "2026-05-13T10:00:00+02:00"),
        ("end", "2026-05-13T11:00:00+02:00"),
    ];
    run(apply(&m, call("move", Some(&key), &second))).unwrap();
    let r = refused(run(take_back(
        &m,
        &cx("p"),
        &first.activity,
        StepRef::default(),
        at(),
    )));
    assert_eq!(
        (r.kind.as_str(), r.status),
        ("conflict", 409),
        "a later change is in between"
    );
    assert_eq!(
        refused(run(take_back(
            &m,
            &cx("p"),
            "nonsense",
            StepRef::default(),
            at()
        )))
        .kind,
        "unknown-change"
    );
}

#[test]
fn rights_are_everything_except_what_the_spec_forbids() {
    let set = calendar(false, 0, Vec::new());
    let keys: Vec<String> = set.rows(BARS).unwrap().into_iter().map(|r| r.key).collect();
    let m = module(&calendar(
        false,
        0,
        vec![Forbid::on("move", &keys[1]), Forbid::everywhere("create")],
    ))
    .declare(&bars_with_writes());
    let who = cx("p");
    let may = |cmd: &str, rec: Option<&str>| {
        m.rules()
            .may(&Ask::new(&who, cmd, rec, Utc::from_millis(0)))
            .is_allowed()
    };
    assert!(!may("move", Some(&keys[1])));
    assert!(may("move", Some(&keys[0])));
    assert!(!may("create", None) && !may("create", Some(&keys[0])));
    assert!(may("change.revert", Some(&keys[1])) && may("anything.else", None));
    assert!(m.rules().hidden(&who, &keys[0], "start").is_none());
}
