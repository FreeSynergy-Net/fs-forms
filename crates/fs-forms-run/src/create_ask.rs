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
use fs_components_widgets::states::EmptyState;

use crate::draw::Ctx;
use crate::form_at::{FormAt, SourceId};
use crate::parts::Part;
use crate::view::{ActionView, PlaceText};
use crate::word_key::word_key;
use crate::write_gate::WriteGate;

/// The form the page draws records of: the first form of a records block of the page that the records offer.
fn form_of(ctx: &Ctx, parts: &[Part]) -> Option<String> {
    let offered = ctx.records.forms();
    parts.iter().flat_map(Part::walk).find_map(|p| match p {
        Part::Block { block, .. } => crate::blocks::forms_of(block)
            .iter()
            .map(|f| f.name().to_owned())
            .find(|n| offered.iter().any(|d| d.declared.form.name == *n)),
        _ => None,
    })
}

/// The gate of the place `elem` of the empty state for ONE of its actions (a gate asks for exactly one action per gesture).
fn gate_of(ctx: &Ctx, form: String, elem: &str, action: &ActionView) -> WriteGate {
    WriteGate {
        records: ctx.records.clone(),
        actions: Arc::new(vec![action.clone()]),
        form,
        source: action.source,
        block: "empty-state".to_owned(),
        place: elem.to_owned(),
        after: ctx.after_write.clone(),
        say: ctx.say.clone(),
    }
}

/// The gate of ONE action of the empty state: of the form the page draws, or, when the module says that form may not make this record,
/// of the form the module lets the command run on. A command of the module belongs to the form of ITS records, not of the form the
/// page draws (`board.create` is a command of the boards, while the page draws tasks), so only the forms the SOURCE of the action
/// serves are asked, and the call is made on that form. `None` = no form of that source says it.
fn gate_for(ctx: &Ctx, form: &str, elem: &str, action: &ActionView) -> Option<WriteGate> {
    let may = |name: &str| {
        let gate = gate_of(ctx, name.to_owned(), elem, action);
        gate.may_fire(Gesture::new("activate"), None)
            .is_ok()
            .then_some(gate)
    };
    may(form).or_else(|| {
        ctx.records
            .forms()
            .iter()
            .map(|f| f.declared.form.name.as_str())
            .filter(|n| *n != form)
            .find_map(may)
    })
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
    pub scope: crate::made::Scope,
    /// The record the command works on (a line of a selection: the one chosen on the page); `None` = a command of the page (create).
    pub record: Option<String>,
    /// The selection the line works on, told of an accepted call on `record`; `None` = a command of the page.
    pub selection: Option<crate::selection::Selection>,
}

