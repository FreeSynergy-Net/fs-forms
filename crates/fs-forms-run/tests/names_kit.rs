//! The conformance rows of `Names` over a fake owner and over the router of the composite, and that every row bites: one broken
//! owner per row.
//!
//! Test: example-based.

mod names_support;

use fs_forms_run::{NamesFault as F, check_names};
use names_support::{Alone, Flaw, Window, sample};

#[test]
fn a_sound_owner_passes_every_row() {
    assert_eq!(check_names(&Alone::new(Flaw::None), &sample()), vec![]);
}

#[test]
fn the_router_of_the_composite_passes_every_row() {
    assert_eq!(check_names(&Window::new(), &sample()), vec![]);
}

#[test]
fn every_row_bites() {
    let table = [
        (Flaw::OwnsEverything, F::Ownership),
        (Flaw::DropsAnAnswer, F::AnswerCount),
        (Flaw::ForEverPending, F::NeverSettles),
        (Flaw::ForEverPending, F::UnknownTold),
        (Flaw::CountsArrivals, F::MovedByArrival),
        (Flaw::NamesNobody, F::KnownNotNamed),
        (Flaw::Sorts, F::Order),
        (Flaw::TellsUnknown, F::UnknownTold),
        (Flaw::TellsHidden, F::HiddenTold),
        (Flaw::IdAsName, F::IdAsName),
        (Flaw::AnswersForeign, F::ForeignAnswered),
        (Flaw::NoCandidates, F::CandidatesMissing),
        (Flaw::IgnoresLimit, F::OverLimit),
        (Flaw::RenamesSilently, F::CounterStayed),
        (Flaw::KeepsOldName, F::StaleName),
        (Flaw::KeepsAcrossConnections, F::HeldAfterReconnect),
        (Flaw::GuessesBetweenTwo, F::TwiceGuessed),
    ];
    for (flaw, row) in table {
        let faults = check_names(&Alone::new(flaw), &sample());
        assert!(faults.contains(&row), "{flaw:?}: {row:?} not in {faults:?}");
    }
}
