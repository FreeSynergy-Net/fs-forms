//! The action of the empty state ("Create new"): the description binds `activate` at the place `empty` to the command that makes a
//! record (`[[action]] trigger = "activate"`, `at` = the place). The button shows only when the records say the person may (the `may`
//! of the page); a click asks for the ONE line that names the record (the field the module maps to the naming channel of the form,
//! [`crate::Records::naming_field`]) in an `input-dialog`, and the gesture goes through the gate with that line; a refusal keeps the
//! dialog open and says its code. The words are the messages of the description under the key of the command with its dots as dashes
//! (`person-profile-create` = the button and the title, `person-profile-create-placeholder` = the hint of the field: a message key is
//! kebab case); nothing here knows a command or a program.
//!
//! Pattern: Command over Observer (the dialog is the question, the gate carries it out; a refresh draws the question).

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};
use fs_components_core::live::Live;
use fs_components_widgets::dialogs::{InputDialog, Labels};
use fs_components_widgets::states::EmptyState;
use fs_components_words::Localized;

use crate::draw::Ctx;
use crate::parts::Part;
use crate::write_gate::WriteGate;

/// The open question to the reader and the area that draws it (one per page).
#[derive(Default)]
pub(crate) struct AskLine {
    dialog: Mutex<Option<InputDialog>>,
    pub live: Live,
}

impl AskLine {
    /// The dialog that is open now.
    pub fn current(&self) -> Option<InputDialog> {
        self.dialog
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, dialog: Option<InputDialog>) {
        *self.dialog.lock().unwrap_or_else(PoisonError::into_inner) = dialog;
        self.live.refresh_now();
    }
}

/// The form the page draws records of: the first form of a records block of the page that the records offer.
fn form_of(ctx: &Ctx, parts: &[Part]) -> Option<String> {
    let offered = ctx.records.forms();
    parts.iter().find_map(|p| match p {
        Part::Block { block, .. } => crate::blocks::forms_of(block)
            .iter()
            .map(|f| f.name().to_owned())
            .find(|n| offered.iter().any(|d| d.declared.form.name == *n)),
        _ => None,
    })
}

/// The gate of the place `elem` of the empty state.
fn gate_of(ctx: &Ctx, form: String, elem: &str) -> WriteGate {
    WriteGate {
        records: ctx.records.clone(),
        actions: ctx.actions.clone(),
        form,
        block: "empty-state".to_owned(),
        place: elem.to_owned(),
        after: ctx.after_write.clone(),
    }
}

/// The message key of a command: its dots are dashes (a key is kebab case).
fn key_of(command: &str) -> String {
    command.replace('.', "-")
}

/// The question: one line, the gesture on confirm; a refusal reopens the dialog with what was typed and the code.
fn open(
    ask: &Arc<AskLine>,
    gate: &Arc<WriteGate>,
    ctx: &Ctx,
    command: &str,
    field: &str,
    said: Option<&str>,
) {
    let (labels, say) = (Labels::for_locale(&ctx.locale), ctx.say.clone());
    let key = key_of(command);
    let (title, hint) = (say.say(&key), say.say(&format!("{key}-placeholder")));
    let (me, gate, field, command) = (
        ask.clone(),
        gate.clone(),
        field.to_owned(),
        command.to_owned(),
    );
    let (done, left, ctx2) = (ask.clone(), ask.clone(), ctx.clone());
    let mut dialog = InputDialog::new(&labels, &title, &hint).id("create");
    if let Some(why) = said {
        dialog = dialog.message(why);
    }
    let dialog = dialog
        .on_input(move |line| {
            match gate.fire(
                Gesture::new("activate"),
                None,
                &[WriteArg::text(&field, line)],
            ) {
                Ok(_) => done.set(None),
                Err(why) => open(&me, &gate, &ctx2, &command, &field, Some(&why.code)),
            }
        })
        .on_cancel(move || left.set(None));
    ask.set(Some(dialog));
}

/// The empty state of `place`: with the button when the description binds `activate` here and the records allow it, else the sentence only.
pub(crate) fn empty_state(
    ctx: &Ctx,
    parts: &[Part],
    ask: &Arc<AskLine>,
    elem: &str,
    sentence: &str,
) -> EmptyState {
    let plain = EmptyState::new(sentence);
    let Some(action) = ctx
        .actions
        .iter()
        .find(|a| a.trigger == "activate" && a.at.as_deref() == Some(elem))
    else {
        return plain;
    };
    let Some(form) = form_of(ctx, parts) else {
        return plain;
    };
    let gate = Arc::new(gate_of(ctx, form.clone(), elem));
    // shown only when the module says the person may; what is not said is not offered
    let (Ok(()), Some(field)) = (
        gate.may_fire(Gesture::new("activate"), None),
        ctx.records.naming_field(&form),
    ) else {
        return plain;
    };
    let (ask, ctx, command) = (ask.clone(), ctx.clone(), action.command.clone());
    let label = ctx.say.say(&key_of(&command));
    plain.action(&label, move || {
        open(&ask, &gate, &ctx, &command, &field, None);
    })
}
