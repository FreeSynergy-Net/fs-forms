//! The dialogs that are open and the pin each holds: ONE object per dialog (`key` -> [`Pin`]), set when the dialog opens from the same
//! read as its shown values and replaced together with them (a reload after a conflict drops it, the next opening pins the new
//! record). A command that was chosen without a dialog is not here: it runs at once and reads the record at that moment.
//!
//! Pattern: Registry of Mementos, shared by every gate of the records (the gate of a place is made again on each draw, the dialog is not).

use std::sync::{Arc, Mutex, PoisonError};

use super::expectation::Pin;

/// Which dialog: the command of the form on a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogKey {
    form: String,
    command: String,
    record: String,
}

impl DialogKey {
    /// The dialog of `command` on `record` in `form`.
    #[must_use]
    pub fn new(form: &str, command: &str, record: &str) -> Self {
        Self {
            form: form.to_owned(),
            command: command.to_owned(),
            record: record.to_owned(),
        }
    }
}

/// The open dialogs with their pins.
#[derive(Clone, Debug, Default)]
pub struct OpenDialogs {
    held: Arc<Mutex<Vec<(DialogKey, Pin)>>>,
}

impl OpenDialogs {
    /// The dialog opened with this pin (an earlier pin of the same dialog is replaced).
    pub fn open(&self, key: &DialogKey, pin: Pin) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|(k, _)| k != key);
        held.push((key.clone(), pin));
    }

    /// The pin the dialog holds; `None` = no such dialog is open.
    #[must_use]
    pub fn pinned(&self, key: &DialogKey) -> Option<Pin> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.iter().find(|(k, _)| k == key).map(|(_, p)| p.clone())
    }

    /// The dialog is done (accepted) or its record changed under it (a conflict): its pin goes.
    pub fn close(&self, key: &DialogKey) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|(k, _)| k != key);
    }
}
