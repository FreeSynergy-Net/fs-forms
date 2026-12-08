//! The channel `mark` of the sample people: only what the directory says of an account, never made up by a generator.
//!
//! Pattern: none (tests).

use fs_forms_testdata::{Anchor, Period, SampleBuilder, SampleRow, SampleSpec, SetWish};
use fs_types::Zone;

const LIST: &str = "rows@1.1.0";
const SINGLE: &str = "single-record@1.3.0";

fn rows(wish: SetWish, form: &str) -> Vec<SampleRow> {
    let spec = SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets: vec![wish],
        forbid: Vec::new(),
    };
    let set = SampleBuilder::new(spec).build().expect("builds");
    set.rows(form).expect("rows")
}

/// `(name, mark)` of every marked row.
fn marked(rows: &[SampleRow]) -> Vec<(&str, &str)> {
    rows.iter()
        .filter_map(|r| Some((r.get("name")?, r.get("mark")?)))
        .collect()
}

/// The mark is the directory's answer "AI", in the list and in the detail: Assistent Sol has it, the people have none.
#[test]
fn only_the_ai_account_is_marked() {
    for form in [LIST, SINGLE] {
        let wish = SetWish::new(form, "Profile", 0).fixed("person-directory.sample");
        let got = rows(wish, form);
        assert_eq!(marked(&got), [("Assistent Sol", "core.ai")], "{form}");
    }
}

/// A generator never makes up a mark: not even a full record has one.
#[test]
fn generated_records_have_no_mark() {
    let mut full = SetWish::new("rows@^1.1.0", "Profile", 6);
    full.full = true;
    let got = rows(full, LIST);
    assert_eq!(got.len(), 6);
    assert!(got.iter().all(|r| r.get("mark").is_none()));
}
