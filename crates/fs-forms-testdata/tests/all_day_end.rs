//! The end of a whole-day row of the sample, as the form says it.
//!
//! Pattern: none (tests).

mod fixed_support;

use fixed_support::rows;
use fs_forms_testdata::Period;

/// `bars-in-time` (forms.txt): with `all-day`, `end` names the LAST day. A one-day holiday ends on the day it starts.
#[test]
fn a_one_day_all_day_event_ends_on_the_day_it_starts() {
    let rows = rows(Period::Month(2026, 11));
    let holiday = rows
        .iter()
        .find(|r| r.get("label") == Some("Buß- und Bettag"))
        .expect("the holiday");
    assert_eq!(
        (holiday.get("start"), holiday.get("end")),
        (Some("2026-11-18"), Some("2026-11-18"))
    );
}
