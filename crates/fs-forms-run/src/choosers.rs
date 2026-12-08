//! The places of a description whose component reports what the reader chose, and the name each one chooses in: the switch `scope` of
//! the place, the same the component asks (`PlaceInfo::scope_name`). `selected-list` and the menu lines of a selection are answered
//! from this one list. WHICH component reports is said by the block contract (key `reports`): no list of block names stands here.
//!
//! Pattern: Repository (read once from the drawn places of the layout, asked by source).

use fs_forms_layout::Layout;

use crate::form_at::SourceId;

/// The one rule of rank of the host: a `select` is made for choosing and is asked first; then the other reporting places. Within a
/// rank in document order.
const ASKED_FIRST: &str = "select";

/// One place that reports a choice.
struct Chooser {
    /// The source whose records the reader chooses among.
    shows: SourceId,
    /// The name the choice goes into.
    name: String,
}

/// The places of a layout that report a choice, the one asked first in front.
pub(crate) struct Choosers(Vec<Chooser>);

impl Choosers {
    /// Those of `layout`.
    pub(crate) fn of(layout: &Layout) -> Self {
        let doc = layout.doc();
        let drawn: Vec<_> = doc
            .pages
            .iter()
            .flat_map(|p| crate::drawn_places::blocks(&p.v))
            .map(|b| b.1)
            .collect();
        let mut reporting: Vec<_> = drawn
            .iter()
            .filter(|b| crate::blocks::reports_choice(&b.block))
            .collect();
        // a stable sort: the order of the document stays within a rank
        reporting.sort_by_key(|b| b.block != ASKED_FIRST);
        Self(
            reporting
                .into_iter()
                .map(|b| Chooser {
                    shows: SourceId::from_layout(doc.source_of(b)),
                    name: crate::place_info::from_doc(&b.set).scope_name().to_owned(),
                })
                .collect(),
        )
    }

    /// The name whose choice `follower` reads: of the first place that does not show the records of `follower` itself.
    pub(crate) fn followed_by(&self, follower: SourceId) -> Option<&str> {
        self.0
            .iter()
            .find(|c| c.shows != follower)
            .map(|c| c.name.as_str())
    }

    /// The name the choice among the records of `source` goes into; `None` = no place lets the reader choose among them.
    pub(crate) fn over(&self, source: SourceId) -> Option<&str> {
        self.0
            .iter()
            .find(|c| c.shows == source)
            .map(|c| c.name.as_str())
    }
}
