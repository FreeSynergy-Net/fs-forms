//! The two ways a gesture becomes ONE call of the module (by a channel of the form, by the key of a command) and the sending of it.
//!
//! Pattern: Command (the [`Invocation`] is the command object; a call that may not be made is its refusal, never sent).

use std::sync::{Arc, PoisonError};

use fs_components_kanban::Answer;
use fs_interfaces::module::RevisionToken;

use super::{FormData, FormRecords};
use crate::form_at::FormAt;
use crate::records::{Records, refused, refused_field};
use crate::write::{Invocation, Writer, declared};

/// A call that may be sent, with the connection it goes to; or the refusal.
pub(super) type Prepared<'a> = Result<(&'a Arc<dyn Writer>, Invocation), Answer>;

impl FormRecords {
    /// The call of a gesture on the channel `channel`.
    pub(super) fn channel_call(
        &self,
        at: FormAt<'_>,
        channel: &str,
        record: Option<&str>,
        values: &[(String, String)],
    ) -> Prepared<'_> {
        let Some(writer) = &self.writer else {
            return Err(refused("unsupported"));
        };
        if !self.can_channel(at, channel, record) {
            return Err(refused("locked"));
        }
        let forms = self.forms();
        let Some(data) = FormData::at(&forms, at) else {
            return Err(refused("locked"));
        };
        let row = record.and_then(|r| data.rows.iter().find(|row| row.key == r));
        let (Some(command), args) = (
            data.command_key(channel),
            data.args_of(channel, row, values),
        ) else {
            return Err(refused("form-write-unmapped"));
        };
        let params = self.command_params(at.source, command);
        let args = match args.and_then(|a| declared::only(data, channel, row, a, &params)) {
            Ok(args) => crate::write::bound::with_context(args, values, &params),
            Err(c) => return Err(refused(&c.code)),
        };
        let call = Invocation {
            source: data.called(at.source),
            form: at.form.to_owned(),
            command: command.to_owned(),
            record: record.map(str::to_owned),
            args,
            expect: None,
        };
        Ok((writer, call))
    }

    /// The call of the command `command` with the arguments as the module names them.
    pub(super) fn command_call(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
        expect: Option<&RevisionToken>,
    ) -> Prepared<'_> {
        let Some(writer) = &self.writer else {
            return Err(refused("unsupported"));
        };
        if !self.can_command(at, command, record) {
            return Err(refused("locked"));
        }
        let forms = self.forms();
        let call = Invocation {
            source: FormData::at(&forms, at).map_or(at.source, |d| d.called(at.source)),
            form: at.form.to_owned(),
            command: command.to_owned(),
            record: record.map(str::to_owned),
            args: args.to_vec(),
            expect: expect.cloned(),
        };
        Ok((writer, call))
    }

    /// Sends one call to the module and, when it is accepted, reads the forms again (the board shows what the module now says,
    /// nothing is guessed here). A refusal is its code. With an accepted call comes the id the module names, if it names one.
    pub(super) fn commit(&self, prepared: Prepared<'_>) -> (Answer, Option<String>) {
        let (writer, call) = match prepared {
            Ok(ready) => ready,
            Err(refusal) => return (refusal, None),
        };
        let answer = writer.invoke_made(&call);
        let said = answer.as_ref().map(|_| ()).map_err(Clone::clone);
        crate::write::log::say(&crate::write::log::line(&self.provider, &call, &said));
        let dialog = call
            .record
            .as_deref()
            .map(|r| crate::DialogKey::new(&call.form, &call.command, r));
        let made = match answer {
            Ok(made) => made.filter(|id| !id.is_empty()),
            Err(c) => {
                // the record changed since the reader opened the dialog: the module wrote nothing. The host reads again, so the record
                // and its carried value are the new ones, and the old pin goes with the dialog (the next opening pins the new record);
                // never a retry with the old input
                if crate::write::conflict::is_conflict(&c) {
                    self.reread();
                    self.close_dialog(dialog.as_ref());
                }
                // the module may say which argument it refuses (`field`): the dialog then shows the reason at that field
                let refusal = match c.params.iter().find(|(k, _)| k == "field") {
                    Some((_, field)) => refused_field(&c.code, field),
                    None => refused(&c.code),
                };
                return (refusal, None);
            }
        };
        self.close_dialog(dialog.as_ref());
        self.reread();
        (Answer::Accepted, made)
    }

    /// The dialog `key` is done: its pin goes.
    fn close_dialog(&self, key: Option<&crate::DialogKey>) {
        if let Some(key) = key {
            self.dialogs.close(key);
        }
    }

    /// Reads the forms of the module again: the board shows what the module now says, nothing is guessed here.
    fn reread(&self) {
        let Some(writer) = &self.writer else {
            return;
        };
        match writer.reload() {
            Ok(all) => {
                *self.fresh.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(all));
                *self.stale.write().unwrap_or_else(PoisonError::into_inner) = None;
            }
            Err(why) => {
                // the module may have written (or refused): the old state stays, the log says why and the window shows the notice
                // (`Edit::install` reads `stale` after every accepted write)
                crate::write::log::say(&crate::write::log::reload_failed(&why));
                *self.stale.write().unwrap_or_else(PoisonError::into_inner) =
                    Some("host-notice-data-reload".to_owned());
            }
        }
    }
}
