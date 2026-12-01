//! The edges of the records a package brings: the limits, the kinds of value, the slips that must be said.

use std::fs;
use std::path::{Path, PathBuf};

use fs_forms_testdata::{
    Anchor, Case, Period, SampleBuilder, SampleCode, SampleSet, SampleSpec, SetWish,
};
use fs_types::Zone;

const FILE: &str = r#"
type = "Item"
[[record]]
name = "First item"
state = "open"
whole = true
other = "second"
when = "2026-11-09T09:30:15"
[form.rows]
label = "name"
state = "state"
[form.bars-in-time]
label = "name"
start = "when"
end = "when"
all-day = "whole"
depends = "other"
"#;

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("package-edges")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn with_file(name: &str, text: &str) -> PathBuf {
    let d = dir(name);
    fs::write(d.join("Item.toml"), text).unwrap();
    d
}

fn build(d: &Path, wish: SetWish) -> Result<SampleSet, fs_forms_testdata::Failure> {
    let spec = SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets: vec![wish],
        forbid: Vec::new(),
    };
    SampleBuilder::new(spec).package_dir(d).build()
}

fn rows() -> SetWish {
    SetWish::new("rows@^1.0.0", "Item", 5)
}

fn bars() -> SetWish {
    SetWish::new("bars-in-time@^1.0.0", "Item", 1)
}

fn code(r: Result<SampleSet, fs_forms_testdata::Failure>) -> SampleCode {
    r.expect_err("must fail").code()
}

/// `FILE` padded with a comment to exactly `size` bytes.
fn padded(size: usize) -> String {
    let mut text = format!("{FILE}\n# ");
    text.push_str(&"x".repeat(size - text.len()));
    assert_eq!(text.len(), size);
    text
}

#[test]
fn a_file_of_exactly_the_limit_is_read() {
    assert!(build(&with_file("at-limit", &padded(1 << 20)), rows()).is_ok());
}

#[test]
fn a_file_one_byte_over_the_limit_is_refused() {
    let r = build(&with_file("over-limit", &padded((1 << 20) + 1)), rows());
    assert_eq!(code(r), SampleCode::Unsupported);
}

#[test]
fn a_directory_where_the_file_should_be_is_an_error_not_the_generator() {
    // the same on every platform: metadata is read, it is no file
    let d = dir("dir-as-file");
    fs::create_dir_all(d.join("Item.toml")).unwrap();
    assert_eq!(code(build(&d, rows())), SampleCode::Unsupported);
}

// Unix only: looking for `Item.toml` inside a FILE fails with `NotADirectory`, which is not `NotFound`, so it is said. Windows answers the same
// path with `NotFound` (ERROR_PATH_NOT_FOUND): there the generator serves, which is right: there is no such file.
#[cfg(unix)]
#[test]
fn a_package_folder_that_cannot_be_looked_into_is_an_error_not_the_generator() {
    let not_a_dir = with_file("not-a-dir", FILE).join("Item.toml");
    assert_eq!(code(build(&not_a_dir, rows())), SampleCode::Unsupported);
}

#[test]
fn a_flag_and_a_reference_are_read_with_their_kind() {
    let set = build(&with_file("kinds", FILE), bars()).unwrap();
    let rows = set.rows(&set.slices[0].form.clone()).unwrap();
    assert_eq!(rows[0].get("all-day"), Some("true"));
    assert_eq!(rows[0].get("depends"), Some("second"));
}

#[test]
fn the_time_with_seconds_keeps_its_seconds() {
    let set = build(&with_file("seconds", FILE), bars()).unwrap();
    let rows = set.rows(&set.slices[0].form.clone()).unwrap();
    assert_eq!(rows[0].get("start"), Some("2026-11-09T09:30:15+01:00"));
}

#[test]
fn a_map_to_a_field_no_record_has_is_an_error_even_for_an_optional_channel() {
    let text = FILE.replace("state = \"state\"", "state = \"nmae\"");
    assert_eq!(
        code(build(&with_file("slip", &text), rows())),
        SampleCode::Unsupported
    );
}

#[test]
fn a_list_of_one_field_is_the_same_as_the_field() {
    let text = FILE.replace("label = \"name\"\nstate", "label = [\"name\"]\nstate");
    let set = build(&with_file("list-one", &text), rows()).unwrap();
    assert_eq!(
        set.rows("rows@1.0.0").unwrap()[0].get("label"),
        Some("First item")
    );
}

#[test]
fn several_fields_for_one_channel_are_refused_not_cut() {
    let text = FILE.replace(
        "label = \"name\"\nstate",
        "label = [\"name\", \"state\"]\nstate",
    );
    assert_eq!(
        code(build(&with_file("list-many", &text), rows())),
        SampleCode::Unsupported
    );
}

#[test]
fn the_wishes_for_broken_records_cannot_be_met_by_a_file() {
    let d = with_file("broken", FILE);
    let invalid = rows().invalid(1);
    assert_eq!(code(build(&d, invalid)), SampleCode::FixedConflict);
    let case = rows().case(Case::LongText(1));
    assert_eq!(code(build(&d, case)), SampleCode::FixedConflict);
}

#[test]
fn the_wishes_for_how_to_make_words_have_nothing_to_do_when_the_file_has_them() {
    let d = with_file("moot", FILE);
    let wish = rows().distinct("label", 3).empty("state", 1).full();
    assert_eq!(build(&d, wish).unwrap().slices[0].len, 1);
}
