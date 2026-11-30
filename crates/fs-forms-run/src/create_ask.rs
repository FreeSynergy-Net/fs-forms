//! The action of the empty state ("Create new"): the description binds `activate` at the place `empty` to the command that makes a
//! record (`[[action]] trigger = "activate"`, `at` = the place). The button shows only when the records say the person may (the `may`
//! of the page); a click asks for the ONE line that names the record (the field the module maps to the naming channel of the form,
//! [`crate::Records::naming_field`]) in an `input-dialog`, and the gesture goes through the gate with that line; a refusal keeps the
//! dialog open and says its code. The words are the messages of the description under the key of the command with its dots as dashes, made into
//! `ActionView::label` and `hint` when the view is built (`person-profile-create` = the button and the title, `person-profile-create-placeholder`
//! = the hint of the field: a message key is kebab case); nothing here knows a command or a program.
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
use crate::view::ActionView;
use crate::write_gate::WriteGate;

/// The open question to the reader and the area that draws it (one per page).
#[derive(Default)]
pub(crate) struct AskLine {
    dialog: Mutex<Option<InputDialog>>,
    /// The code the open dialog says (the last refusal), none when it is asked for the first time.
    said: Mutex<Option<String>>,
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

    /// The code the open dialog says.
    #[cfg(test)]
    pub fn said(&self) -> Option<String> {
        self.said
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

/// The question: one line for the gesture; what was typed is given to the gate, a refusal keeps the dialog open (with the line and
/// the code), an acceptance closes it.
#[derive(Clone)]
pub(crate) struct Question {
    pub ask: Arc<AskLine>,
    pub gate: Arc<WriteGate>,
    pub labels: Labels,
    pub action: ActionView,
    /// The field of the module the line is written to.
    pub field: String,
}

impl Question {
    /// Opens the dialog with `initial` in the field; `said` is the code of the last refusal.
    pub fn open(&self, initial: &str, said: Option<&str>) {
        let (me, left) = (self.clone(), self.ask.clone());
        let a = &self.action;
        let mut dialog = InputDialog::new(&self.labels, &a.label, &a.hint)
            .id("create")
            .initial(initial);
        if let Some(why) = said {
            dialog = dialog.message(why);
        }
        *self.ask.said.lock().unwrap_or_else(PoisonError::into_inner) = said.map(str::to_owned);
        let dialog = dialog
            .on_input(move |line| me.submit(line))
            .on_cancel(move || left.set(None));
        self.ask.set(Some(dialog));
    }

    /// The reader confirmed `line`: the gesture goes through the gate once.
    pub fn submit(&self, line: &str) {
        let args = [WriteArg::text(&self.field, line)];
        match self.gate.fire(Gesture::new("activate"), None, &args) {
            Ok(_) => self.ask.set(None),
            Err(why) => self.open(line, Some(&crate::write_gate::ask_refused(&why).reason)),
        }
    }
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
    if gate.may_fire(Gesture::new("activate"), None).is_err() {
        return plain;
    }
    // the person may, but the module maps no field that names a record: said on the page, never a button that silently is not there
    let Some(field) = ctx.records.naming_field(&form) else {
        return plain.text(&format!("host-notice-create-no-name-field form={form}"));
    };
    let label = action.label.clone();
    let question = Question {
        ask: ask.clone(),
        gate,
        labels: Labels::for_locale(&ctx.locale),
        action: action.clone(),
        field,
    };
    plain.action(&label, move || question.open("", None))
}
