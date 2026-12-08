//! The empty month as it is shipped (`C-F1-monat.toml`), in a real window without a screen: appointments none, two calendars. The
//! state says its sentence AND its hint (the `text` of the place) and offers the button that makes the first appointment, which needs
//! a chosen calendar (`event.create` has the `context` `calendars`; the `select` of the page chooses the first at its start). Where the
//! machine has no graphics adapter the tests say so and end green. `FS_PICTURE_OUT=<dir>` keeps the picture.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components::blinc::layout::prelude::RenderTree;
use fs_components_app::replay::parse;
use fs_components_words::Locale;

use super::calendar_add_tests::records;
use crate::FileLink;
use crate::write::fixture::FakeWriter;

const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";

/// The window of the empty month.
fn month() -> fs_components_app::AppWidget {
    let dir = format!("{}/../../forms/calendar", env!("CARGO_MANIFEST_DIR"));
    let loaded = FileLink::new(dir, "de")
        .load("", "calendar-month")
        .expect("the description");
    let locale = Locale::from_posix("de").expect("a locale");
    let comp = crate::compose::compose(&loaded.view, &crate::Blocks);
    crate::window::window_parts(
        &crate::words::words(&locale),
        &locale,
        &loaded.view,
        &comp,
        Arc::new(records(&Arc::new(FakeWriter::default()))),
        Arc::new(crate::style::StyleCell::default()),
        (
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    )
    .expect("a window")
    .0
}

/// Whether the window of the empty month has the element `id` once it has come to rest; `None` = no graphics adapter here.
fn has(id: &str) -> Option<bool> {
    let widget = month();
    let plan = parse(&format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":{{"{ELEMENT}":"{id}"}},"x":0,"y":0}}]}}]}}"#
    ))
    .expect("a plan");
    let keep = std::env::var("FS_PICTURE_OUT").ok();
    let dir = keep
        .clone()
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let out = dir.join(format!("empty-month-{}-{id}.png", std::process::id()));
    let got = crate::steps::play(&widget, &plan, (1200, 800), &out, 2, 1);
    if keep.is_none() {
        let _ = std::fs::remove_file(&out);
    }
    match got {
        Ok(()) => Some(true),
        Err((m, _)) if m.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({m})");
            None
        }
        Err((_, 2)) => Some(false),
        Err((m, c)) => panic!("{m} ({c})"),
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_empty_month_says_its_hint_below_its_title() {
    let Some(title) = has("empty-state-title") else {
        return;
    };
    assert!(title, "the empty state is drawn");
    assert_eq!(
        has("empty-state-text"),
        Some(true),
        "the `text` of the place"
    );
}

#[test]
fn the_empty_month_offers_the_first_appointment_in_its_very_first_drawing() {
    // what a picture run and the first frame of a window see: no second build has happened yet
    fs_components::blinc::theme::ThemeState::init_default();
    crate::draw::mounts::tabs_tests::toolkit();
    let element = month().build(1200.0, 800.0);
    let tree = RenderTree::from_element(&element);
    assert!(
        tree.query_by_id("empty-state-title").is_some(),
        "the empty state is drawn"
    );
    assert!(
        tree.query_by_id("empty-state-action").is_some(),
        "the create button"
    );
}
