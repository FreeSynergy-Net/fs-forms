//! The records a package brings (`sample/<Type>.toml`): read once, the same for every program; a wish with a file is served from it,
//! one without stays generated. One test per effect (a mutant of one effect fails exactly one).

use std::fs;
use std::path::{Path, PathBuf};

use fs_forms_testdata::{
    Anchor, PackageRecords, Period, SampleBuilder, SampleCode, SampleSpec, SetWish, SourceSpec,
};
use fs_types::Zone;

const FILE: &str = r#"
type = "Item"
[[record]]
name = "Erster Eintrag"
place = "Keller"
state = "offen"
when = "2026-11-03"
count = 7
[[record]]
name = "Zweiter Eintrag"
place = "Dachboden"
[form.rows]
label = "name"
columns = "place"
state = "state"
[form.single-record]
label = "name"
summary = "place"
progress = "count"
"#;

/// A fresh folder under the target directory of the tests.
fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("package-records")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn spec(sets: Vec<SetWish>) -> SampleSpec {
    SampleSpec {
        seed: 1,
        anchor: Anchor {
            period: Period::Month(2026, 11),
            zone: Zone::iana("Europe/Berlin").unwrap(),
        },
        sets,
        forbid: Vec::new(),
    }
}

fn with_file(name: &str, text: &str) -> PathBuf {
    let d = dir(name);
    fs::write(d.join("Item.toml"), text).unwrap();
    d
}

fn build(
    d: &Path,
    wish: SetWish,
) -> Result<fs_forms_testdata::SampleSet, fs_forms_testdata::Failure> {
    SampleBuilder::new(spec(vec![wish])).package_dir(d).build()
}

fn rows_wish() -> SetWish {
    SetWish::new("rows@^1.0.0", "Item", 5)
}

fn code(r: Result<fs_forms_testdata::SampleSet, fs_forms_testdata::Failure>) -> SampleCode {
    r.expect_err("must fail").code()
}

#[test]
fn the_words_of_the_file_are_the_rows() {
    let set = build(&with_file("words", FILE), rows_wish()).unwrap();
    let rows = set.rows("rows@1.0.0").unwrap();
    let got: Vec<_> = rows
        .iter()
        .map(|r| (r.get("label"), r.get("columns"), r.get("state")))
        .collect();
    assert_eq!(
        got,
        [
            (Some("Erster Eintrag"), Some("Keller"), Some("offen")),
            (Some("Zweiter Eintrag"), Some("Dachboden"), None)
        ]
    );
}

#[test]
fn the_file_wins_over_the_count_of_the_generator() {
    let set = build(&with_file("count", FILE), rows_wish()).unwrap();
    assert_eq!(
        set.slices[0].len, 2,
        "two records in the file, not the five asked of the generator"
    );
}

#[test]
fn a_type_without_a_file_stays_generated() {
    let set = build(&dir("none"), rows_wish()).unwrap();
    assert_eq!(set.slices[0].len, 5);
}

#[test]
fn without_a_folder_nothing_is_read() {
    let set = SampleBuilder::new(spec(vec![rows_wish()])).build().unwrap();
    assert_eq!(set.slices[0].len, 5);
}

#[test]
fn a_wish_that_names_a_source_is_left_alone() {
    let wish = SetWish::new("rows@^1.0.0", "Item", 0).fixed("nobody.sample");
    assert_eq!(
        code(build(&with_file("named", FILE), wish)),
        SampleCode::FixedUnknown
    );
}

#[test]
fn the_keys_of_the_records_count_from_one_in_file_order() {
    let set = build(&with_file("keys", FILE), rows_wish()).unwrap();
    let keys: Vec<_> = set
        .rows("rows@1.0.0")
        .unwrap()
        .into_iter()
        .map(|r| r.key)
        .collect();
    assert_eq!(
        keys,
        ["urn:fs-sample:rows@1.0.0:1", "urn:fs-sample:rows@1.0.0:2"]
    );
}

#[test]
fn one_file_serves_every_form_through_its_own_map() {
    let single = SetWish::new("single-record@^1.2.0", "Item", 1);
    let set = build(&with_file("single", FILE), single).unwrap();
    let rows = set.rows("single-record@1.2.0").unwrap();
    assert_eq!(rows[0].get("summary"), Some("Keller"));
    assert_eq!(
        rows[0].get("progress"),
        Some("7"),
        "a whole number stays a number"
    );
}

