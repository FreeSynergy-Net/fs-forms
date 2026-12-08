//! Every view of `fs-components` this host holds belongs to a block of the catalog.
//!
//! Pattern: Specification (over every view).

use super::all_views;

#[test]
fn every_view_is_the_widget_of_a_block_of_the_catalog() {
    for view in all_views() {
        assert!(
            crate::blocks::names_widget(view.widget()),
            "view {} matches no widget in the catalog",
            view.widget()
        );
    }
}
