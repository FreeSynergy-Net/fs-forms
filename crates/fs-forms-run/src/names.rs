//! The name of a record of another kind: a reference field holds only the id, what is drawn is asked of the OWNER of the target
//! type and never stored beside the id. Reading it from a module (the read door) and drawing it are not here.
//!
//! Pattern: Proxy - a stand-in for the referenced record that only reads (name, candidates); writing the reference stays an
//! ordinary command of the field's own module. Over several modules the one that answers is routed by the target type
//! (Registry), with a Null Object (`NoNames`) for records that own nothing.

mod kit;
mod none;
mod values;

pub use kit::{NamesFault, NamesSample, NamesStage, Questions, check_names};
pub use none::NoNames;
pub use values::{Candidates, Referred, Sought, listed_notice, target_of};

use fs_interfaces::module::{RecordId, TargetType};

use crate::view::Coded;

/// Pattern: Proxy - names and candidates of records of another kind, asked of their owner.
///
/// Both questions come from the interface thread and NEVER wait: what is not there yet is `Pending`, and the next call gives it.
///
/// What an implementation owes (checked by [`check_names`] as far as a machine can):
/// 1. It speaks only for the types it [`owns`](Names::owns); for another one it says [`Referred::NoOwner`] and asks nobody.
/// 2. [`names`](Names::names) answers every id, in the order asked. Hidden, not allowed and unknown are the same answer
///    (`Named::NotShown`); the id is never given as a name.
/// 3. An answer that arrives for a `Pending` one is NOT a change of the records: the window is woken and asks again, the change
///    counter ([`crate::Records::changed`]) stays. The counter moves only when records changed, and then nothing held from before
///    is given out again. (Otherwise the arrival would throw away what just arrived, for ever.)
/// 4. It asks on the person's own connection; it never joins, sorts or stores by a name.
/// 5. What it holds from an owner (a cache) it holds so:
///    - for ONE connection of ONE person, never in a process-wide place (above all not in [`crate::RecordHub`]); a new
///      connection drops everything;
///    - only as long as the owner's [`crate::Records::changed`] stays. For that an owner moves its counter whenever what the
///      asking person may see of its records changes (rights, a hidden field, a deletion), not only on edits;
///    - only [`Referred::Answer`]; [`Referred::Pending`], [`Referred::NoOwner`], [`Referred::OwnerTwice`] and
///      [`Referred::Unreachable`] are never kept, and candidates are never kept.
///
/// The ids and candidates are the values of `fs_interfaces::module`, the same the owner answers in. A picker source of a
/// component (today `person_picker::CandidateSource`) is an adapter over this port using these values, not a second set:
/// its person reference is a [`RecordId`], its `display_of` is [`names`](Names::names), its `me` is the `asker` mark.
pub trait Names: Send + Sync {
    /// Whether the records of the type `target` are its own (a module: `kinds[].object` equals `target` exactly).
    fn owns(&self, target: &TargetType) -> bool;

    /// What the records `ids` of the type `target` are called, one answer per id.
    fn names(&self, target: &TargetType, ids: &[RecordId]) -> Vec<Referred>;

    /// The records of the type `target` a person may choose for `sought`, in the rank of the owner.
    ///
    /// # Errors
    /// `ref-no-owner`, `ref-owner-twice`, the code of an owner that cannot be reached, or the owner's refusal.
    fn candidates(&self, target: &TargetType, sought: &Sought) -> Result<Candidates, Coded>;
}
