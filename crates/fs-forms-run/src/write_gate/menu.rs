//! The menu of a record and the question before a command, as the gate answers them (`FormWrite::menu_lines`, `ask_of`): the lines are
//! the `[[action]]`s of the place with the trigger `menu` (one per command, in the order of the description), each with its word, a lock
//! with its reason (drawn locked, never hidden) and what choosing it asks first; the question is the dialog of the ONE action the
//! gesture names. EVERYTHING the dialog says comes from the declaration of the command (`commands.json`, read by the contract's own
//! reader): the title (`label`, which the description may override with its own message), the fields (the parameters in the order of
//! `order`), each with its art (an unknown art is a text), limits (`min`/`max`), choices, the source of its options (`source`), hint, default, repeats and its group (parameters
//! with the same group word are one titled group, in order of first appearance); filled from the record when one is edited (the row has
//! precedence over the default). A relation of the form may change a field (`field_rules.rs`: whole days). What destroys data (`access = delete`) asks first and is marked `danger`, unless the module can take it
//! back (`revert`): then it runs at once and the window offers "Undo". The description only chooses WHICH command and may add a question
//! (`confirm`); it invents no field. The words are word ids: `say` makes them sentences.
//!
//! Pattern: Builder (the question is built from the module's declaration and the action) over Value Objects (`MenuLine`, `CommandAsk`).

use fs_components_core::ask::{
    AskField, AskGroup, AskItem, AskKind, AskRefused, CommandAsk, ConfirmAsk,
};
use fs_components_core::form_write::{Gesture, WriteRefused, WriteValue, trigger};
use fs_components_core::menu::{Asks, MenuLine};
use fs_interfaces::forms::Art;

use super::WriteGate;
use super::choices_of::{ChoicesOf, Declared};
use crate::choice_records::bound_to;
use crate::command_params::{Access, DeclaredCommand, Param, ParamKind};
use crate::view::ActionView;
use crate::word_key::word_key;

/// The kind of field a parameter is drawn as: the declared art (a time is a day and a time; a reference, whose kind of record is not
/// declared, and every word the host does not know are a text), or a choice when the module lists answers.
fn kind_of(p: &Param, say: &dyn Fn(&str) -> String) -> AskKind {
    let options = || -> Vec<(String, String)> {
        p.choices
            .iter()
            .map(|c| (c.value.clone(), say(&c.label)))
            .collect()
    };
    if is_colour(p) {
        return AskKind::Color { palette: options() };
    }
    if !p.choices.is_empty() {
        return AskKind::Choice { options: options() };
    }
    match &p.kind {
        Some(ParamKind::Art(Art::Number)) => AskKind::Number,
        Some(ParamKind::Art(Art::Flag)) => AskKind::Flag,
        Some(ParamKind::Art(Art::Time)) => AskKind::DateTime,
        // Words outside the art list that a module may write in `"type"`; title, location and every unknown word stay a text.
        Some(ParamKind::Other(word)) => match word.as_str() {
            "date" => AskKind::Date,
            "time-of-day" => AskKind::Time,
            "multiline" => AskKind::Multiline,
            "bool" => AskKind::Flag,
            _ => AskKind::Text,
        },
        _ => AskKind::Text,
    }
}

/// A colour parameter: it is named `color` (RFC 8984 `color`; no choices = the default palette of the dialog), or its art is the word
/// `color`, or every choice it lists is a colour (a palette name `color-0`..`color-6` of the theme, or a CSS hex colour).
fn is_colour(p: &Param) -> bool {
    let colourish = |v: &str| {
        v.starts_with('#')
            || v.strip_prefix("color-")
                .is_some_and(|n| n.parse::<u8>().is_ok())
    };
    p.name == "color"
        || matches!(&p.kind, Some(ParamKind::Other(w)) if w == "color")
        || (!p.choices.is_empty() && p.choices.iter().all(|c| colourish(&c.value)))
}

impl WriteGate {
    fn say_of(&self, id: &str) -> String {
        self.say.say(id)
    }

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

    /// The word of the action: the message of the description when it has one, else the title the module declares, else the command.
    fn word_of(&self, a: &ActionView, decl: Option<&DeclaredCommand>) -> String {
        let given = !a.label.is_empty() && a.label != word_key(&a.command);
        if given {
            return a.label.clone();
        }
        decl.and_then(|d| d.label.as_deref())
            .map_or_else(|| a.command.clone(), |id| self.say_of(id))
    }

