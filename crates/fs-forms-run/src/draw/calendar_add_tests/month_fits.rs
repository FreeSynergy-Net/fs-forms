//! The month under the calendar `select` (`C-F1-monat.toml`): the six weeks end inside the page, the grid takes only the height
//! that is left below what stands above it.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components::blinc::layout::prelude::RenderTree;
use fs_components_app::Surface as _;
use fs_components_widgets::states;
use fs_components_words::Localized as _;

use super::{records, window_over};
use crate::form_data::FormRow;
use crate::page::Page;
use crate::write::fixture::FakeWriter;

/// The height of the page in a window of 1200 x 800 (below the menu bar, above the status line).
const HIGH: f32 = 728.0;

#[test]
fn the_six_weeks_of_the_month_end_inside_the_page() {
    fs_components::blinc::theme::ThemeState::init_default();
    crate::draw::mounts::tabs_tests::toolkit();
    let mut data = records(&Arc::new(FakeWriter::default()));
    data.forms[0].rows = vec![FormRow::of(
        "urn:uuid:one",
        &[
            ("title", "Dentist"),
            ("start", "2026-12-08T09:00:00Z"),
            ("end", "2026-12-08T10:00:00Z"),
        ],
    )];
    let (ctx, comp) = window_over(data, "calendar-month");
    let parts = crate::parts::parts_with(
        &crate::words::words(&ctx.locale),
        &comp.screens[0].nodes,
        &crate::panel::Panels::default(),
    );
    // the main area alone: the small month of the side strip has the same id
    let page = Page {
        labels: states::Labels::for_locale(&ctx.locale),
        ctx,
        empty: String::new(),
        frame: "workbench".into(),
        parts: parts.into_iter().filter(|p| p.place() != "side").collect(),
    };
    let element = page.build(980.0, HIGH);
    let mut tree = RenderTree::from_element(&element);
    tree.compute_layout(980.0, HIGH);
    let month = tree.query_by_id("cal-month").expect("the month");
    let at = tree.get_absolute_bounds(month).expect("its bounds");
    assert!(
        at.y > 100.0,
        "the select and the toolbar stand above: {at:?}"
    );
    assert!(
        at.y + at.height <= HIGH - 24.0,
        "the last week is below the page: {at:?}"
    );
}
