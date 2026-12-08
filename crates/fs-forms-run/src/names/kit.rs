//! The conformance rows every [`Names`] runs. Skeleton: the rows that need no driving of the implementation.
//!
//! Rows still to add with the implementations (they need a subject that can be driven): `Pending` settles without the change
//! counter moving; after the counter moved the new name is given; hidden and unknown ids answer alike; two owners of one type
//! give `OwnerTwice` and ask neither; an unreachable owner answers `Unreachable`.
//!
//! Pattern: Template Method (the fixed checks, the implementation under test given in).

use fs_interfaces::module::{Named, RecordId, TargetType};

use super::{Candidates, Names, Referred, Sought};

/// What the implementation under test knows.
pub struct NamesSample {
    /// A type it owns.
    pub owned: TargetType,
    /// A type nobody owns.
    pub foreign: TargetType,
    /// Ids of the owned type that exist.
    pub known: Vec<RecordId>,
    /// An id of the owned type that never existed.
    pub unknown: RecordId,
    /// A search that finds at least one more record than its limit.
    pub crowded: Sought,
}

/// A row that did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NamesFault {
    /// `owns` does not fit the sample.
    Ownership,
    /// Not one answer per id.
    AnswerCount,
    /// A foreign type was answered.
    ForeignAnswered,
    /// An unknown id was given a name or called deleted.
    UnknownTold,
    /// More candidates than asked for.
    OverLimit,
}

/// Every row that does not hold for `subject`; empty = conforming as far as checked.
#[must_use]
pub fn check_names(subject: &dyn Names, sample: &NamesSample) -> Vec<NamesFault> {
    let mut faults = Vec::new();
    let mut ids = sample.known.clone();
    ids.push(sample.unknown.clone());

    if !subject.owns(&sample.owned) || subject.owns(&sample.foreign) {
        faults.push(NamesFault::Ownership);
    }
    let own = subject.names(&sample.owned, &ids);
    if own.len() != ids.len() {
        faults.push(NamesFault::AnswerCount);
    }
    if !matches!(
        own.last(),
        Some(Referred::Pending | Referred::Answer(Named::NotShown))
    ) {
        faults.push(NamesFault::UnknownTold);
    }
    let foreign = subject.names(&sample.foreign, &ids);
    if foreign.iter().any(|r| *r != Referred::NoOwner)
        || subject.candidates(&sample.foreign, &sample.crowded).is_ok()
    {
        faults.push(NamesFault::ForeignAnswered);
    }
    if let Ok(Candidates::Found(page)) = subject.candidates(&sample.owned, &sample.crowded)
        && u32::try_from(page.items.len()).map_or(true, |n| n > sample.crowded.limit().get())
    {
        faults.push(NamesFault::OverLimit);
    }
    faults
}
