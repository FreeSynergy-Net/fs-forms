//! The embedded templates filled by a test fill: the result passes the layout check of the REAL block catalog, keeps no word
//! unfilled and gets its sample data from `fs-forms-testdata`.
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout, write_layout};
use fs_forms_layout::{Layout, Limits};
use fs_forms_run::{Blocks, CatalogBlockForms};
use fs_forms_testdata::SampleSpec;

const MANAGER: &str = include_str!("fixtures/templates/manager.fill.toml");
const SHOWER: &str = include_str!("fixtures/templates/shower.fill.toml");

fn checked(fill: &str) -> Layout {
    read_layout(&mut fill.as_bytes(), Path::new("t.fill.toml"), Format::Toml)
        .unwrap_or_else(|e| panic!("expand: {e:?}"))
        .check(&Blocks::rules(), &Limits::declared())
        .unwrap_or_else(|e| panic!("check: {e:?}"))
}

/// The words left in the written layout (`{name}`; a message variable is `{$name}` and does not count).
fn words(layout: &Layout) -> Vec<String> {
    let mut out = Vec::new();
    write_layout(layout, Format::Toml, false, &mut out).expect("write");
    let text = String::from_utf8(out).expect("utf8");
    text.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(word, _)| word))
        .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_manager_fill_is_an_ordinary_description() {
    let layout = checked(MANAGER);
    assert_eq!(words(&layout), ["selected-list"]);
}

#[test]
fn a_manager_takes_every_list_block_of_its_word() {
    for list in ["grid", "table", "tile-grid", "tree"] {
        checked(&MANAGER.replace("\"grid\"", &format!("\"{list}\"")));
    }
}

#[test]
fn the_shower_fill_is_an_ordinary_description() {
    let layout = checked(SHOWER);
    assert_eq!(words(&layout), ["selected-list"]);
}

#[test]
fn a_shower_takes_every_shape() {
    for (many, one, scope) in [
        ("tile-grid", "lightbox", "all"),
        ("table", "text-view", "{selected-list}"),
        ("tree", "text-view", "{selected-list}"),
        ("tile-grid", "detail-page", "{selected-list}"),
        ("table", "field-groups", "{selected-list}"),
    ] {
        let fill = SHOWER
            .replace(
                "many-block = \"tile-grid\"",
                &format!("many-block = \"{many}\""),
            )
            .replace(
                "one-block = \"detail-page\"",
                &format!("one-block = \"{one}\""),
            )
            .replace(
                "one-scope = \"{selected-list}\"",
                &format!("one-scope = \"{scope}\""),
            );
        checked(&fill);
    }
}

#[test]
fn the_sample_section_of_a_fill_gives_every_source_its_data() {
    for fill in [MANAGER, SHOWER] {
        let layout = checked(fill);
        let sample = layout.doc().sample.clone();
        let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
            .unwrap_or_else(|e| panic!("wishes: {e:?}"));
        let sources: Vec<u32> = specs.iter().map(|s| s.source).collect();
        assert_eq!(sources, [1, 2]);
        for spec in specs {
            spec.build()
                .unwrap_or_else(|e| panic!("{}: {e:?}", spec.source));
        }
    }
}
