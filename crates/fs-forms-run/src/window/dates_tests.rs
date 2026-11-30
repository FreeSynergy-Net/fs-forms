//! K-W3: the date data handed to `ctx_of` are the names of the context (the calendar head draws from `Ctx::dates`), and without
//! a package they stay neutral.
//!
//! Pattern: Characterization test (Dependency Injection at `ctx_of`). Mutant: a fixed `NoDates` there -> the first test is red.

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_mf2::{DateDir, NoDates};
use fs_components_words::{Locale, Weekday, Width};

use super::ctx_of;
use crate::after_write::AfterWrite;
use crate::clock::SystemClock;
use crate::records::NoRecords;
use crate::style::StyleCell;
use crate::view::View;
use crate::words::words;

fn names_in(dates: Arc<dyn fs_components_mf2::DateData>) -> (String, String) {
    let locale = Locale::parse("de").expect("a locale");
    let ctx = ctx_of(
        &words(&locale),
        &locale,
        &View::default(),
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        (AfterWrite::default(), Arc::new(SystemClock), dates),
    );
    (
        ctx.dates.weekday(Weekday::Monday, Width::Long),
        ctx.dates.month(11, Width::Long),
    )
}

#[test]
fn the_injected_package_gives_the_german_names_in_the_context() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let (day, month) = names_in(Arc::new(DateDir::new(root)));
    assert_eq!((day.as_str(), month.as_str()), ("Montag", "November"));
}

#[test]
fn the_standard_is_no_dates_and_the_names_stay_neutral() {
    let (day, _) = names_in(Arc::new(NoDates));
    assert_ne!(day, "Montag", "no package, no German name");
}
