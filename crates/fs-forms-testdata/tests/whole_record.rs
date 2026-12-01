//! A wish with `full` (a detail page) gets every optional channel filled in every record, and the many-valued channel
//! `fields` one value per declared field name, on the path of that name. A wish without `full` keeps its optional channels sparse; a field name that
//! is a channel of the form is `case-impossible`; `fields` and `fixed` exclude each other. No form, type or program is named by the code.
//!
//! Pattern: Characterization test of the Test Data Builder (the rule of `fill::whole`, stated once).

use fs_forms_testdata::{
    Anchor, Period, SampleBuilder, SampleCode, SampleSpec, SetWish, SourceSpec, read_sample,
};
use fs_types::Zone;

const KEY: &str = "single-record@1.2.0";

fn spec(sets: Vec<SetWish>) -> SampleSpec {
    SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").expect("zone"),
        },
        sets,
        forbid: Vec::new(),
    }
}

fn detail(fields: &[&str]) -> SetWish {
    SetWish::new("single-record@^1.2.0", "Group", 3)
        .full()
        .fields(fields)
}

#[test]
fn every_record_has_every_optional_channel_and_the_declared_fields() {
    let set = SampleBuilder::new(spec(vec![detail(&["type", "settings"])]))
        .build()
        .expect("builds");
    let rows = set.rows(KEY).expect("rows");
    assert_eq!(rows.len(), 3);
    for row in &rows {
        let paths: Vec<&str> = row.values.iter().map(|(p, _)| p.as_str()).collect();
        for want in [
            "label", "summary", "content", "state", "progress", "type", "settings",
        ] {
            assert!(paths.contains(&want), "{want} in {paths:?} of {}", row.key);
        }
        assert!(
            !paths.contains(&"media-type") && !paths.contains(&"fields"),
            "a media type needs a real value; the channel `fields` has its fields instead: {paths:?}"
        );
    }
    // the module declares the names as the fields of the channel (a value is read by FIELD)
    let declared = &set.declared[0];
    let map = declared
        .map
        .iter()
        .find(|(c, _)| c == "fields")
        .expect("fields");
    assert_eq!(map.1, ["type", "settings"]);
}

#[test]
fn without_names_the_channel_keeps_its_own_name() {
    let set = SampleBuilder::new(spec(vec![detail(&[])]))
        .build()
        .expect("builds");
    let rows = set.rows(KEY).expect("rows");
    assert!(
        rows.iter()
            .all(|r| r.values.iter().any(|(p, _)| p == "fields"))
    );
}

#[test]
fn a_field_name_that_is_a_channel_is_refused() {
    let err = SampleBuilder::new(spec(vec![detail(&["state"])]))
        .build()
        .expect_err("state is a channel");
    assert_eq!(err.code(), SampleCode::CaseImpossible);
}

#[test]
fn a_list_form_stays_sparse() {
    let set = SampleBuilder::new(spec(vec![SetWish::new("tiles@^1.1.0", "Group", 4)]))
        .build()
        .expect("builds");
    let rows = set.rows("tiles@1.1.0").expect("rows");
    let counts: std::collections::BTreeSet<usize> = rows.iter().map(|r| r.values.len()).collect();
    assert!(
        counts.len() > 1,
        "records differ in how many optional channels they fill: {counts:?}"
    );
}

#[test]
fn the_section_reads_fields_and_fields_exclude_fixed() {
    let text = "[sample]\n[[sample.set]]\nsource = 1\nform = \"single-record@^1.2.0\"\ntype = \"Group\"\nfields = [\"a\", \"b\"]\nfull = true\n";
    let read = read_sample(text).expect("reads").expect("section");
    assert_eq!(read.sets[0].wish.fields, ["a", "b"]);
    let both = format!("{text}fixed = \"events.sample\"\n");
    assert_eq!(
        read_sample(&both).expect_err("conflict").code(),
        SampleCode::FixedConflict
    );
    let spec = SourceSpec::from_wish_text(text).expect("wish");
    assert_eq!(spec.spec.sets[0].fields, ["a", "b"]);
    assert!(spec.spec.sets[0].full);
}
