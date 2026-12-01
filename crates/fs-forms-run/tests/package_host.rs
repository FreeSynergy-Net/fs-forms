//! The wiring of the records a package brings, through the host: a description with a `sample/` folder beside it is served from the
//! files, the same description without the folder from the generator. `open_described` is what `run` calls.
//!
//! Pattern: Characterization test (the facts of the wiring, stated once).

mod sample_source;

use std::fs;
use std::path::{Path, PathBuf};

use fs_forms_run::{Config, FileLink, open_described, words};
use sample_source::Derived;

fn labels(description: PathBuf) -> Vec<String> {
    let c = Config {
        description: Some(description),
        sample_data: true,
        ..Config::default()
    };
    let loaded = FileLink::new(description_root(&c), "en")
        .load("", "")
        .expect("the description is read");
    let (view, layout) = (loaded.view, Some(loaded.layout));
    let texts = words(&fs_components_words::Locale::english());
    let o = open_described(&c, &view, layout.as_ref(), &texts, Path::new("x"), &Derived);
    assert!(o.notice.is_none(), "{:?}", o.notice);
    let forms = o.records.forms();
    let rows = &forms
        .iter()
        .find(|f| f.declared.form.name == "rows")
        .expect("the list form")
        .rows;
    rows.iter()
        .map(|r| {
            r.all("label")
                .first()
                .map(|s| (*s).to_owned())
                .unwrap_or_default()
        })
        .collect()
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/package")
}

#[test]
fn a_folder_with_a_sample_is_served_from_its_files() {
    assert_eq!(labels(fixture()), ["Wardrobe", "Lamp", "Bookshelf"]);
}

#[test]
fn a_single_description_in_forms_finds_the_sample_of_its_package() {
    assert_eq!(
        labels(fixture().join("forms/list.toml")),
        ["Wardrobe", "Lamp", "Bookshelf"]
    );
}

#[test]
fn the_same_description_without_the_folder_is_generated() {
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join("package-host-bare");
    let _ = fs::remove_dir_all(&copy);
    fs::create_dir_all(&copy).unwrap();
    fs::copy(fixture().join("forms/list.toml"), copy.join("list.toml")).unwrap();
    let got = labels(copy.join("list.toml"));
    assert_eq!(got.len(), 6, "the six of the description, {got:?}");
    assert!(!got.contains(&"Wardrobe".to_owned()));
}

fn description_root(c: &Config) -> PathBuf {
    c.description.clone().expect("a description")
}
