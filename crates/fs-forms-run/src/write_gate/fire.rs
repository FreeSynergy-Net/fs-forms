//! The gestures of a place: a component says WHAT the reader did (`drop`, `menu`, `quick-add`, `activate`) and with which values (the
//! `args` of the slot in the contract); this file finds the `[[action]]` of the description for (this place, this trigger) and carries
//! it out: the way is gesture, action, command, then ONE of two ways. A slot WITH `args` goes through the channel of the form the
//! module binds the command to ([`Records::channel_of`], the arguments are named as the channels); a slot WITHOUT `args` calls the
//! command with the record only ([`Records::invoke_command`]), so a menu command the form has no channel for is still possible. No
//! channel name is known here and there is no fallback "the name of the channel is the command": what no action binds, or the
//! module binds to no channel, is refused `gesture-unbound{trigger}`.
//!
//! The ENTRY ([`Gesture::entry`], only at the slot `menu`) is the name of one line of the context menu; the name of an action is its
//! command (the description gives an action no other name). Every action of the place with that name runs; without an entry the one
//! action of the place and trigger is taken, several are `gesture-ambiguous`.
//!
//! Several actions of one name run one after the other; if the module refuses a later one, the earlier ones are NOT taken back (the
//! contract of `FormWrite::fire` has no rollback). An action with `confirm` runs only after the reader answered
//! ([`Gesture::answered`]): before that it is refused `confirm-needed`, before any call; `may_fire` lets it through (the menu offers it,
//! `ask_of` builds the question). An action `open` is refused `open-unsupported` (the owner of the windows carries it out).
//!
//! The call of the module is checked before it is made, by the declaration of the command (`commands.json`): a name the record supplies
//! (`one_of` with `record`) is never sent as an argument, even when the command declares no parameters; with parameters declared, a name
//! that is none of them is `form-write-unknown{field}` and a required one without a value is `form-write-missing{field}` (only when
//! values are given or the reader answered). A slot with `args` and a gesture NOT answered goes through the channel even when the command
//! declares parameters (the component fills the channels itself); the way changes to the command only with the answer of the dialog.
//! A confirmation without fields (`confirm`, no parameters declared) answered at a slot with `args` has no declared names to carry, so it
//! stays on the channel way with the values the slot gives.
//!
//! Pattern: Command (the action is the command object, the gate the invoker); the choice of way is a Strategy over the slot's `args`.

use fs_components_core::form_write::{Gesture, WriteArg, WriteDone, WriteRefused, trigger};
use fs_components_kanban::Answer;
use fs_forms_layout::CatalogRules;

use super::{WriteGate, texts_of};
use crate::view::ActionView;

/// `gesture-unbound{trigger, why}`: the same code the contract names, with WHICH of the three places refused (no action of the place
/// for the trigger / the block has no such slot / the module binds the command to no channel of the form), so a status line that says
/// "no action is bound" can be traced in a log and in a test.
fn unbound(trigger: &str, why: &str) -> WriteRefused {
    let mut refused = WriteRefused::unbound(trigger);
    refused.params.push(("why".to_owned(), why.to_owned()));
    refused
}

/// How a gesture reaches the module.
///
/// Pattern: Strategy (the two ways of carrying a gesture out); [`Way::allowed`] is the ONE place that asks the records whether the
/// person may use the way, so `may_fire`, the menu and the dialog can never read the two questions differently.
enum Way {
    /// A channel of the form, with the arguments of the slot (named as the channels).
    Channel(String),
    /// A command key with the record only.
    Command(String),
}

impl Way {
    /// Whether the records say the person may use this way for `record`: a channel by its own right (`can_channel`), a command by the
    /// `may` of the record, or of the page when there is no record (a create is a command of the page).
    fn allowed(&self, gate: &WriteGate, record: Option<&str>) -> bool {
        match self {
            Self::Channel(channel) => gate.records.can_channel(gate.at(), channel, record),
            Self::Command(command) => gate.records.can_command(gate.at(), command, record),
        }
    }
}

impl WriteGate {
    /// The actions of this place for the gesture: none (or an entry no action carries, or an entry at a slot without entries) =
    /// `gesture-unbound`, several without an entry = `gesture-ambiguous`.
    pub(super) fn actions_of(
        &self,
        gesture: Gesture<'_>,
    ) -> Result<Vec<&ActionView>, WriteRefused> {
        let here = self.actions.iter().filter(|a| {
            a.at.as_deref() == Some(self.place.as_str()) && a.trigger == gesture.trigger
        });
        let hits: Vec<&ActionView> = match gesture.entry {
            None => here.collect(),
            // only the slot `menu` has entries
            Some(_) if gesture.trigger != trigger::MENU => Vec::new(),
            Some(entry) => here.filter(|a| a.command == entry).collect(),
        };
        match hits.len() {
            0 => Err(unbound(gesture.trigger, "no-action")),
            1 => Ok(hits),
            _ if gesture.entry.is_some() => Ok(hits),
            _ => Err(WriteRefused::ambiguous(gesture.trigger)),
        }
    }

