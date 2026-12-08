//! The `ref:` field kind: its kit on a good and two bad readers, the word, and what a component is then given.
//!
//! Pattern: Specification tests.

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_interfaces::module::TargetType;

use super::{FieldName, KnownTypes, RefRefused, TypeRef, kit};
use crate::form_data::{FormData, input_of};

fn package() -> TargetType {
    TargetType::parse("Package").unwrap()
}

struct Everything;
impl KnownTypes for Everything {
    fn knows(&self, _target: &TargetType) -> bool {
        true
    }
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
fn a_word_of_another_kind_is_not_a_ref_and_an_unknown_type_has_its_code() {
    let known = vec![package()];
    for word in ["text", "reference", "Ref:Package", ""] {
        assert_eq!(TypeRef::parse(word, &known), Ok(None), "{word}");
    }
    let refused = TypeRef::parse("ref:package", &known).unwrap_err();
    assert_eq!(
        refused,
        RefRefused::Unknown(TargetType::parse("package").unwrap())
    );
    assert_eq!(refused.coded().code, "ref-kind-unknown");
}

#[test]
fn a_declared_ref_field_is_a_reference_in_the_form_a_component_is_given() {
    let form = ModuleForm {
        form: FormRef {
            name: "rows".into(),
            major: 1,
            minor: 0,
        },
        data_type: "CatalogEntry".into(),
        map: vec![("facts".into(), vec!["package".into()])],
        fields: vec![("package".into(), Basic::Text)],
    };
    let to = TypeRef::parse("ref:Package", &vec![package()])
        .unwrap()
        .unwrap();
    let name = FieldName::parse("package").unwrap();
    let plain = FormData::read_only(form, Vec::new());
    let data = plain.clone().with_ref(name.clone(), to.clone());

    assert_eq!(plain.refs.of(&name), None);
    assert_eq!(data.refs.of(&name), Some(&to));
    assert_eq!(
        data.declared.fields,
        [("package".to_owned(), Basic::Reference)]
    );
    let block = |d: &FormData| input_of(d).channels[0].fields[0].block.clone();
    assert_ne!(block(&data), block(&plain));
}
