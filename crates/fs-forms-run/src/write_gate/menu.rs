//! The menu of a record and the question before a command, as the gate answers them (`FormWrite::menu_lines`, `ask_of`): the lines are
//! the `[[action]]`s of the place with the trigger `menu` (one per command, in the order of the description), each with its word, a lock
//! with its reason (drawn locked, never hidden) and what choosing it asks first; the question is the dialog of the ONE action the
//! gesture names: the fields are the parameters the module declares for the command (nothing is invented: no kind, no word, no group
//! until the module says them), filled from the record when one is edited, and the confirmation of an action that asks first.
//!
//! Pattern: Builder (the question is built from the module's parameters and the action; the description only chooses WHICH command
//! and whether it asks first) over Value Objects (`MenuLine`, `CommandAsk`).

use fs_components_core::ask::{AskField, AskItem, AskKind, AskRefused, CommandAsk, ConfirmAsk};
use fs_components_core::form_write::{Gesture, WriteRefused, WriteValue, trigger};
use fs_components_core::menu::{Asks, MenuLine};

use super::WriteGate;
use crate::view::ActionView;

impl WriteGate {
    /// The actions of the menu of this place, one per command, in the order of the description.
    fn menu_actions(&self) -> Vec<&ActionView> {
        let mut seen: Vec<&str> = Vec::new();
        self.actions
            .iter()
            .filter(|a| {
                a.at.as_deref() == Some(self.place.as_str())
                    && a.trigger == trigger::MENU
                    && !seen.contains(&a.command.as_str())
                    && {
                        seen.push(&a.command);
                        true
                    }
            })
            .collect()
    }

    /// The lines of the menu of `record`: a locked line says why, nothing is left out because it is locked.
    pub(super) fn lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.menu_actions()
            .into_iter()
            .map(|a| {
                let asks = if a.confirm {
                    Asks::Confirm { danger: false }
                } else if !self.records.command_params(&a.command).is_empty() {
                    Asks::Fields
                } else if self.records.can_revert(&a.command) {
                    // no question, no parameters, and the module can take it back: it runs at once and the window offers "Undo"
                    Asks::Undoable
                } else {
                    Asks::None
                };
                let word = if a.label.is_empty() {
                    &a.command
                } else {
                    &a.label
                };
                let line = MenuLine::plain(a.command.clone()).asking(asks);
                let line = MenuLine {
                    label: word.clone(),
                    ..line
                };
                match self.may_gesture(Gesture::menu_entry(&a.command), record) {
                    Ok(()) => line,
                    Err(why) => line.locked(why),
                }
            })
            .collect()
    }

    /// What the gesture asks first: `None` = it runs at once. Needs exactly ONE action (a question belongs to one command).
    pub(super) fn question(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        let actions = self.actions_of(gesture)?;
        let [action] = actions[..] else {
            return Err(WriteRefused::ambiguous(gesture.trigger));
        };
        self.may_gesture(gesture, record)?;
        let items: Vec<AskItem> = self
            .records
            .command_params(&action.command)
            .into_iter()
            .map(|p| {
                let mut field = AskField::new(&p.name, AskKind::Text, &p.name);
                field.required = p.required;
                field.values = record
                    .map(|r| self.records.prefill(&self.form, r, &p.name))
                    .unwrap_or_default()
                    .into_iter()
                    .map(WriteValue::Text)
                    .collect();
                AskItem::Field(field)
            })
            .collect();
        let word = if action.label.is_empty() {
            &action.command
        } else {
            &action.label
        };
        let confirm = action.confirm.then(|| ConfirmAsk {
            message: word.clone(),
            danger: false,
        });
        if items.is_empty() && confirm.is_none() {
            return Ok(None);
        }
        Ok(Some(CommandAsk {
            title: word.clone(),
            items,
            confirm,
        }))
    }
}

/// The refusal of a submit as the dialog wants it: the reason is the code; the field only when the refusal names one (the gate names
/// `field` when a required parameter is empty, a module that refuses says nothing of fields yet).
#[must_use]
pub fn ask_refused(why: &WriteRefused) -> AskRefused {
    AskRefused {
        field: why
            .params
            .iter()
            .find(|(k, _)| k == "field")
            .map(|(_, v)| v.clone()),
        reason: why.code.clone(),
    }
}