    /// The way of ONE action: from the action to the command, then by the `args` of the slot.
    fn way(&self, gesture: Gesture<'_>, action: &ActionView) -> Result<Way, WriteRefused> {
        let trigger = gesture.trigger;
        // an action `open` is carried out by the owner of the windows, not by the records: refused with its own code, never silent
        if action.open.is_some() {
            return Err(WriteRefused::new("open-unsupported"));
        }
        let args = crate::blocks::Blocks::rules()
            .command_args(&self.block, trigger)
            .ok_or_else(|| unbound(trigger, "no-slot"))?;
        if args.is_empty() {
            return Ok(Way::Command(action.command.clone()));
        }
        // the reader answered the dialog of the command: its values are named as the module DECLARES the parameters (`commands.json`),
        // not as the channels of the slot (`label`): they go to the command as they are, never through the names of the channels
        if gesture.answered
            && !self
                .records
                .command_params(self.source, &action.command)
                .is_empty()
        {
            return Ok(Way::Command(action.command.clone()));
        }
        let channel = self
            .records
            .channel_of(self.at(), &action.command)
            .ok_or_else(|| unbound(trigger, "no-channel"))?;
        Ok(Way::Channel(channel))
    }

    /// Every way of the gesture (one per action), or the first refusal.
    fn ways(&self, gesture: Gesture<'_>) -> Result<Vec<Way>, WriteRefused> {
        self.actions_of(gesture)?
            .into_iter()
            .map(|a| self.way(gesture, a))
            .collect()
    }

    /// May the gesture be used now (the way is there and the module says the person may).
    pub(super) fn may_gesture(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<(), WriteRefused> {
        for way in self.ways(gesture)? {
            if !way.allowed(self, record) {
                return Err(WriteRefused::new("locked"));
            }
        }
        Ok(())
    }

    /// The gesture happened: ONE call of the module per action, or a refusal as a code. A refusal that stops the gesture BEFORE the
    /// module is asked (`locked`, `gesture-unbound`, `confirm-needed`, `form-write-missing` ...) leaves a log line of its own: the
    /// module logs only what it was sent ([`FormRecords`](crate::form_data::FormRecords) `commit`), so without this line a save that
    /// never reached the module is a silence in the log (K-1 of the acceptance).
    pub(super) fn gesture(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let mut sent = false;
        let done = self.carry_out(gesture, record, args, &mut sent);
        // a refusal of the module itself (`sent`) is already on the log as the module's own line: no second, false "not sent" line
        if let (Err(refused), false) = (&done, sent) {
            let commands: Vec<&str> = self
                .actions_of(gesture)
                .map(|a| a.iter().map(|a| a.command.as_str()).collect())
                .unwrap_or_default();
            crate::write::log::say(&crate::write::log::unsent(
                &self.place,
                gesture.trigger,
                &commands,
                refused,
            ));
        }
        done
    }

    fn carry_out(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
        sent: &mut bool,
    ) -> Result<WriteDone, WriteRefused> {
        self.may_gesture(gesture, record)?;
        // an action that asks first is carried out only after the reader answered (`Gesture::answered`): never without the question
        if !gesture.answered && self.actions_of(gesture)?.iter().any(|a| self.asks_first(a)) {
            return Err(WriteRefused::new("confirm-needed"));
        }
        if !gesture.answered && record.is_none() {
            for action in self.actions_of(gesture)? {
                self.bound_by_page(&action.command, args)?;
            }
        }
        let mut made = None;
        for way in self.ways(gesture)? {
            *sent = false;
            let (answer, id) = match way {
                Way::Channel(channel) => {
                    let values = texts_of(args)?;
                    *sent = true;
                    self.records
                        .invoke_made(self.at(), &channel, record, &values)
                }
                Way::Command(command) => {
                    // values given (a dialog answered, or a caller that fills fields itself): a required parameter without a value and a
                    // name that is no parameter are never sent. A call without values (a menu delete on a record) is not checked here.
                    // the alternatives the module declares (`one_of`) are asked on every call: the record or its id
                    self.one_of(&command, record, args)?;
                    // the revision of the record the reader saw is the `expect` of the call: a command that wants one and has none is
                    // refused here, before anything is sent
                    let expect = self.expect_for(&command, record, gesture.answered)?;
                    let given = !args.is_empty();
                    if gesture.answered || given {
                        self.require(&command, record, args)?;
                    }
                    let values = texts_of(args)?;
                    *sent = true;
                    match expect {
                        Some(token) => self.records.invoke_command_expecting(
                            self.at(),
                            &command,
                            record,
                            &values,
                            Some(&token),
                        ),
                        None => {
                            self.records
                                .invoke_command_made(self.at(), &command, record, &values)
                        }
                    }
                }
            };
            self.answer(answer)?;
            made = id.or(made);
        }
        Ok(done(made, record))
    }
}

/// What the caller of a gesture gets: the id of the record a call WITHOUT a record made (a create). A call on a record made nothing
/// new, whatever the module names.
pub(super) fn done(made: Option<String>, record: Option<&str>) -> WriteDone {
    WriteDone {
        record: made.filter(|_| record.is_none()),
        ..WriteDone::default()
    }
}

impl WriteGate {
    /// The answer of the records as the port wants it: accepted fires the observer, a refusal is its code, a question is its own code.
    pub(super) fn answer(&self, answer: Answer) -> Result<WriteDone, WriteRefused> {
        match answer {
            Answer::Accepted => {
                self.after.fire();
                Ok(WriteDone::default())
            }
            Answer::Refused(reason) => Err(match crate::records::field_of(&reason) {
                Some(field) => WriteRefused::at_field(&reason.code, field),
                None => WriteRefused::new(&reason.code),
            }),
            // the gate asks no question of the reader: a question is a refusal with its own code, never a silent "unsupported"
            Answer::Ask(_) => Err(WriteRefused::new(
                fs_components_core::form_write::ASK_UNSUPPORTED,
            )),
        }
    }
}
