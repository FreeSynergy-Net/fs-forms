//! The places of a description whose component reports what the reader chose, and the name each one chooses in: the switch `scope` of
//! the place, the same the component asks (`PlaceInfo::scope_name`). `selected-list` and the menu lines of a selection are answered
//! from this one list.
//!
//! Pattern: Repository (read once from the drawn places of the layout, asked by source).

use fs_forms_layout::Layout;

use crate::form_at::SourceId;

/// The blocks whose component reports a choice, by rank: a `select` is asked first, then the lists; within a rank in document order.
const REPORTING: [&[&str]; 2] = [&["select"], &["grid", "table", "tree", "tile-grid"]];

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
        let ranked = REPORTING
            .iter()
            .flat_map(|rank| drawn.iter().filter(|b| rank.contains(&b.block.as_str())));
        Self(
            ranked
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
