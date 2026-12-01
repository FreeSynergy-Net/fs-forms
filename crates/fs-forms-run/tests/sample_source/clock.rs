//! The "now" of a sample set as the clock of the records the picture host hands to the window.
//!
//! Pattern: Adapter – `SampleSet::now_utc` (chrono) -> the host port `Clock`.

use std::sync::Arc;

use fs_forms_testdata::SourceSpec;

/// The "now" of the set when a fixed source gave one (the day its data were made), as the starter hands it to the window
/// (`FormRecords.clock`); the set is built a second time by `serve` (cheap, deterministic) and a failing build ends in `None` here (`serve`
/// reports it); generated data have none and the clock stays the system's. `--sample-now` still wins (`sources::clock_of`).
pub(super) fn set_clock(source: &SourceSpec) -> Option<Arc<dyn fs_forms_run::Clock>> {
    let set = source.build().ok()?;
    let now = set.now_utc(&source.spec.anchor.zone).ok()??;
    Some(Arc::new(fs_forms_run::FixedClock::new(now)))
}
