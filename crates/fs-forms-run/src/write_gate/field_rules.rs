//! What the relations of a form say about the fields of a dialog. The catalog of forms declares how channels belong together
//! (`= interval start end all-day` of `bars-in-time@1.1.0`: with the flag set, start and end are `full-date`), the module says
//! which of its fields fill these channels (`map`), and a parameter of that name writes that field. No form, channel or field
//! name is known here.
//!
//! A dialog that also asks the flag follows it while it is open (`AskField::date_while`, the component switches the field). Where
//! nothing can switch (the flag is not asked, or the field is one the component leaves alone) the answer is the one at the time of
//! asking (the value of the record, else the default of the flag).
//!
//! Pattern: Strategy (one [`FieldRule`] per relation that says something about a field; a new one is a new object).

use fs_components_core::ask::{AskField, AskKind};
use fs_interfaces::forms::Relation;

use super::WriteGate;
use crate::command_params::Param;
use crate::form_data::FormData;
use crate::write::{definition, field_of};

/// Strategy: what one relation of the form changes on the fields of the dialog.
pub(super) trait FieldRule {
    /// Changes the `fields` the relation says something about; `on` answers whether the module field of a flag is set.
    fn apply(&self, fields: &mut [AskField], on: &dyn Fn(&str) -> bool);
}

/// An interval whose flag says "whole days": its ends are then a day without a time.
struct WholeDays {
    ends: Vec<String>,
    flag: String,
}

impl FieldRule for WholeDays {
    fn apply(&self, fields: &mut [AskField], on: &dyn Fn(&str) -> bool) {
        let switch = fields
            .iter()
            .any(|f| f.name == self.flag && f.kind == AskKind::Flag && !f.repeats);
        for end in fields
            .iter_mut()
            .filter(|f| f.kind == AskKind::DateTime && self.ends.contains(&f.name))
        {
            if switch && !end.repeats && end.locked.is_none() {
                end.date_while = Some(self.flag.clone());
            } else if on(&self.flag) {
                end.kind = AskKind::Date;
            }
        }
    }
}

/// The rule of one relation, by the fields the module maps to its channels; `None` = it says nothing about a field.
fn rule_of(data: &FormData, relation: &Relation) -> Option<Box<dyn FieldRule>> {
    // the one place that tells the relations of the contract apart
    let Relation::Interval {
        start,
        end,
        all_day: Some(flag),
    } = relation
    else {
        return None;
    };
    let field = |channel: &str| field_of(data, channel).map(str::to_owned);
    Some(Box::new(WholeDays {
        ends: [start, end].into_iter().filter_map(|c| field(c)).collect(),
        flag: field(flag)?,
    }))
}

impl WriteGate {
    /// The rules of the form of this gate; none when the records know no declaration of it.
    pub(super) fn field_rules(&self) -> Vec<Box<dyn FieldRule>> {
        let forms = self.records.forms();
        let Some(data) = FormData::at(&forms, self.at()) else {
            return Vec::new();
        };
        definition(data)
            .into_iter()
            .flat_map(|f| &f.relations)
            .filter_map(|r| rule_of(data, r))
            .collect()
    }

    /// Whether the flag in the module field `flag` is set: as the record has it, else as the parameter of that name starts.
    pub(super) fn flag_on(&self, flag: &str, params: &[Param], record: Option<&str>) -> bool {
        let mut values = record
            .map(|r| self.records.prefill(self.at(), r, flag))
            .unwrap_or_default();
        if values.is_empty() {
            values = params
                .iter()
                .filter(|p| p.name == flag)
                .flat_map(|p| p.default.clone())
                .collect();
        }
        values.first().is_some_and(|v| v == "true")
    }
}
