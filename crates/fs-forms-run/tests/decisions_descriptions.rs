//! The five decisions descriptions (D-F1 polls, D-F2 options, D-F3 slots on a timeline, D-F4 slots in a week grid, D-F5 result of one poll; `forms/decisions`) read with the exchange
//! reader and checked STRICTLY against the REAL block catalog of this build (places, takes, counts): no problem is known, so a new one turns the
//! test red. On top: every description carries `[sample]` and the test data follow from it (generic data, no real people), the five show
//! DIFFERENT forms/types of the same module (the realtest of several frontends), and with `--sample-data` each one draws a picture that
//! differs from the empty one (`FS_PICTURE_OUT=<dir>` keeps the pictures).
//!
//! Pattern: Specification (small pure checks over the read description); the catalog is the real adapter `Blocks`.

mod support;
use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{LayoutDoc, Limits};
use fs_forms_run::{Blocks, CatalogBlockForms};
use fs_forms_testdata::SampleSpec;
use support::{draw, draw_sample, out_dir};

const FILES: [&str; 5] = [
    "D-F1-umfragen.toml",
    "D-F2-optionen.toml",
    "D-F3-termine-zeitachse.toml",
    "D-F4-termine-kalender.toml",
    "D-F5-ergebnis.toml",
];

fn path_of(name: &str) -> String {
    format!(
        "{}/../../forms/decisions/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn read(name: &str) -> LayoutDoc {
    let text = std::fs::read_to_string(path_of(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .replace("\r\n", "\n");
    read_layout(&mut text.as_bytes(), Path::new(name), Format::Toml)
        .unwrap_or_else(|e| panic!("{name}: the exchange reader says {e:?}"))
}

#[test]
fn there_are_five_decisions_descriptions() {
    let dir = format!("{}/../../forms/decisions", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("forms/decisions")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    names.sort();
    assert_eq!(names, FILES, "the files of forms/decisions");
}

#[test]
fn every_description_passes_the_strict_check_of_the_real_catalog() {
    for name in FILES {
        if let Err(problems) = read(name).check(&Blocks::rules(), &Limits::declared()) {
            panic!("{name}: the layout check says {problems:?}");
        }
    }
}

#[test]
fn every_description_carries_sample_and_the_test_data_follow() {
    for name in FILES {
        let doc = read(name);
        let sample = doc.sample.clone();
        assert!(sample.is_some(), "{name}: no [sample]");
        let layout = doc
            .check(&fs_forms_layout::OpenCatalog, &Limits::declared())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
            .unwrap_or_else(|e| panic!("{name}: {:?}", e.code()));
        assert!(!specs.is_empty(), "{name}: no source");
        for s in &specs {
            let set = s.build().unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let slice = set.slices.first().expect("a slice");
            let rows = set
                .rows(&slice.form)
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(!rows.is_empty(), "{name}: no rows");
        }
    }
}

#[test]
fn the_frontends_show_different_data_of_the_same_module() {
    let mut seen = std::collections::BTreeSet::new();
    for name in FILES {
        let text = std::fs::read_to_string(path_of(name)).unwrap();
        assert!(
            text.contains("contract = \"decisions@>=0.1, <0.2\""),
            "{name}"
        );
        let key = (
            text.lines()
                .find(|l| l.starts_with("type = "))
                .unwrap()
                .to_owned(),
            text.lines()
                .find(|l| l.starts_with("form = "))
                .unwrap()
                .to_owned(),
        );
        assert!(seen.insert(key), "{name}: same type and form as another");
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn each_description_draws_its_sample_data() {
    let (_keep, dir) = out_dir();
    for name in FILES {
        let g = path_of(name);
        let stem = name.trim_end_matches(".toml");
        let Some(sample) = draw_sample(
            &["--description", &g, "--sample-data"],
            "light",
            &dir.join(format!("{stem}-sample-light.png")),
        ) else {
            return;
        };
        let Some(empty) = draw(
            &["--description", &g],
            "light",
            &dir.join(format!("{stem}-empty.png")),
        ) else {
            return;
        };
        assert_ne!(sample.rgb, empty.rgb, "{name}: the sample data is drawn");
    }
}
