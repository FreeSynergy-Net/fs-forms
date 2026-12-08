//! The reference values of a form are told their names before a block draws: every value of a reference field gets the look the
//! owner of its target type allows (`Referent`); the id stays the key of the value and is never drawn. Only the copy of the input a
//! window draws is told, with THAT window's names port: nothing is written into `FormData` or the hub.
//!
//! Pattern: Decorator - over the input of one window, after the hub, before the component reads it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use fs_components_core::form_read::{FieldValue, FormInput, Heads};
use fs_components_core::referent::Referent;
use fs_forms_bind::Basic;
use fs_interfaces::module::{RecordId, TargetType};

use crate::feed::Feed;
use crate::form_at::SourceId;
use crate::form_data::FormData;
use crate::names::{Names, Referred};
use crate::records::Records;

/// The reference fields of one form, each with the type it refers to (`None` = the module does not say).
#[derive(Default)]
pub(crate) struct ReferenceFields {
    targets: BTreeMap<String, Option<TargetType>>,
    /// The fields of each channel, in the order of the module.
    map: Vec<(String, Vec<String>)>,
}

/// The ids to ask for, per target type: ONE question per type.
type Wanted = BTreeMap<String, (TargetType, BTreeSet<String>)>;
/// What was answered, per target type and id.
type Answers = HashMap<(String, String), Referent>;

impl ReferenceFields {
    /// What `data` declares as a reference (the binding or the type description), with the targets of the type description.
    pub(crate) fn of(data: &FormData) -> Self {
        let bound = data
            .declared
            .fields
            .iter()
            .filter(|(_, basic)| *basic == Basic::Reference)
            .map(|(name, _)| name.as_str());
        let described = data.reference_fields().map(|f| f.name.as_str());
        Self {
            targets: bound
                .chain(described)
                .map(|name| (name.to_owned(), data.target_of(name)))
                .collect(),
            map: data.declared.map.clone(),
        }
    }

    /// The reference fields of the records the placement of `block` fed by `source` is given (the data `lanes::placed_at` picks).
    pub(crate) fn placed(
        records: &dyn Records,
        (block, source): (&str, SourceId),
        feeds: &[Feed],
    ) -> Self {
        let forms = crate::blocks::forms_of(block);
        let Some(form) = forms.first() else {
            return Self::default();
        };
        let (source, data_type) = crate::lanes::feed_of(feeds, block, source)
            .map_or((source.number(), ""), |f| (f.source, f.data_type.as_str()));
        crate::lanes::pick(&records.forms(), form.name(), source, data_type)
            .map_or_else(Self::default, Self::of)
    }

    /// Tells every reference value of `input` its look; with `lanes` (the channel the lanes follow) the heads too. Never waits:
    /// what is not there yet looks `Waiting`, and the next drawing asks again.
    pub(crate) fn tell(&self, input: &mut FormInput, lanes: Option<&str>, port: &dyn Names) {
        if self.targets.is_empty() {
            return;
        }
        let heads_to = lanes.and_then(|channel| self.grouped_by(channel));
        let mut wanted = Wanted::new();
        for value in values_of(input) {
            if let Some(Some(to)) = self.targets.get(&value.path) {
                want(&mut wanted, to, value.key());
            }
        }
        if let (Some(Some(to)), Some(Heads::Rows(heads))) = (heads_to, &input.heads) {
            for head in heads {
                want(&mut wanted, to, &head.key);
            }
        }
        let answers = ask(&wanted, port);
        for value in values_of(input) {
            if let Some(to) = self.targets.get(&value.path)
                && !value.key().is_empty()
            {
                value.refers = Some(look_of(&answers, to.as_ref(), value.key()));
            }
        }
        if let (Some(to), Some(Heads::Rows(heads))) = (heads_to, &mut input.heads) {
            for head in heads.iter_mut().filter(|h| !h.key.is_empty()) {
                head.refers = Some(look_of(&answers, to.as_ref(), &head.key));
            }
        }
    }

    /// The target of the lanes grouped by `channel`: `None` = its fields are no references.
    fn grouped_by(&self, channel: &str) -> Option<&Option<TargetType>> {
        let (_, fields) = self.map.iter().find(|(c, _)| c == channel)?;
        fields.iter().find_map(|f| self.targets.get(f))
    }
}

/// Every value of every row of `input`.
fn values_of(input: &mut FormInput) -> impl Iterator<Item = &mut FieldValue> {
    input
        .rows
        .iter_mut()
        .flat_map(|r| &mut r.values)
        .flat_map(|(_, values)| values)
}

fn want(wanted: &mut Wanted, to: &TargetType, id: &str) {
    if RecordId::parse(id).is_some() {
        wanted
            .entry(to.as_str().to_owned())
            .or_insert_with(|| (to.clone(), BTreeSet::new()))
            .1
            .insert(id.to_owned());
    }
}

/// One question per type. An id the port left unanswered looks unreachable, never plain.
fn ask(wanted: &Wanted, port: &dyn Names) -> Answers {
    let mut out = Answers::new();
    for (word, (to, ids)) in wanted {
        let ids: Vec<RecordId> = ids.iter().filter_map(|id| RecordId::parse(id)).collect();
        let mut said = port.names(to, &ids).into_iter();
        for id in &ids {
            let look = said.next().unwrap_or(Referred::Unreachable).look();
            out.insert((word.clone(), id.as_str().to_owned()), look);
        }
    }
    out
}

/// The look of the id `id` of a field that refers to `to`.
fn look_of(answers: &Answers, to: Option<&TargetType>, id: &str) -> Referent {
    match to {
        None => Referred::kind_unknown(),
        Some(to) => answers
            .get(&(to.as_str().to_owned(), id.to_owned()))
            .cloned()
            // not an id: shown like a hidden or unknown one
            .unwrap_or_else(|| Referred::Answer(fs_interfaces::module::Named::NotShown).look()),
    }
}

#[cfg(test)]
mod tests;