    /// Whether the command asks the reader before it runs: the description says so (`confirm`), or the command destroys data and the
    /// module cannot take it back.
    pub(super) fn asks_first(&self, a: &ActionView) -> bool {
        a.confirm
            || self
                .records
                .command_decl(self.source, &a.command)
                .is_some_and(|d| d.access == Some(Access::Delete) && d.revert.is_none())
    }

    /// The lines of the menu of `record`: a locked line says why, nothing is left out because it is locked.
    pub(super) fn lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.menu_actions()
            .into_iter()
            .map(|a| {
                let decl = self.records.command_decl(self.source, &a.command);
                let danger = decl
                    .as_ref()
                    .is_some_and(|d| d.access == Some(Access::Delete));
                let asks = if !self.asked_params(&a.command, record).is_empty() {
                    Asks::Fields
                } else if self.asks_first(a) {
                    Asks::Confirm { danger }
                } else if decl.as_ref().is_some_and(|d| d.revert.is_some()) {
                    // no question, no parameters, and the module can take it back: it runs at once and the window offers "Undo"
                    Asks::Undoable
                } else {
                    Asks::None
                };
                let line = MenuLine {
                    label: self.word_of(a, decl.as_ref()),
                    ..MenuLine::plain(a.command.clone()).asking(asks)
                };
                match self.may_gesture(Gesture::menu_entry(&a.command), record) {
                    Ok(()) => line,
                    Err(why) => line.locked(why),
                }
            })
            .collect()
    }

    /// The field of a parameter: its art, word, hint, limits and repeats from the declaration; its values from the row when there is a
    /// value there, else the default.
    fn field_of(&self, p: &Param, record: Option<&str>) -> AskField {
        let say = |id: &str| self.say_of(id);
        // the word of the field: the label the module declares (`"label"`, a word id), else the name of the parameter
        let label = p.label.as_deref().map_or_else(|| p.name.clone(), say);
        let mut field = AskField::new(&p.name, kind_of(p, &say), &label);
        field.required = p.required;
        field.repeats = p.repeats;
        field.context = crate::command_params::context_of(p);
        // the options the module names a source for (`source` of the parameter): the dialog turns the field into a choice while it answers
        field.source = ChoicesOf::of(&Declared, p).map(|s| bound_to(self.source, s));
        field.min = p.min;
        field.max = p.max;
        field.hint = p.hint.as_deref().map(say);
        field.default = p.default.iter().cloned().map(WriteValue::Text).collect();
        let row: Vec<WriteValue> = record
            .map(|r| self.records.prefill(self.at(), r, &p.name))
            .unwrap_or_default()
            .into_iter()
            .map(WriteValue::Text)
            .collect();
        field.values = if row.is_empty() {
            field.default.clone()
        } else {
            row
        };
        field
    }

    /// The items of the dialog: the parameters in the order of `order` (those without one keep their place), the ones with the same group
    /// word in one titled group at the place of the first of them.
    fn items_of(&self, params: &[Param], record: Option<&str>) -> Vec<AskItem> {
        let mut sorted: Vec<&Param> = params.iter().collect();
        sorted.sort_by(|a, b| {
            a.order
                .partial_cmp(&b.order)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut items: Vec<AskItem> = Vec::new();
        let mut groups: Vec<(String, usize)> = Vec::new();
        let mut fields: Vec<AskField> = sorted.iter().map(|p| self.field_of(p, record)).collect();
        let on = |flag: &str| self.flag_on(flag, params, record);
        for rule in self.field_rules() {
            rule.apply(&mut fields, &on);
        }
        for (p, asked) in sorted.into_iter().zip(fields) {
            let field = AskItem::Field(asked);
            let Some(word) = &p.group else {
                items.push(field);
                continue;
            };
            if let Some((_, at)) = groups.iter().find(|(w, _)| w == word) {
                if let AskItem::Group(g) = &mut items[*at] {
                    g.items.push(field);
                }
            } else {
                groups.push((word.clone(), items.len()));
                items.push(AskItem::Group(AskGroup {
                    title: self.say_of(word),
                    items: vec![field],
                    ..AskGroup::default()
                }));
            }
        }
        items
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
        let decl = self.records.command_decl(self.source, &action.command);
        let items = self.items_of(&self.asked_params(&action.command, record), record);
        let word = self.word_of(action, decl.as_ref());
        let confirm = self.asks_first(action).then(|| ConfirmAsk {
            message: self
                .question_text(decl.as_ref(), record)
                .unwrap_or_else(|| word.clone()),
            danger: decl
                .as_ref()
                .is_some_and(|d| d.access == Some(Access::Delete)),
        });
        if items.is_empty() && confirm.is_none() {
            return Ok(None);
        }
        Ok(Some(CommandAsk {
            title: word,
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
