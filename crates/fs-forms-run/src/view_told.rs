//! What a [`View`] is told after it is made: records are connected, notices come once, places are found and locked. Callers say what
//! happened; they do not search the pages or the notices themselves.
//!
//! Pattern: Facade (the questions and changes of the view's own parts, on the view).

use crate::view::{Coded, PlaceView, View};

/// The notice of a view whose records nobody has connected yet.
const NO_PROVIDERS: &str = "host-notice-no-providers";

impl View {
    /// The notice "data sources are not connected": true for a view made from a description, until [`Self::providers_connected`].
    pub(crate) fn no_providers() -> Coded {
        Coded::new(NO_PROVIDERS)
    }

    /// Records are there (real, sample, or a source that says why not): "data sources are not connected" is no longer true.
    pub(crate) fn providers_connected(&mut self) {
        self.notices.retain(|n| n.code != NO_PROVIDERS);
    }

    /// Puts the notice into the window unless the very same one stands there.
    pub(crate) fn add_notice_once(&mut self, notice: Coded) {
        if !self.notices.contains(&notice) {
            self.notices.push(notice);
        }
    }

    /// The places of all pages, in order.
    pub(crate) fn places(&self) -> impl Iterator<Item = &PlaceView> {
        self.pages.iter().flat_map(|p| &p.places)
    }

    /// [`Self::places`], to change them.
    pub(crate) fn places_mut(&mut self) -> impl Iterator<Item = &mut PlaceView> {
        self.pages.iter_mut().flat_map(|p| &mut p.places)
    }

    /// The place with the element id `elem`; a place without an id is never meant.
    pub(crate) fn place_at(&self, elem: &str) -> Option<&PlaceView> {
        self.places().find(|p| !p.elem.is_empty() && p.elem == elem)
    }
}

#[cfg(test)]
mod tests {
    use crate::view::{Coded, PageView, PlaceView, View};

    fn place(elem: &str) -> PlaceView {
        PlaceView {
            place: "main".to_owned(),
            seq: 0,
            block: "board".to_owned(),
            source: crate::form_at::SourceId::UNSAID,
            title: None,
            text: None,
            locks: Vec::new(),
            slot_locks: Vec::new(),
            info: crate::place_info::PlaceInfo::default(),
            elem: elem.to_owned(),
            embed: None,
            inside: None,
        }
    }

    #[test]
    fn connecting_takes_only_the_no_providers_notice_and_a_notice_stands_once() {
        let mut view = View::default();
        view.add_notice_once(View::no_providers());
        view.add_notice_once(Coded::new("other").with("a", "1"));
        view.add_notice_once(Coded::new("other").with("a", "1"));
        view.add_notice_once(Coded::new("other").with("a", "2"));
        assert_eq!(view.notices.len(), 3);
        view.providers_connected();
        let left: Vec<&str> = view.notices.iter().map(|n| n.code.as_str()).collect();
        assert_eq!(left, ["other", "other"]);
    }

    #[test]
    fn a_place_without_an_id_is_never_found() {
        let mut view = View::default();
        view.pages.push(PageView {
            page: "p".to_owned(),
            seq: 0,
            frame: "single".to_owned(),
            locks: Vec::new(),
            places: vec![place(""), place("block:p/main")],
        });
        assert!(view.place_at("").is_none());
        assert_eq!(
            view.place_at("block:p/main").map(|p| p.elem.as_str()),
            Some("block:p/main")
        );
    }
}
