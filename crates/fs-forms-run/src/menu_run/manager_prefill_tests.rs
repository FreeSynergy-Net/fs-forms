//! "Edit" of the toolbar of the manager template opens with the values of the chosen record: the toolbar speaks for the LIST (`rows`,
//! which has no field `name` and calls the e-mails `emails`), the fields are on the page of the chosen record (`single-record`), and a
//! parameter says which field it sets (`Param.field`).
//!
//! Pattern: none (tests; the real `FormRecords` and the real gate).

use std::sync::Arc;

use fs_components_core::ask::{AskField, AskItem};
use fs_components_core::form_write::{Gesture, WriteValue};
use fs_components_core::page_scope::PageScope;
use fs_forms_bind::{Basic, FormRef, ModuleForm};

use super::manager_tests::toolbar;
use crate::command_params::{declared, param};
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::write::fixture::FakeWriter;

const UPDATE: &str = "person.profile.update";
const ONE: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

/// One form of the source `source` with the one record, `map` and its values as `(field, value)`.
fn form(source: u32, name: &str, channel: &str, values: &[(&str, &str)]) -> FormData {
    let fields: Vec<String> = values.iter().map(|(f, _)| (*f).to_owned()).collect();
    let declared = ModuleForm {
        data_type: "Profile".into(),
        form: FormRef {
            name: name.into(),
            major: 1,
            minor: 0,
        },
        map: vec![(channel.to_owned(), fields.clone())],
        fields: fields.into_iter().map(|f| (f, Basic::Text)).collect(),
    };
    let mut row = FormRow::from_values(ONE, Vec::new(), &declared.map, values.iter().copied());
    row.may.push(UPDATE.to_owned());
    let mut data = FormData::read_only(declared, vec![row]);
    data.source = source;
    data.data_type = "Profile".into();
    data.commands.push(UPDATE.to_owned());
    data
}

#[test]
fn the_edit_dialog_of_the_toolbar_is_filled_from_the_chosen_record() {
    let mut email = param("email", false);
    email.field = Some("emails".to_owned());
    let records = Arc::new(FormRecords {
        forms: vec![
            form(1, "rows", "columns", &[("phones", "+49 30 1")]),
            form(
                2,
                "single-record",
                "fields",
                &[("name", "K3"), ("emails", "k3@example.org")],
            ),
        ],
        writer: Some(Arc::new(FakeWriter::default())),
        declared: vec![declared(UPDATE, vec![param("name", false), email])],
        ..FormRecords::default()
    });
    let (write, scope) = toolbar(&records);
    scope.choose("all", Some(ONE));
    let ask = write
        .ask_of(Gesture::menu_entry(UPDATE), None)
        .expect("allowed")
        .expect("it asks");
    let filled: Vec<(&str, Vec<WriteValue>)> = ask
        .items
        .iter()
        .filter_map(|i| match i {
            AskItem::Field(AskField { name, values, .. }) => Some((name.as_str(), values.clone())),
            AskItem::Group(_) => None,
        })
        .collect();
    let text = |t: &str| vec![WriteValue::Text(t.to_owned())];
    assert_eq!(
        filled,
        [("name", text("K3")), ("email", text("k3@example.org"))]
    );
}
