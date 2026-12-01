//! The action of the empty state ("Create new"): the description binds `activate` at the place `empty` to the command that makes a
//! record (`[[action]] trigger = "activate"`, `at` = the place). The button shows only when the records say the person may (the `may`
//! of the page); a click asks for the ONE line that names the record (the field the module maps to the naming channel of the form,
//! [`crate::Records::naming_field`]) through the overlays of the window (the dialog of every command with fields), and the gesture
//! goes through the gate with that line; a refusal keeps the dialog open and says its reason at the field. The words are the messages of the description under the key of the command with its dots as dashes, made into
//! `ActionView::label` and `hint` when the view is built (`person-profile-create` = the button and the title, `person-profile-create-placeholder`
//! = the hint of the field: a message key is kebab case); nothing here knows a command or a program.
//!
//! Pattern: Command over Mediator (the question is an `AskRequest` to the window's overlays, the gate carries the answer out).

use std::sync::Arc;

use fs_components_core::ask::{AskField, AskItem, AskKind, AskRefused, CommandAsk};
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg};
use fs_components_core::overlays::{AskRequest, Overlays};
use fs_components_core::page_scope::PageScope;
use fs_components_widgets::states::EmptyState;

use crate::draw::Ctx;
use crate::parts::Part;
use crate::view::ActionView;
use crate::write_gate::WriteGate;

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
        say: ctx.say.clone(),
    }
}

/// The question: one line for the gesture, asked through the overlays of the window (the same dialog every command with fields uses:
/// `AskRequest`). What was typed goes to the gate; a refusal comes back as `AskRefused` and the dialog stays open at the field with the
/// reason, an acceptance closes it. There is no dialog of the host's own.
#[derive(Clone)]
pub(crate) struct Question {
    pub overlays: Arc<dyn Overlays>,
    pub gate: Arc<WriteGate>,
    pub action: ActionView,
    /// The field of the module the line is written to.
    pub field: String,
    /// The id of the element that asks (the focus goes back there).
    pub origin: String,
    /// What the reader chose on the page: fills the `context-bound` parameters of the dialog (and hides them).
    pub scope: Arc<dyn PageScope>,
}

impl Question {
    /// What the dialog asks: the dialog of the command as the module declares it (fields, groups, hints, limits: `ask_of`), or, when the
    /// module declares no parameters, ONE required text field named as the module names the naming channel of the form.
    pub fn ask(&self) -> CommandAsk {
        if let Ok(Some(mut declared)) = self.gate.ask_of(Gesture::new("activate"), None)
            && !declared.items.is_empty()
        {
            declared.bind_scope(&*self.scope);
            return declared;
        }
        let a = &self.action;
        let mut field = AskField::new(&self.field, AskKind::Text, &a.hint);
        field.required = true;
        CommandAsk {
            title: a.label.clone(),
            items: vec![AskItem::Field(field)],
            confirm: None,
        }
    }

    /// Opens the dialog.
    pub fn open(&self) {
        let (me, ask) = (self.clone(), self.ask());
        self.overlays.ask(AskRequest {
            origin: self.origin.clone(),
            ask,
            on_submit: Arc::new(move |args| me.submit(&args)),
            on_cancel: Arc::new(|| {}),
        });
    }

    /// The reader confirmed `args`: the gesture goes through the gate once; the refusal is the dialog's, with the field when it has one.
    pub fn submit(&self, args: &[WriteArg]) -> Result<(), AskRefused> {
        self.gate
            .fire(Gesture::new("activate").answered(), None, args)
            .map(|_| ())
            .map_err(|why| crate::write_gate::ask_refused(&why))
    }
}

/// The empty state of `place`: with the button when the description binds `activate` here and the records allow it, else the sentence only.
pub(crate) fn empty_state(ctx: &Ctx, parts: &[Part], elem: &str, sentence: &str) -> EmptyState {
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
    // the module declares the fields of the command (a dialog with groups), or the form has a naming channel (one line); with neither,
    // the person may but nothing can be asked: said on the page, never a button that silently is not there
    let declared =
        matches!(gate.ask_of(Gesture::new("activate"), None), Ok(Some(a)) if !a.items.is_empty());
    let field = ctx.records.naming_field(&form).unwrap_or_default();
    if !declared && field.is_empty() {
        return plain.text(&format!("host-notice-create-no-name-field form={form}"));
    }
    let label = action.label.clone();
    let question = Question {
        overlays: ctx.overlays.clone(),
        gate,
        action: action.clone(),
        field,
        origin: format!("{elem}-action"),
        scope: ctx.scope.clone(),
    };
    plain.action(&label, move || question.open())
}
