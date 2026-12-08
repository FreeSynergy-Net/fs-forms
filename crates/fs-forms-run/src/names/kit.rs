//! The conformance rows every [`super::Names`] runs. The implementation under test comes as a [`NamesStage`]: records whose
//! [`crate::Records::names_port`] is the subject, and the few things the kit makes their owner do.
//!
//! An answer is judged only once it settled: the kit asks again, at most [`NamesSample::polls`] times, so "still loading" for
//! ever never passes a row.
//!
//! Pattern: Template Method (the fixed rows in one order, the stage gives the steps that differ).

mod rows;
mod stage;

pub use rows::check_names;
pub use stage::{NamesStage, Questions};

use std::num::NonZeroU32;

use fs_interfaces::module::{RecordId, TargetType};

use super::Sought;

/// What the implementation under test knows.
pub struct NamesSample {
    /// A type it owns.
    pub owned: TargetType,
    /// A type nobody owns.
    pub foreign: TargetType,
    /// At least two ids of the owned type that exist, with different names the asker may see.
    pub known: Vec<RecordId>,
    /// An id of the owned type that exists and that the asker may not see.
    pub hidden: RecordId,
    /// An id of the owned type that never existed.
    pub unknown: RecordId,
    /// A search that finds at least one more record than its limit.
    pub crowded: Sought,
    /// How often an answer that is not there yet is asked again.
    pub polls: NonZeroU32,
}

/// A row that did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NamesFault {
    /// `owns` does not fit the sample.
    Ownership,
    /// Not one answer per id.
    AnswerCount,
    /// An answer stayed `Pending` through all polls.
    NeverSettles,
    /// The change counter moved because an answer arrived.
    MovedByArrival,
    /// A known record was not given a name.
    KnownNotNamed,
    /// The answers do not follow the order of the ids.
    Order,
    /// An unknown id was answered with something else than "not shown".
    UnknownTold,
    /// A hidden record answers differently from an unknown one.
    HiddenTold,
    /// An id was given out as a name.
    IdAsName,
    /// A foreign type was answered.
    ForeignAnswered,
    /// The candidates never came.
    CandidatesMissing,
    /// More candidates than asked for.
    OverLimit,
    /// The owner changed a name and the change counter stayed.
    CounterStayed,
    /// After the change counter moved the old name is still given.
    StaleName,
    /// A new connection of the owner was given what the old one had answered.
    HeldAfterReconnect,
    /// With two owners of a type one of them was asked or believed.
    TwiceGuessed,
}
