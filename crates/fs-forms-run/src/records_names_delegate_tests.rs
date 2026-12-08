//! `delegate_gestures!` forwards `names_port`: a wrapper over records hands out the owner of the records inside. Without it every
//! reference behind the wrapper silently says "no owner".
//!
//! Pattern: none (tests; a Test Double stands for the records). Mutant (by hand, red): the `names_port` arm removed from the macro.

use std::sync::Arc;

use fs_interfaces::module::{RecordId, TargetType};

use crate::names::{Candidates, Names, Referred, Sought};
use crate::records::{Records, SideItem};
use crate::view::Coded;

/// Owns the one type `Person`.
struct Persons;

impl Names for Persons {
    fn owns(&self, target: &TargetType) -> bool {
        target.as_str() == "Person"
    }
    fn names(&self, _target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        ids.iter().map(|_| Referred::Pending).collect()
    }
    fn candidates(&self, _target: &TargetType, _sought: &Sought) -> Result<Candidates, Coded> {
        Ok(Candidates::Pending)
    }
}

struct Owning;

impl Records for Owning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn names_port(&self) -> Arc<dyn Names> {
        Arc::new(Persons)
    }
}

struct Wrapper {
    inner: Owning,
}

impl Records for Wrapper {
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    crate::delegate_gestures!(me => me.inner);
}

#[test]
fn a_wrapper_with_the_macro_hands_out_the_names_of_the_records_inside() {
    let person = TargetType::parse("Person").expect("a type");

    assert!(Wrapper { inner: Owning }.names_port().owns(&person));
}
