//! The kit on a good and two bad readers, and what a form says of its reference fields.
//!
//! Pattern: Specification tests.

use fs_forms_bind::{FormRef, ModuleForm};
use fs_interfaces::module::TargetType;
use fs_types::describe::{FieldDescription, TypeDescription};
use fs_types::types_capnp::BasicType;

use super::{KnownTypes, kit};
use crate::form_data::FormData;

fn package() -> TargetType {
    TargetType::parse("Package").unwrap()
}

struct Everything;
impl KnownTypes for Everything {
    fn knows(&self, _target: &TargetType) -> bool {
        true
    }
}

fn data(fields: Vec<FieldDescription>) -> FormData {
    let form = ModuleForm {
        form: FormRef {
            name: "rows".into(),
            major: 1,
            minor: 0,
        },
        data_type: "CatalogEntry".into(),
        map: Vec::new(),
        fields: Vec::new(),
    };
    let mut description = TypeDescription::new("CatalogEntry", "fs-catalog", "", "catalog.entry");
    description.fields = fields;
    FormData::read_only(form, Vec::new()).with_type_description(description)
}

fn reference(name: &str, target: &str) -> FieldDescription {
    FieldDescription::new(name, BasicType::Reference).target(target)
}

#[test]
fn the_kit_is_green_on_a_list_and_red_on_a_reader_that_knows_everything_or_nothing() {
    assert_eq!(kit::run(&vec![package()], &package()), Vec::<&str>::new());
    assert_eq!(
        kit::run(&Everything, &package()),
        ["ref.unknown-type-refused"]
    );
    assert_eq!(
        kit::run(&Vec::<TargetType>::new(), &package()),
        ["ref.listed-type-read"]
    );
}

#[test]
fn only_a_reference_field_with_a_type_has_a_target() {
    let data = data(vec![
        reference("package", "Package"),
        reference("any", ""),
        FieldDescription::new("title", BasicType::Text).target("Package"),
    ]);
    assert_eq!(data.target_of("package"), Some(package()));
    for field in ["any", "title", "missing"] {
        assert_eq!(data.target_of(field), None, "{field}");
    }
}

#[test]
fn an_unknown_and_an_empty_target_have_the_same_code_and_a_listed_one_has_none() {
    let data = data(vec![
        reference("package", "Package"),
        reference("owner", "package"),
        reference("any", ""),
    ]);
    let codes: Vec<_> = data
        .unknown_targets(&vec![package()])
        .into_iter()
        .map(|c| (c.code, c.params[0].1.clone()))
        .collect();
    let code = |field: &str| ("ref-kind-unknown".to_owned(), field.to_owned());
    assert_eq!(codes, [code("owner"), code("any")]);
}
