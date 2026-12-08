//! The forms of the settings module as it really declares them, through the same match the program uses. The fixture
//! `fixtures/settings/module-forms.json` is a copy of `catalog/forms.json` of fs-module-setting at
//! `88de15179ad2765629fdd7db7edec493a4a72fce`.
//!
//! Pattern: Specification (the real declaration is the input, no hand-built map).

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_forms_run::{FormData, FormRecords, form_report};
use serde_json::Value;

const REAL: &str = include_str!("fixtures/settings/module-forms.json");

fn word(value: &Value) -> String {
    value.as_str().expect("a word").to_owned()
}

/// The type words the module writes; any other word is refused.
fn basic(word: &str) -> Option<Basic> {
    match word {
        "text" => Some(Basic::Text),
        "number" => Some(Basic::Number),
        "bool" => Some(Basic::Bool),
        _ => None,
    }
}

fn declared(entry: &Value) -> FormData {
    let mut version = word(&entry["version"])
        .split('.')
        .map(|n| n.parse().expect("a number"))
        .collect::<Vec<u32>>()
        .into_iter();
    let map = entry["map"].as_object().expect("a map");
    let fields = entry["fields"].as_object().expect("fields");
    let form = ModuleForm {
        form: FormRef {
            name: word(&entry["name"]),
            major: version.next().expect("major"),
            minor: version.next().expect("minor"),
        },
        data_type: word(&entry["type"]),
        map: map
            .iter()
            .map(|(channel, to)| {
                let to = to
                    .as_array()
                    .map_or_else(|| vec![word(to)], |all| all.iter().map(word).collect());
                (channel.clone(), to)
            })
            .collect(),
        fields: fields
            .iter()
            .map(|(f, t)| (f.clone(), basic(&word(t)).expect("a known field type")))
            .collect(),
    };
    let data_type = form.data_type.clone();
    let mut data = FormData::read_only(form, Vec::new());
    data.data_type = data_type;
    data.commands = vec!["value.set".to_owned(), "value.reset".to_owned()];
    data
}

fn real() -> Vec<FormData> {
    let all: Value = serde_json::from_str(REAL).expect("json");
    all.as_array()
        .expect("a list")
        .iter()
        .map(declared)
        .collect()
}

fn records(forms: Vec<FormData>) -> FormRecords {
    FormRecords {
        provider: "settings".to_owned(),
        forms,
        ..FormRecords::default()
    }
}

/// The form the settings page draws has no finding at all; no form of the module is refused.
#[test]
fn the_real_forms_of_the_module_fit() {
    let rows: Vec<FormData> = real()
        .into_iter()
        .filter(|d| d.declared.form.name == "rows")
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(form_report(&records(rows)), Vec::new());
    let red: Vec<_> = form_report(&records(real()))
        .into_iter()
        .filter(|f| f.red)
        .collect();
    assert_eq!(red, Vec::new());
}

/// Yes/no is written `bool`; `flag` is not a word of the declaration.
#[test]
fn yes_no_is_written_bool() {
    assert_eq!(basic("bool"), Some(Basic::Bool));
    assert_eq!(basic("flag"), None);
}

/// The counter-check: `state` takes one field, a second one is refused.
#[test]
fn a_second_field_in_state_is_refused() {
    let mut forms = real();
    forms.retain(|d| d.declared.form.name == "rows");
    for (channel, fields) in &mut forms[0].declared.map {
        if channel == "state" {
            fields.push("lock-reason".to_owned());
        }
    }
    let found = form_report(&records(forms));
    assert!(
        found
            .iter()
            .any(|f| f.red && f.code.code == "form-channel-count"),
        "{found:?}"
    );
}
