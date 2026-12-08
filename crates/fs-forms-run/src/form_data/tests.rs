//! The records of a form (the board itself is read by `fs-components-kanban`, its tests are there): sample data, a row by channel.
//!
//! Pattern: none (tests).

use super::*;
use fs_forms_bind::{Basic, FormRef};

fn declared() -> ModuleForm {
    ModuleForm {
        data_type: String::new(),
        form: FormRef {
            name: "cards-in-columns".into(),
            major: 1,
            minor: 0,
        },
        map: vec![("facts".into(), vec!["due".into(), "mine".into()])],
        fields: vec![("due".into(), Basic::Date), ("mine".into(), Basic::Bool)],
    }
}

#[test]
fn the_input_of_a_component_has_the_channels_with_their_fields_and_the_named_columns() {
    let data = FormData {
        source: 0,
        data_type: String::new(),
        declared: declared(),
        rows: vec![FormRow::of("a", &[("title", "One")])],
        may: Vec::new(),
        commands: Vec::new(),
        columns: vec![("todo".into(), "To do".into())],
        type_description: None,
        refs: crate::type_ref::RefFields::default(),
    };
    let input = input_of(&data);
    assert_eq!(input.form, "cards-in-columns@1.0.0");
    let facts = input.channel("facts").expect("channel facts");
    let blocks: Vec<_> = facts.fields.iter().map(|f| f.block.as_str()).collect();
    assert_eq!(blocks, ["field-date", "field-flag"]);
    assert_eq!(
        input.channel("column"),
        None,
        "only channels the module maps are listed"
    );
    assert_eq!(input.rows.len(), 1);
}

#[test]
fn only_the_provider_fake_is_sample_data() {
    let mut r = FormRecords {
        provider: "fake".into(),
        ..FormRecords::default()
    };
    assert!(r.is_sample());
    r.provider = "tasks".into();
    assert!(!r.is_sample());
}

#[test]
fn a_value_is_read_by_channel_and_an_empty_one_is_none() {
    let row = FormRow::of("k", &[("label", "x"), ("parent", "")]);
    assert_eq!(row.get("label"), Some("x"));
    assert_eq!(row.get("parent"), None);
    assert_eq!(row.all("nope").len(), 0);
}

#[test]
fn the_block_of_a_field_is_the_choice_of_the_catalog_and_empty_when_the_catalog_has_none() {
    let mut declared = declared();
    declared.map = vec![
        ("preview".into(), vec!["photo".into()]),
        ("facts".into(), vec!["mail".into()]),
    ];
    declared.fields = vec![
        ("photo".into(), Basic::Image),
        ("mail".into(), Basic::Email),
    ];
    let data = FormData {
        source: 0,
        data_type: String::new(),
        declared,
        rows: Vec::new(),
        may: Vec::new(),
        commands: Vec::new(),
        columns: Vec::new(),
        type_description: None,
        refs: crate::type_ref::RefFields::default(),
    };
    let input = input_of(&data);
    let block = |channel: &str| {
        input.channel(channel).expect("channel").fields[0]
            .block
            .clone()
    };
    // the catalog has no block for an image (the tile and the sheet draw the face): EMPTY, never a guessed `field-text`
    assert_eq!(block("preview"), "");
    assert_eq!(block("facts"), "field-email");
}

/// The records of one form with this map; the one row is built as the host builds it from the wire.
fn one_row(channel: &str, fields: &[&str], values: &[(&str, &str)]) -> FormRecords {
    let mut declared = declared();
    declared.map = vec![(
        channel.to_owned(),
        fields.iter().map(|f| (*f).to_owned()).collect(),
    )];
    let row = FormRow::from_values("a", Vec::new(), &declared.map, values.iter().copied());
    FormRecords {
        forms: vec![FormData::read_only(declared, vec![row])],
        ..FormRecords::default()
    }
}

#[test]
fn the_prefill_of_a_field_is_never_the_value_of_another_field_of_its_channel() {
    let r = one_row(
        "facts",
        &["due", "participants", "keywords"],
        &[
            ("keywords", "home"),
            ("keywords", ""),
            ("keywords", "garden"),
        ],
    );
    let of = |f| r.prefill(FormAt::unsaid("cards-in-columns"), "a", f);
    assert!(of("due").is_empty(), "{:?}", of("due"));
    assert!(of("participants").is_empty(), "{:?}", of("participants"));
    assert_eq!(
        of("keywords"),
        ["home", "garden"],
        "all values, no empty one"
    );
}

#[test]
fn a_bare_task_in_a_list_has_no_due_and_no_priority_to_prefill() {
    let r = one_row(
        "columns",
        &["due", "timeZone", "priority", "progress"],
        &[("progress", "needs-action")],
    );
    let of = |f| r.prefill(FormAt::unsaid("cards-in-columns"), "a", f);
    for field in ["due", "timeZone", "priority"] {
        assert!(of(field).is_empty(), "{field}: {:?}", of(field));
    }
    assert_eq!(of("progress"), ["needs-action"]);
}
