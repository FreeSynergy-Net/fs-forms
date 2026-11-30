//! SQ-4: `form_report` (what `--check` of a host shows) is the match of every declared form: green = nothing, a missing required
//! channel = red `form-channel-unmapped`, a form no component draws = yellow `form-no-component`.

mod sample_source;

use fs_forms_run::{FormData, FormRecords, form_report};
use sample_source::groups;

fn records(forms: Vec<FormData>) -> FormRecords {
    FormRecords {
        provider: "fake".into(),
        forms,
        ..FormRecords::default()
    }
}

#[test]
fn a_module_that_fits_gives_no_finding() {
    assert_eq!(form_report(&records(groups())), Vec::new());
}

#[test]
fn a_required_channel_left_out_is_red_with_the_form_named() {
    let mut forms = groups();
    forms[0].declared.map.retain(|(c, _)| c != "label");
    let found = form_report(&records(forms));
    let red: Vec<_> = found.iter().filter(|f| f.red).collect();
    assert!(
        red.iter().any(|f| f.code.code == "form-channel-unmapped"
            && f.code.params.contains(&("form".into(), "tree".into()))),
        "{found:?}"
    );
}

#[test]
fn a_form_no_component_draws_is_yellow_not_red() {
    let mut forms = groups();
    // `members` is in the form catalog but frozen (superseded by `rows`): no component draws it.
    forms[0].declared.form.name = "members".into();
    forms[0].declared.map = vec![
        ("records".into(), vec!["Group".into()]),
        ("person".into(), vec!["who".into()]),
        ("role".into(), vec!["role".into()]),
    ];
    forms[0].declared.fields = vec![
        ("who".into(), fs_forms_bind::Basic::Reference),
        ("role".into(), fs_forms_bind::Basic::Reference),
    ];
    forms.truncate(1);
    let found = form_report(&records(forms));
    assert!(found.iter().all(|f| !f.red), "{found:?}");
    assert!(
        found.iter().any(|f| f.code.code == "form-no-component"),
        "{found:?}"
    );
}

/// `check-system --program people` said `red form-unknown form=me version=1.0`: the module `person` offers its own form `me`, and the
/// form catalog (fs-interfaces `schema/forms.txt`) had none of that name. The match is the one rule for every name: a form is red
/// `form-unknown` exactly when the catalog lacks it (no special case by name). The catalog has `me` now (fs-interfaces 4d2e804): the
/// form is known, no component draws it, so the finding is the yellow `form-no-component` (ADR 0098), never red.
#[test]
fn a_form_the_catalog_has_but_no_component_draws_is_yellow_the_person_form_me_among_them() {
    assert!(
        fs_interfaces::forms::catalog()
            .iter()
            .any(|f| f.name == "me"),
        "the catalog has the form `me`"
    );
    let mut forms = groups();
    forms[0].declared.form.name = "me".into();
    forms[0].declared.form.major = 1;
    forms[0].declared.form.minor = 0;
    // the channels of `me`@1.0 (records, id, type), mapped as the module `person` maps them
    forms[0].declared.map = vec![
        ("records".into(), vec!["Person".into()]),
        ("id".into(), vec!["id".into()]),
        ("type".into(), vec!["type".into()]),
    ];
    forms[0].declared.fields = vec![
        ("id".into(), fs_forms_bind::Basic::Reference),
        ("type".into(), fs_forms_bind::Basic::Text),
    ];
    forms.truncate(1);
    let found = form_report(&records(forms));
    assert!(
        found
            .iter()
            .all(|f| !f.red && f.code.code != "form-unknown"),
        "{found:?}"
    );
    assert!(
        found.iter().any(|f| f.code.code == "form-no-component"),
        "{found:?}"
    );
}

/// The rule itself, for a name no catalog has: red `form-unknown` with the form and its version.
#[test]
fn a_form_the_catalog_lacks_is_red_unknown_with_its_name_and_version() {
    let mut forms = groups();
    forms[0].declared.form.name = "no-such-form".into();
    forms[0].declared.form.major = 1;
    forms[0].declared.form.minor = 0;
    forms.truncate(1);
    let found = form_report(&records(forms));
    let unknown = found
        .iter()
        .find(|f| f.red && f.code.code == "form-unknown")
        .unwrap_or_else(|| panic!("{found:?}"));
    assert!(
        unknown
            .code
            .params
            .contains(&("form".into(), "no-such-form".into()))
    );
    assert!(
        unknown
            .code
            .params
            .contains(&("version".into(), "1.0".into()))
    );
}