#[test]
fn a_form_without_a_map_is_an_error_not_generated() {
    let wish = SetWish::new("tiles@^1.0.0", "Item", 3);
    assert_eq!(
        code(build(&with_file("nomap", FILE), wish)),
        SampleCode::Unsupported
    );
}

#[test]
fn a_required_channel_without_a_field_is_an_error() {
    let text = FILE.replace("label = \"name\"\ncolumns", "columns");
    assert_eq!(
        code(build(&with_file("required", &text), rows_wish())),
        SampleCode::Unsupported
    );
}

#[test]
fn a_map_to_a_channel_the_form_lacks_is_an_error() {
    let text = FILE.replace("columns = \"place\"", "nonsense = \"place\"");
    assert_eq!(
        code(build(&with_file("channel", &text), rows_wish())),
        SampleCode::Unsupported
    );
}

#[test]
fn a_value_of_the_wrong_kind_is_an_error() {
    // `progress` takes a number; the file gives text
    let text = FILE.replace("count = 7", "count = \"seven\"");
    let single = SetWish::new("single-record@^1.2.0", "Item", 1);
    assert_eq!(
        code(build(&with_file("kind", &text), single)),
        SampleCode::Unsupported
    );
}

#[test]
fn an_unknown_key_in_the_file_is_an_error() {
    let text = format!("colour = \"red\"\n{FILE}");
    assert_eq!(
        PackageRecords::from_text(&text).unwrap_err().code(),
        SampleCode::SectionBad
    );
}

#[test]
fn a_file_without_records_is_an_error() {
    assert_eq!(
        PackageRecords::from_text("type = \"Item\"")
            .unwrap_err()
            .code(),
        SampleCode::SectionBad
    );
}

#[test]
fn a_file_of_another_type_is_refused() {
    let text = FILE.replace("type = \"Item\"", "type = \"Other\"");
    assert_eq!(
        code(build(&with_file("mismatch", &text), rows_wish())),
        SampleCode::TypeMismatch
    );
}

#[test]
fn a_type_that_is_no_file_name_is_refused() {
    let wish = SetWish::new("rows@^1.0.0", "../Item", 1);
    assert_eq!(code(build(&dir("path"), wish)), SampleCode::Unsupported);
}

#[cfg(unix)]
#[test]
fn a_link_is_refused() {
    let d = dir("link");
    let real = dir("link-real").join("Item.toml");
    fs::write(&real, FILE).unwrap();
    std::os::unix::fs::symlink(&real, d.join("Item.toml")).unwrap();
    assert_eq!(code(build(&d, rows_wish())), SampleCode::Unsupported);
}

#[test]
fn a_file_over_the_limit_is_refused() {
    let big = format!("{FILE}\n# {}", "x".repeat(1 << 20));
    assert_eq!(
        code(build(&with_file("big", &big), rows_wish())),
        SampleCode::Unsupported
    );
}

#[test]
fn a_date_in_the_file_is_a_time() {
    let text = FILE
        .replace(
            "place = \"Dachboden\"",
            "place = \"Dachboden\"\nwhen = \"2026-11-09T09:30\"",
        )
        .replace(
            "[form.rows]",
            "[form.bars-in-time]\nlabel = \"name\"\nstart = \"when\"\nend = \"when\"\n[form.rows]",
        );
    let wish = SetWish::new("bars-in-time@^1.0.0", "Item", 1);
    let set = build(&with_file("date", &text), wish).unwrap();
    let rows = set.rows(&set.slices[0].form.clone()).unwrap();
    assert_eq!(rows[0].get("start"), Some("2026-11-03"));
    assert_eq!(rows[1].get("start"), Some("2026-11-09T09:30:00+01:00"));
}

#[test]
fn a_source_spec_with_a_package_reads_the_file() {
    let d = with_file("spec", FILE);
    let one = SourceSpec::from_wish_text(
        "[sample]\n[[sample.set]]\nsource = 1\nform = \"rows@^1.0.0\"\ntype = \"Item\"\ncount = 4\n",
    )
    .unwrap();
    assert_eq!(one.build().unwrap().slices[0].len, 4);
    assert_eq!(one.with_package(&d).build().unwrap().slices[0].len, 2);
}
