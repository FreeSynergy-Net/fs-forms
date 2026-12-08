//! The ONE history of the window: which part made each step, newest last. The data of a step stay in the module (its own history);
//! here is only the order across modules.
//!
//! A write is a step when the history of its part grew by it, so a module that keeps none (held plain) makes no step. A step the
//! module refuses stays where it is and the refusal is the answer: never skipped. A step whose module no longer has it is taken out
//! WITH a refusal (`host-notice-undo-lost`), so it is said once and does not block the ones before it.
//!
//! Pattern: Command history (two stacks), each entry a reference to the receiver of the command.

use std::sync::PoisonError;

use fs_components_kanban::Answer;
use fs_objects::UndoState;

use super::{CompositeRecords, Held};
use crate::records::{Records, refused};

/// What the window made (`done`) and took back (`undone`), as ids of parts.
#[derive(Debug, Default)]
pub(super) struct Stacks {
    done: Vec<u64>,
    undone: Vec<u64>,
}

impl Stacks {
    pub(super) fn state(&self) -> UndoState {
        UndoState {
            undoable: self.done.len(),
            redoable: self.undone.len(),
        }
    }

    /// The stack a step in that direction is taken from, and the one it goes to.
    fn taken_to(&mut self, redo: bool) -> (&mut Vec<u64>, &mut Vec<u64>) {
        if redo {
            (&mut self.undone, &mut self.done)
        } else {
            (&mut self.done, &mut self.undone)
        }
    }

    pub(super) fn forget(&mut self, part: u64) {
        self.done.retain(|id| *id != part);
        self.undone.retain(|id| *id != part);
    }
}

fn steps(state: UndoState, redo: bool) -> usize {
    if redo { state.redoable } else { state.undoable }
}

impl CompositeRecords {
    fn stacks(&self) -> std::sync::MutexGuard<'_, Stacks> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs a write on `part` and notes it as a step of the window when the part made one. `None` = the part connected again
    /// since it was looked up: nothing is sent, the old connection never gets a write.
    pub(super) fn noted<T>(&self, part: &Held, write: impl FnOnce(&dyn Records) -> T) -> Option<T> {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        // under the lock no part can be swapped until the write is over
        if !self.held().iter().any(|h| h.id == part.id) {
            return None;
        }
        let before = part.records.history().undoable;
        let out = write(&*part.records);
        if part.records.history().undoable > before {
            let mut stacks = self.stacks();
            stacks.done.push(part.id);
            stacks.undone.clear();
        }
        Some(out)
    }

    /// One step back or forward, taken by the part that made the newest one.
    pub(super) fn step(&self, redo: bool) -> Answer {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(id) = self.stacks().taken_to(redo).0.last().copied() else {
            return refused("host-notice-undo-empty");
        };
        let part = self.held().into_iter().find(|h| h.id == id);
        let Some(part) = part.filter(|p| steps(p.records.history(), redo) > 0) else {
            self.stacks().taken_to(redo).0.pop();
            return refused("host-notice-undo-lost");
        };
        let back_before = steps(part.records.history(), !redo);
        let answer = part.records.step_back(redo);
        if answer == Answer::Accepted {
            // a step the module can take the other way again goes to the other stack
            let both_ways = steps(part.records.history(), !redo) > back_before;
            let mut stacks = self.stacks();
            let (from, to) = stacks.taken_to(redo);
            from.pop();
            if both_ways {
                to.push(id);
            }
        }
        answer
    }
}