impl Question {
    /// What the dialog asks: the dialog of the command as the module declares it (fields, groups, hints, limits: `ask_of`), or, when the
    /// module declares no parameters and asks no question, ONE required text field named as the module names the naming channel of the
    /// form. A command without parameters that asks first (`board.delete`) is the question only: no field, so the call carries no args.
    pub fn ask(&self) -> CommandAsk {
        if let Ok(Some(mut declared)) = self
            .gate
            .ask_of(Gesture::new("activate"), self.record.as_deref())
            && (!declared.items.is_empty() || declared.confirm.is_some())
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
    /// A record the call made is told to the page, which chooses it where a `select` offers it.
    pub fn submit(&self, args: &[WriteArg]) -> Result<(), AskRefused> {
        self.gate
            .fire(
                Gesture::new("activate").answered(),
                self.record.as_deref(),
                args,
            )
            .map(|done| {
                if let Some(record) = &done.record {
                    self.scope.made(record);
                }
                if let (Some(selection), Some(record)) = (&self.selection, &self.record) {
                    selection.written(&*self.gate.records, &*self.scope, record);
                }
            })
            .map_err(|why| crate::write_gate::ask_refused(&why))
    }
}

/// The scope an action needs before it is offered: the `context` its command declares at a parameter (`task.create` names the board it
/// belongs to: `"context": "boards"`), so "New task" stands beside "New board" only while a board is chosen. A command without a
/// `context` parameter is always offered. Nothing here knows a command; the module says it.
pub(crate) fn needs_of(ctx: &Ctx, source: SourceId, command: &str) -> Option<String> {
    ctx.records
        .command_decl(source, command)?
        .params
        .iter()
        .find_map(crate::command_params::context_of)
}

/// One button of the empty state: what the host decided for one action bound to `activate` here.
pub(crate) struct Offer {
    /// The kebab-case name of the command (the part of the id of its button).
    pub name: String,
    pub label: String,
    /// The scope that must have a choice before the button is offered (see [`needs_of`]); `None` = always.
    pub needs: Option<String>,
    pub question: Question,
    /// The module allows the person to make a record, but the form has no way to ask for it: the notice instead of a silent absence.
    pub unaskable: bool,
    /// The form the gate calls on (see [`gate_for`]): the notice names this one.
    pub form: String,
}

/// The actions bound to `activate` at `elem` that the records allow, in the order of the description.
pub(crate) fn offers(ctx: &Ctx, form: &str, elem: &str) -> Vec<Offer> {
    let mut out: Vec<Offer> = Vec::new();
    for action in ctx
        .actions
        .iter()
        .filter(|a| a.trigger == "activate" && a.at.as_deref() == Some(elem))
    {
        // shown only when the module says the person may; what is not said is not offered
        let Some(gate) = gate_for(ctx, form, elem, action) else {
            continue;
        };
        // everything below comes from the form the gate chose (the call goes there), not from the form the page draws
        let gate_form = gate.form.clone();
        let field = ctx
            .records
            .naming_field(FormAt::unsaid(&gate_form))
            .unwrap_or_default();
        let gate = Arc::new(gate);
        // the module declares the fields of the command (a dialog with groups), or the form has a naming channel (one line); with
        // neither, the person may but nothing can be asked
        let declared = matches!(gate.ask_of(Gesture::new("activate"), None), Ok(Some(a)) if !a.items.is_empty());
        let name = word_key(&action.command);
        let origin = if out.is_empty() {
            format!("{elem}-action")
        } else {
            format!("{elem}-action-{name}")
        };
        out.push(Offer {
            needs: needs_of(ctx, action.source, &action.command),
            label: action.label.clone(),
            form: gate_form,
            unaskable: !declared && field.is_empty(),
            question: Question {
                overlays: ctx.overlays.clone(),
                gate,
                action: action.clone(),
                field: field.clone(),
                origin,
                scope: ctx.scope.clone(),
                record: None,
                selection: None,
            },
            name,
        });
    }
    out
}

/// The empty state of `place`: its title and the text of the placement, and one button per offer (the first is the main one), each only
/// while the page scope has a choice for what it `needs`. The notice of an offer that cannot ask takes the place of the text.
pub(crate) fn empty_state(
    ctx: &Ctx,
    parts: &[Part],
    elem: &str,
    (title, text): (&str, Option<&PlaceText>),
) -> EmptyState {
    let mut plain = EmptyState::new(title).scope(ctx.scope.clone());
    if let Some(text) = text {
        plain = text.below(plain);
    }
    let Some(form) = form_of(ctx, parts) else {
        return plain;
    };
    let mut state = plain;
    for offer in offers(ctx, &form, elem) {
        if offer.unaskable {
            // said on the page, never a button that silently is not there; the other actions still stand beside the notice
            state = state.text(&format!(
                "host-notice-create-no-name-field form={}",
                offer.form
            ));
            continue;
        }
        let (needs, question) = (offer.needs, offer.question);
        state = state.named_action(&offer.name, &offer.label, needs.as_deref(), move || {
            question.open();
        });
    }
    state
}

#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wired_tests;
