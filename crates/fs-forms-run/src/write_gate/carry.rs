//! The gate's part of the expectation: the dialog pins the revision of its record when it OPENS ([`WriteGate::pin_dialog`], from the same
//! read as the values it shows), the call takes it as its `expect` ([`WriteGate::expect_for`], after `one_of`, before `require`). A command
//! chosen without a dialog reads the record at that moment, which is the moment of choosing. Records that keep no open dialogs
//! (`Records::dialogs` is `None`) read at the moment of sending.
//!
//! Pattern: Memento held by the dialog (see `expectation.rs`); Tell, don't ask: the expectation decides what the call carries.

use fs_interfaces::module::RevisionToken;

use fs_components_core::form_write::WriteRefused;

use super::{DialogKey, Expectation, Pin, WriteGate};

impl WriteGate {
    /// The expectation the module declares for `command`.
    fn expectation_of(&self, command: &str) -> Expectation {
        Expectation::of(self.records.command_decl(self.source, command).as_ref())
    }

    /// The dialog of `command` on `record` opens: the revision of the record is read now and held by the dialog until it is done. A
    /// command that wants none pins nothing.
    pub(super) fn pin_dialog(&self, command: &str, record: Option<&str>) {
        let (Some(record), Some(dialogs)) = (record, self.records.dialogs(self.at())) else {
            return;
        };
        if self.expectation_of(command).is_required() {
            dialogs.open(
                &DialogKey::new(&self.form, command, record),
                Pin::read(&*self.records, self.at(), record),
            );
        }
    }

    /// The `expect` of the call: the pin the dialog holds, else (no dialog) the record as it is now. A command that wants a revision and
    /// has none is refused here, before anything is sent.
    ///
    /// # Errors
    /// `missing-expectation` for a wanted revision without a pin; `form-source-conflict` for an answered dialog whose pin is gone.
    pub(super) fn expect_for(
        &self,
        command: &str,
        record: Option<&str>,
        answered: bool,
    ) -> Result<Option<RevisionToken>, WriteRefused> {
        let expectation = self.expectation_of(command);
        if !expectation.is_required() {
            return Ok(None);
        }
        let Some(record) = record else {
            return expectation.expect_of(None);
        };
        let dialogs = self.records.dialogs(self.at());
        let held = dialogs
            .as_ref()
            .and_then(|d| d.pinned(&DialogKey::new(&self.form, command, record)));
        match (held, dialogs.is_some() && answered) {
            (Some(pin), _) => expectation.expect_of(Some(&pin)),
            // the dialog was answered but holds no pin: the record changed under it and the host read it again (a conflict), so the
            // input belongs to the OLD record. Never sent with the new revision: the reader opens the dialog again.
            (None, true) => Err(WriteRefused::new(&crate::write::conflict::conflict_code())),
            (None, false) => {
                expectation.expect_of(Some(&Pin::read(&*self.records, self.at(), record)))
            }
        }
    }
}
