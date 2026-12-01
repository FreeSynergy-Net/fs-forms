//! The picture host gives the window the "now" of a fixed sample set (`FormRecords.clock`), not the system clock: D-F3 and D-F4 show the
//! week of the data on every day. A generated set has no "now" of its own and keeps the system clock.
//!
//! Mutants: `set_clock` answers `None` (the system clock is back: the day is today, not 2026-11-16).
//!
//! Pattern: Characterization test of the Adapter `sample_source::clock`.

mod sample_source;

use fs_forms_testdata::SourceSpec;
use sample_source::records_of;

fn wish(rest: &str) -> SourceSpec {
    let text = format!(
        "[sample]\nseed = 1\nanchor = {{ week = \"2026-W47\", zone = \"Europe/Berlin\" }}\n[[sample.set]]\nsource = 1\nform = \"bars-in-time@^1.1.0\"\ntype = \"Event\"\n{rest}"
    );
    SourceSpec::from_wish_text(&text).expect("the wish reads")
}

#[test]
fn a_fixed_set_gives_its_now_to_the_records() {
    let now = records_of(wish("fixed = \"events.sample\"\n"))
        .clock()
        .now();
    // 09:00 in Berlin on 16 November 2026 (winter time)
    let want: fs_forms_run::Moment = "2026-11-16T08:00:00Z".parse().expect("rfc3339");
    assert_eq!(now, want);
}

#[test]
fn a_generated_set_keeps_the_system_clock() {
    let now = records_of(wish("count = 3\n")).clock().now();
    assert_ne!(
        now,
        "2026-11-16T08:00:00Z"
            .parse::<fs_forms_run::Moment>()
            .expect("rfc3339")
    );
}
