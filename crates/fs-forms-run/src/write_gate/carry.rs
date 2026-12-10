//! The gate's part of the carried value: the dialog pins the values of the record when it OPENS ([`WriteGate::pin_dialog`], from the same
//! read as the values it shows), the call joins them to its arguments ([`WriteGate::carry`], after `one_of`, before `require`). A command
//! chosen without a dialog reads the record at that moment, which is the moment of choosing. Records that keep no open dialogs
//! (`Records::dialogs` is `None`) read at the moment of sending.
//!
//! Pattern: Decorator of the arguments of the bound call (see `carried.rs`); Tell, don't ask: the pin attaches itself.

use fs_components_core::form_write::{WriteArg, WriteRefused};

use super::{CarriedValues, DialogKey, WriteGate};

impl WriteGate {
    /// The carried parameters the module declares for `command`.
    fn carried_of(&self, command: &str) -> CarriedValues {
        CarriedValues::of(self.records.command_decl(self.source, command).as_ref())
    }

    /// The dialog of `command` on `record` opens: the record's carried values are read now and held by the dialog until it is done.
    pub(super) fn pin_dialog(&self, command: &str, record: Option<&str>) {
        let (Some(record), Some(dialogs)) = (record, self.records.dialogs(self.at())) else {
            return;
        };
        let carried = self.carried_of(command);
        if !carried.is_empty() {
            dialogs.open(
                &DialogKey::new(&self.form, command, record),
                carried.read(&*self.records, self.at(), record),
            );
        }
    }

    /// Joins the carried values to `args`: the pin the dialog holds, else (no dialog) the record as it is now. A required value the
    /// record lacks is refused here, before anything is sent.
    ///
    /// # Errors
    /// `form-write-missing{field}` for a required carried parameter without a value; `form-source-conflict` for an answered dialog
    /// whose pin is gone.
    pub(super) fn carry(
        &self,
        command: &str,
        record: Option<&str>,
        answered: bool,
        args: &mut Vec<WriteArg>,
    ) -> Result<(), WriteRefused> {
        let carried = self.carried_of(command);
        let Some(record) = record.filter(|_| !carried.is_empty()) else {
            return Ok(());
        };
        let dialogs = self.records.dialogs(self.at());
        let held = dialogs
            .as_ref()
            .and_then(|d| d.pinned(&DialogKey::new(&self.form, command, record)));
        match (held, dialogs.is_some() && answered) {
            (Some(pin), _) => pin.attach(args),
            // the dialog was answered but holds no pin: the record changed under it and the host read it again (a conflict), so the
            // input belongs to the OLD record. Never sent with the new revision: the reader opens the dialog again.
            (None, true) => Err(WriteRefused::new(&crate::write::conflict::conflict_code())),
            (None, false) => carried.read(&*self.records, self.at(), record).attach(args),
        }
    }
}
