//! The names of records that own nothing.
//!
//! Pattern: Null Object.

use fs_interfaces::module::{RecordId, TargetType};

use super::{Candidates, Names, Referred, Sought};
use crate::view::Coded;

/// Owns no type: every id has no owner, there is nobody to choose.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoNames;

impl Names for NoNames {
    fn owns(&self, _target: &TargetType) -> bool {
        false
    }

    fn names(&self, _target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        ids.iter().map(|_| Referred::NoOwner).collect()
    }

    fn candidates(&self, _target: &TargetType, _sought: &Sought) -> Result<Candidates, Coded> {
        Err(Coded::new("ref-no-owner"))
    }
}
