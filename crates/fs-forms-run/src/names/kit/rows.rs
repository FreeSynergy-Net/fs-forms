//! The rows themselves, in the order they need: arrival first (only a fresh subject has something to wait for), the changes last.
//!
//! Pattern: Template Method (the fixed sequence).

use fs_interfaces::module::{Named, RecordId};

use super::{NamesFault, NamesSample, NamesStage};
use crate::names::{Candidates, Referred};

/// Asks until nothing is `Pending`, at most `polls` times.
fn settled(
    stage: &dyn NamesStage,
    sample: &NamesSample,
    ids: &[RecordId],
    faults: &mut Vec<NamesFault>,
) -> Vec<Referred> {
    let mut answers = Vec::new();
    for _ in 0..sample.polls.get() {
        answers = stage.records().names_port().names(&sample.owned, ids);
        if !answers.contains(&Referred::Pending) {
            break;
        }
        stage.step();
    }
    if answers.contains(&Referred::Pending) {
        note(faults, NamesFault::NeverSettles);
    }
    if answers.len() != ids.len() {
        note(faults, NamesFault::AnswerCount);
    }
    answers
}

fn note(faults: &mut Vec<NamesFault>, fault: NamesFault) {
    if !faults.contains(&fault) {
        faults.push(fault);
    }
}

fn is_id(named: &Named, id: &RecordId) -> bool {
    matches!(named, Named::Shown { name, .. } if name == id.as_str())
}

/// What every known, hidden and unknown id is answered.
fn answers(stage: &dyn NamesStage, sample: &NamesSample, faults: &mut Vec<NamesFault>) {
    let mut ids = sample.known.clone();
    ids.push(sample.hidden.clone());
    ids.push(sample.unknown.clone());
    let counter = stage.records().changed();
    let got = settled(stage, sample, &ids, faults);
    if stage.records().changed() != counter {
        note(faults, NamesFault::MovedByArrival);
    }
    for (id, answer) in ids.iter().zip(&got) {
        if matches!(answer, Referred::Answer(named) if is_id(named, id)) {
            note(faults, NamesFault::IdAsName);
        }
    }
    let shown = |a: &Referred| matches!(a, Referred::Answer(Named::Shown { .. }));
    if !got.iter().take(sample.known.len()).all(shown) {
        note(faults, NamesFault::KnownNotNamed);
    }
    let unknown = got.get(sample.known.len() + 1);
    if unknown != Some(&Referred::Answer(Named::NotShown)) {
        note(faults, NamesFault::UnknownTold);
    }
    if got.get(sample.known.len()) != unknown {
        note(faults, NamesFault::HiddenTold);
    }
    ids.reverse();
    let mut backwards = settled(stage, sample, &ids, faults);
    backwards.reverse();
    if backwards != got {
        note(faults, NamesFault::Order);
    }
}

fn foreign(stage: &dyn NamesStage, sample: &NamesSample, faults: &mut Vec<NamesFault>) {
    let subject = stage.records().names_port();
    let said = subject.names(&sample.foreign, &sample.known);
    if said.iter().any(|r| *r != Referred::NoOwner)
        || subject.candidates(&sample.foreign, &sample.crowded).is_ok()
    {
        note(faults, NamesFault::ForeignAnswered);
    }
}

fn candidates(stage: &dyn NamesStage, sample: &NamesSample, faults: &mut Vec<NamesFault>) {
    for _ in 0..sample.polls.get() {
        let subject = stage.records().names_port();
        if let Ok(Candidates::Found(page)) = subject.candidates(&sample.owned, &sample.crowded) {
            let limit = usize::try_from(sample.crowded.limit().get()).unwrap_or(usize::MAX);
            if page.items.len() > limit {
                note(faults, NamesFault::OverLimit);
            }
            if page.items.iter().any(|c| is_id(c.named(), c.id())) {
                note(faults, NamesFault::IdAsName);
            }
            return;
        }
        stage.step();
    }
    note(faults, NamesFault::CandidatesMissing);
}

/// A rename and a new connection: what was held before is not given out again.
fn changes(stage: &dyn NamesStage, sample: &NamesSample, faults: &mut Vec<NamesFault>) {
    let Some(id) = sample.known.first() else {
        return;
    };
    let one = std::slice::from_ref(id);
    let counter = stage.records().changed();
    let renamed = Named::shown("renamed");
    stage.rename(id, renamed.clone());
    if stage.records().changed() == counter {
        note(faults, NamesFault::CounterStayed);
    }
    if settled(stage, sample, one, faults) != [Referred::Answer(renamed)] {
        note(faults, NamesFault::StaleName);
    }
    let again = Named::shown("connected again");
    stage.reconnect(id, again.clone());
    if settled(stage, sample, one, faults) != [Referred::Answer(again)] {
        note(faults, NamesFault::HeldAfterReconnect);
    }
}

fn twice(stage: &dyn NamesStage, sample: &NamesSample, faults: &mut Vec<NamesFault>) {
    let Some(records) = stage.second_owner() else {
        return;
    };
    let before = stage.questions();
    let subject = records.names_port();
    let said = subject.names(&sample.owned, &sample.known);
    let refused = subject
        .candidates(&sample.owned, &sample.crowded)
        .err()
        .is_some_and(|c| c.code == "ref-owner-twice");
    if said.iter().any(|r| *r != Referred::OwnerTwice) || !refused || stage.questions() != before {
        note(faults, NamesFault::TwiceGuessed);
    }
}

/// Every row that does not hold for the subject of `stage`; empty = conforming.
#[must_use]
pub fn check_names(stage: &dyn NamesStage, sample: &NamesSample) -> Vec<NamesFault> {
    let mut faults = Vec::new();
    let subject = stage.records().names_port();
    if !subject.owns(&sample.owned) || subject.owns(&sample.foreign) {
        faults.push(NamesFault::Ownership);
    }
    answers(stage, sample, &mut faults);
    foreign(stage, sample, &mut faults);
    candidates(stage, sample, &mut faults);
    changes(stage, sample, &mut faults);
    twice(stage, sample, &mut faults);
    faults
}
