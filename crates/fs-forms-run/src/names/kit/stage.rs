//! What the kit needs of the implementation under test.
//!
//! Pattern: Template Method (its hook operations, given as an object).

use std::sync::Arc;

use fs_interfaces::module::{Named, RecordId};

use crate::records::Records;

/// How many questions (names or candidates) have reached any owner behind the subject so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Questions(pub usize);

/// Pattern: Template Method - the hooks of the conformance rows: the records under test and what their owner is made to do.
pub trait NamesStage {
    /// The records under test now; their [`Records::names_port`] is the subject.
    fn records(&self) -> Arc<dyn Records>;

    /// Lets an owner that answers later make progress between two polls. Default: nothing to wait for.
    fn step(&self) {}

    /// The owner now calls the record `id` so, and moves its change counter.
    fn rename(&self, id: &RecordId, to: Named);

    /// The owner is connected again: a new connection whose change counter says the same as the old one, calling `id` `to`.
    fn reconnect(&self, id: &RecordId, to: Named);

    /// The questions that reached an owner.
    fn questions(&self) -> Questions;

    /// The records with a SECOND owner of the owned type beside the first; `None` = the subject is one owner and cannot have two.
    fn second_owner(&self) -> Option<Arc<dyn Records>> {
        None
    }
}
