//! What a page keeps over a rebuild: the mounted components of its blocks and its frames.
//!
//! Pattern: Repository (per page, in memory).

use std::sync::{Arc, LockResult, Mutex, MutexGuard, PoisonError};

use super::Slot;
use crate::frame_run::{FramePart, MountedFrame, run_of};
use crate::place_info::PlaceInfo;

/// One kept frame: its element id and settings, and the mounted object.
type KeptFrame = (String, PlaceInfo, Arc<dyn MountedFrame>);

/// The mounted things of one page.
#[derive(Default)]
pub(crate) struct Mounts {
    blocks: Mutex<Vec<Slot>>,
    frames: Mutex<Vec<KeptFrame>>,
}

impl Mounts {
    /// The components of the blocks.
    pub(crate) fn lock(&self) -> LockResult<MutexGuard<'_, Vec<Slot>>> {
        self.blocks.lock()
    }

    /// The kept frame of `(element, settings)`, else a new one of the frame `name`.
    pub(crate) fn frame(
        &self,
        name: &str,
        part: &FramePart<'_>,
        ctx: &super::Ctx,
    ) -> Option<Arc<dyn MountedFrame>> {
        let kept = self
            .frames
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|k| k.0 == part.elem && k.1 == *part.info)
            .map(|k| k.2.clone());
        if kept.is_some() {
            return kept;
        }
        // mounted outside the lock: mounting may choose, and the listeners of a choice run at once
        let mounted = run_of(name).mount(part, ctx)?;
        let mut frames = self.frames.lock().unwrap_or_else(PoisonError::into_inner);
        frames.retain(|k| k.0 != part.elem);
        frames.push((part.elem.to_owned(), part.info.clone(), mounted.clone()));
        Some(mounted)
    }
}

#[cfg(test)]
pub(crate) mod tabs_tests;
