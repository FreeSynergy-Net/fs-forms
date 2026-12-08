//! The data a placed block is given: the form the block names, as the module gives it now, narrowed to what the placement shows. The
//! switch `columns` of a placement (`set = { columns = "phones" }`) names the fields a block of the form `rows` shows beside the
//! naming column, separated by spaces, in the order of the module; a name no field has shows nothing (`none`: the name alone).
//! Without the switch every field is shown. The fields stay in the record: only the heads are narrowed, so the detail has them all.
//!
//! Pattern: Decorator (over the data of a block, before the component reads it).

use fs_components_core::form_read::FormInput;
use fs_components_kanban::LanePlan;

use crate::feed::Feed;
use crate::form_at::SourceId;
use crate::place_info::PlaceInfo;
use crate::records::Records;
use crate::reference_fields::ReferenceFields;

/// The switch of a placement that chooses the columns.
pub(crate) const COLUMNS: &str = "columns";
/// The form the switch is about.
pub(crate) const ROWS: &str = "rows";
/// The channels of `rows` whose fields are columns.
const SHOWN_AS_COLUMNS: [&str; 2] = ["columns", "state"];

/// The form `block` is fed with (the first one its contract names), as the module gives it now, its references told their names.
pub(crate) fn input_for(
    records: &dyn Records,
    (block, source): (&str, SourceId),
    feeds: &[Feed],
) -> FormInput {
    let placed = crate::lanes::placed_at(records, (block, source), feeds);
    let mut input = placed.input;
    let lanes = match &placed.plan {
        LanePlan::On { grouping, .. } => Some(grouping.as_str()),
        _ => None,
    };
    // the names of THIS window's connection, told to its own copy
    ReferenceFields::placed(records, (block, source), feeds).tell(
        &mut input,
        lanes,
        &*records.names_port(),
    );
    input
}

/// `input` as the placement `info` shows it.
pub(crate) fn narrowed(mut input: FormInput, info: &PlaceInfo) -> FormInput {
    let Some(wanted) = info.option(COLUMNS) else {
        return input;
    };
    if input.form.split('@').next() != Some(ROWS) {
        return input;
    }
    let wanted: Vec<&str> = wanted.split_whitespace().collect();
    for channel in &mut input.channels {
        if SHOWN_AS_COLUMNS.contains(&channel.name.as_str()) {
            channel.fields.retain(|f| wanted.contains(&f.name.as_str()));
        }
    }
    input
}

#[cfg(test)]
mod tests {
    use fs_components_core::form_read::{ChannelInfo, FieldInfo, FormInput};

    use super::narrowed;
    use crate::place_info::{PlaceInfo, from_set};

    fn input(form: &str) -> FormInput {
        let channel = |name: &str, fields: &[&str]| ChannelInfo {
            name: name.to_owned(),
            fields: fields
                .iter()
                .map(|f| FieldInfo {
                    name: (*f).to_owned(),
                    block: String::new(),
                    label: String::new(),
                })
                .collect(),
            choices: Vec::new(),
        };
        let mut out = crate::form_data::empty_input(form);
        out.channels = vec![
            channel("columns", &["emails", "phones", "titles"]),
            channel("state", &["level"]),
        ];
        out
    }

    fn fields(input: &FormInput) -> Vec<&str> {
        input
            .channels
            .iter()
            .flat_map(|c| c.fields.iter().map(|f| f.name.as_str()))
            .collect()
    }

    #[test]
    fn the_placement_chooses_the_columns_in_the_order_of_the_module() {
        let info = from_set([("columns", "titles phones")]);
        let shown = narrowed(input("rows@1.0.0"), &info);
        assert_eq!(fields(&shown), ["phones", "titles"]);
    }

    #[test]
    fn a_name_no_field_has_leaves_the_name_alone() {
        let shown = narrowed(input("rows@1.0.0"), &from_set([("columns", "none")]));
        assert_eq!(fields(&shown), [""; 0]);
    }

    #[test]
    fn without_the_switch_and_in_another_form_nothing_changes() {
        let all = ["emails", "phones", "titles", "level"];
        let shown = narrowed(input("rows@1.0.0"), &PlaceInfo::default());
        assert_eq!(fields(&shown), all);
        let tiles = narrowed(input("tiles@1.0.0"), &from_set([("columns", "none")]));
        assert_eq!(fields(&tiles), all);
    }
}
