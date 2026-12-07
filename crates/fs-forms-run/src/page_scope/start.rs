//! The first choice of a page: a `select` with several records and nothing chosen stands on the FIRST of them when the page starts,
//! so the sources behind `selected-list` read one record and a `context-bound` parameter has a value. The component takes a choice
//! that is already in the page scope; with several options and an empty scope it chooses nothing by itself.
//!
//! Once per page and scope, at the first reading that has records: what happens to a choice later (it was deleted, it was cleared) is
//! the component's `after-removal`, never chosen over by the host.
//!
//! Pattern: none (one rule of the host over the port `PageScope`); a second way to start would make it a Strategy, as the attribute
//! of the component would then be (`at-start`, a card for fs-components).

use std::sync::PoisonError;

use fs_components_core::form_read::FormInput;
use fs_components_core::page_scope::PageScope;
use fs_components_core::states::Load;

use super::HostScope;
use crate::place_info::PlaceInfo;

impl HostScope {
    /// Called with what the `select` at `place` was just given. It then follows the choice through its listener of the scope.
    pub(crate) fn start_choice(&self, place: &PlaceInfo, input: &FormInput) {
        // with `multiple` the choice is no page scope; while the source is read (or failed) there is no answer yet
        if place.options.get("multiple").is_some_and(|v| v == "true")
            || matches!(input.load, Load::Loading | Load::Failed(_))
        {
            return;
        }
        let Some(first) = input.rows.first() else {
            return;
        };
        // the name the component takes when the placement names none
        let scope = place.options.get("scope").map_or("all", String::as_str);
        let new = self
            .started
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(scope.to_owned());
        // the lock is gone before the listeners run: they may draw and come back here
        if new && self.chosen(scope).is_none() {
            self.choose(scope, Some(&first.key));
        }
    }
}
