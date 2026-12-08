//! The part of a module that is not there.
//!
//! Pattern: Null Object (every question takes the locked default of the port; only the problem of its sources is said).

use crate::form_at::SourceId;
use crate::records::{Records, SideItem};
use crate::view::Coded;

pub(super) struct Failed {
    sources: Vec<SourceId>,
    why: Coded,
}

impl Failed {
    pub(super) fn new(sources: Vec<SourceId>, why: Coded) -> Self {
        Self { sources, why }
    }
}

impl Records for Failed {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.sources
            .iter()
            .map(|s| (s.number(), self.why.clone()))
            .collect()
    }
}
