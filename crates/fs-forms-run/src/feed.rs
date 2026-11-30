//! What the host reads for each `[[source]]` of the description (a [`Want`]) and which source feeds which block (a [`Feed`]): the
//! assignment of data is by (source, form, type), never by the form name alone, because a module may declare the same form twice
//! (`rows@1.0.0` for `Lane` and for `Task`).
//!
//! Pattern: Value objects read from the layout (the plan of the description in, plain lists out); no decision is made here.

use fs_forms_layout::{BlockDoc, Layout, PageDoc, PlaceNode};

use crate::view::Coded;

/// One source of the description as the host reads it: the contract range, the data type and the scope. `all` and `selected-list` are
/// words of the host and mean no scope (`""`); any other scope goes WORD FOR WORD to the module (`lanes:assignee`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    /// The number of the source (counts from 1, as `source` of a block and a binding).
    pub n: u32,
    /// The contract range (`planning@>=0.0.1, <0.1.0`).
    pub range: String,
    /// The data type the records of this source have (`Task`, `Lane`).
    pub data_type: String,
    /// The scope for `FormSource.page` and `watch`; `""` = all.
    pub scope: String,
    /// The names of the forms the blocks fed by this source draw (`rows`, `single-record`: the catalog of the block says it). A module
    /// offers several forms of one type with different scopes (a list takes `all`, one record takes an id): a source is read only in
    /// these, never in every form of its type. Empty = no block names the source (heads, sample), no restriction.
    pub forms: Vec<String>,
}

/// The heads of a grouping: the records of another source are the groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadsRef {
    /// The source that gives the heads.
    pub source: u32,
    /// Its data type.
    pub data_type: String,
    /// The channel the cards are grouped by (`assignee`).
    pub grouping: String,
}

/// The data one block is fed with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feed {
    /// The block of the catalog.
    pub block: String,
    /// The source of its records (counts from 1; `0` = none named).
    pub source: u32,
    /// The data type of that source (`""` = none named).
    pub data_type: String,
    /// The source of the heads of a grouping, when a binding names one.
    pub heads: Option<HeadsRef>,
    /// The locks of single slots of this place (the plan of `fs-forms-bind` says why a slot is shut, e.g. the lane list).
    pub slot_locks: Vec<Coded>,
}

/// The names of the forms the blocks fed by source `n` draw, sorted, each once.
fn forms_fed_by(layout: &Layout, n: u32) -> Vec<String> {
    let doc = layout.doc();
    let mut names: Vec<String> = doc
        .pages
        .iter()
        .flat_map(|p| blocks_of(&p.v))
        .filter(|b| doc.source_of(b) == n)
        .flat_map(|b| crate::blocks::forms_of(&b.block))
        .map(|f| f.name().to_owned())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// What to read for every source of `layout`, in order.
#[must_use]
pub fn wants_of(layout: &Layout) -> Vec<Want> {
    layout
        .doc()
        .sources
        .iter()
        .zip(1u32..)
        .map(|(s, n)| Want {
            n,
            range: s.v.range.clone(),
            data_type: s.v.data_type.clone(),
            scope: s.v.scope.as_ref().map_or_else(String::new, host_text),
            forms: forms_fed_by(layout, n),
        })
        .collect()
}

/// The text the module is given: the host words mean "no scope".
fn host_text(scope: &fs_forms_layout::SourceScope) -> String {
    match scope.text() {
        "all" | "selected-list" => String::new(),
        other => other.to_owned(),
    }
}

fn blocks_of(page: &PageDoc) -> Vec<&BlockDoc> {
    let flat = page.blocks.iter().map(|b| &b.v);
    let tree = page.places.iter().filter_map(|n| match &n.v {
        PlaceNode::Block(b) => Some(b),
        _ => None,
    });
    flat.chain(tree).collect()
}

/// Which source feeds which block (the blocks of the first level, as the host draws them).
#[must_use]
pub fn feeds_of(layout: &Layout) -> Vec<Feed> {
    let doc = layout.doc();
    let type_of = |n: u32| doc.source_type(n).map(str::to_owned);
    doc.pages
        .iter()
        .flat_map(|p| blocks_of(&p.v))
        .map(|b| {
            let source = doc.source_of(b);
            let heads = doc.heads_of(b).map(|(h, g)| HeadsRef {
                source: h,
                data_type: type_of(h).unwrap_or_default(),
                grouping: g.to_owned(),
            });
            Feed {
                block: b.block.clone(),
                source,
                data_type: type_of(source).unwrap_or_default(),
                heads,
                slot_locks: Vec::new(),
            }
        })
        .collect()
}
