//! `command_of` of `SampleModule`, and the way back over it (`admit_revert`): without a true answer no change is taken back.
//!
//! Pattern: Specification test of the contract (`ModuleCore::command_of`).

mod module_support;

use fs_interfaces::module::{ChangeKind, ModuleCore, StepRef};
use module_support::{
    BARS, MOVE, TITLE, apply, at, calendar_module, call, cx, page, refused, run, take_back,
};

const NEVER: &str = "00000000-0000-7000-8000-000000000000";

#[test]
fn a_change_its_undo_and_the_undo_of_that_name_the_command_that_made_it() {
    let m = calendar_module(Vec::new());
    let key = page(&m, BARS).records[0].id.clone();
    let made = [
        ("start", "2026-05-30T09:00:00+02:00"),
        ("end", "2026-05-30T09:30:00+02:00"),
        (TITLE, "Made"),
    ];
    for (command, record, args) in [
        ("move", Some(key.as_str()), &MOVE[..]),
        ("create", None, &made[..]),
    ] {
        let done = run(apply(&m, call(command, record, args))).expect(command);
        let mut change = done.change.expect("a change").activity;
        for depth in 0..3 {
            let named = run(m.command_of(&cx("p"), &change));
            assert_eq!(named, Ok(Some(command.to_owned())), "{command} {depth}");
            let back = run(take_back(&m, &cx("p"), &change, StepRef::default(), at()));
            let back = back.expect("taken back").change.expect("a change");
            assert_eq!(back.kind, ChangeKind::Undo);
            change = back.activity;
        }
    }
}

#[test]
fn what_is_no_change_of_this_module_has_no_command_and_is_not_taken_back() {
    let m = calendar_module(Vec::new());
    let key = page(&m, BARS).records[0].id.clone();
    run(apply(&m, call("move", Some(&key), &MOVE))).expect("move");
    for id in [NEVER, "no change id", ""] {
        assert_eq!(run(m.command_of(&cx("p"), id)), Ok(None), "{id}");
        let no = refused(run(take_back(&m, &cx("p"), id, StepRef::default(), at())));
        assert_eq!((no.kind.as_str(), no.status), ("unknown-change", 404));
    }
}
