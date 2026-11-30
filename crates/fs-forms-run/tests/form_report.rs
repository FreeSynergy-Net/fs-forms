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

/// `check-system --program people` said `red form-unknown form=me version=1.0`: the module `person` (0.0.3) offers its own form `me`,
/// and the form catalog (fs-interfaces `schema/forms.txt`) has none of that name. The match is the one rule for every name: a form is
/// red `form-unknown` exactly when the catalog lacks it (no special case by name). The remedy belongs to the catalog (a form `me`
/// appended, card to C3), not to the host; this test flips to "no finding" by itself the day the catalog has `me`.
#[test]
fn a_form_is_unknown_exactly_when_the_catalog_lacks_its_name() {
    let mut forms = groups();
    forms[0].declared.form.name = "me".into();
    forms[0].declared.form.major = 1;
    forms[0].declared.form.minor = 0;
    forms.truncate(1);
    let found = form_report(&records(forms));
    let in_catalog = fs_interfaces::forms::catalog()
        .iter()
        .any(|f| f.name == "me");
    let unknown = found
        .iter()
        .find(|f| f.red && f.code.code == "form-unknown");
    assert_eq!(unknown.is_some(), !in_catalog, "{found:?}");
    if let Some(u) = unknown {
        assert!(u.code.params.contains(&("form".into(), "me".into())));
        assert!(u.code.params.contains(&("version".into(), "1.0".into())));
    }
}
