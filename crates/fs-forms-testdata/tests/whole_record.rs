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
            !paths.contains(&"fields"),
            "the channel `fields` has its fields instead: {paths:?}"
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

const SET: &str =
    "[sample]\n[[sample.set]]\nsource = 1\nform = \"single-record@^1.2.0\"\ntype = \"Group\"\n";

#[test]
fn the_section_reads_fields_and_full() {
    let text = format!("{SET}fields = [\"a\", \"b\"]\nfull = true\n");
    let read = read_sample(&text).expect("reads").expect("section");
    assert_eq!(read.sets[0].wish.fields, ["a", "b"]);
    let spec = SourceSpec::from_wish_text(&text).expect("wish");
    assert_eq!(spec.spec.sets[0].fields, ["a", "b"]);
    assert!(spec.spec.sets[0].full);
}

#[test]
fn each_key_alone_conflicts_with_fixed_in_the_section() {
    // one case per key: dropping one key from the check lets exactly its case through
    for key in ["fields = [\"a\"]\n", "full = true\n", "count = 2\n"] {
        let text = format!("{SET}{key}fixed = \"events.sample\"\n");
        assert_eq!(
            read_sample(&text).expect_err(key).code(),
            SampleCode::FixedConflict,
            "{key}"
        );
    }
}

#[test]
fn each_key_alone_conflicts_with_fixed_in_the_rust_api() {
    let base = || SetWish::new("bars-in-time@^1.1.0", "Event", 0).fixed("events.sample");
    for wish in [base().full(), base().fields(&["a"])] {
        let err = SampleBuilder::new(spec(vec![wish]))
            .build()
            .expect_err("conflict");
        assert_eq!(err.code(), SampleCode::FixedConflict);
    }
}

#[test]
fn bad_field_names_are_refused_once_even_for_a_single_even_record() {
    // count 1, no `full`: record 0 is even, the channel is never filled, the wish is still checked
    for names in [&["state"][..], &["a", "a"], &[" "], &["a", ""]] {
        let wish = SetWish::new("single-record@^1.2.0", "Group", 1).fields(names);
        let err = SampleBuilder::new(spec(vec![wish]))
            .build()
            .expect_err("refused");
        assert_eq!(err.code(), SampleCode::CaseImpossible, "{names:?}");
    }
}

#[test]
fn fields_on_a_form_without_a_many_valued_channel_are_refused() {
    let wish = SetWish::new("bars-in-time@^1.1.0", "Event", 2).fields(&["a"]);
    let err = SampleBuilder::new(spec(vec![wish]))
        .build()
        .expect_err("no channel takes them");
    assert_eq!(err.code(), SampleCode::CaseImpossible);
}

#[test]
fn the_media_type_is_a_media_type() {
    let set = SampleBuilder::new(spec(vec![
        SetWish::new("single-record@^1.2.0", "Group", 3).full(),
    ]))
    .build()
    .expect("builds");
    for row in set.rows(KEY).expect("rows") {
        let media = row.values.iter().find(|(p, _)| p == "media-type");
        assert_eq!(
            media.map(|(_, v)| v.as_slice()),
            Some(&["text/markdown".to_owned()][..])
        );
    }
}
