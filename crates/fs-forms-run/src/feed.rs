//! What the host reads for each `[[source]]` of the description (a [`Want`]) and which source feeds which block (a [`Feed`]): the
//! assignment of data is by (source, form, type), never by the form name alone, because a module may declare the same form twice
//! (`rows@1.0.0` for `Lane` and for `Task`).
//!
//! Pattern: Value objects read from the layout (the plan of the description in, plain lists out); no decision is made here.

use fs_forms_layout::{BlockDoc, Layout, PageDoc, PlaceNode};
use fs_types::{BasicValue, Reference};

use crate::view::Coded;

/// One source of the description as the host reads it: the contract range, the data type and the scope. `all`, `selected-list` and
/// `opened` are words of the host and mean no scope (`""`) until the host puts a record in; any other scope goes WORD FOR WORD to the module (`lanes:assignee`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    /// The number of the source (counts from 1, as `source` of a block and a binding).
    pub n: u32,
    /// The contract range (`planning@>=0.0.1, <0.1.0`).
    pub range: String,
    /// The data type the records of this source have (`Task`, `Lane`).
    pub data_type: String,
    /// The scope for `FormSource.page` and `watch`; `""` = all (a reader takes it as "everything"; for a source with a template ask [`Want::reads_nothing`] first).
    pub scope: String,
    /// The names of the forms the blocks fed by this source draw (`rows`, `single-record`: the catalog of the block says it). A module
    /// offers several forms of one type with different scopes (a list takes `all`, one record takes an id): a source is read only in
    /// these, never in every form of its type. Empty = no block names the source (heads, sample), no restriction.
    pub forms: Vec<String>,
    /// `selected-list`: the name of the scope the `select` of the page chooses in (the scope of the source that feeds it: `boards`); the
    /// host puts the IRI chosen there into `scope` ([`Want::scoped`]). `None` = the source does not follow a choice.
    pub follows: Option<String>,
    /// The raw scope text when it has braces: a template with the host word `{selected-list}` (`lanes:column:{selected-list}`, `scoped`
    /// puts the chosen IRI in its place, `follows` is set) or a slip (unknown word, open brace: said as a notice, `follows` is `None`,
    /// never filled). `None` = no braces (the plain word `selected-list` is the `follows` case alone). The word `opened` (plain or
    /// `{opened}`) is carried here too until [`Want::opened_with`] puts the id in, so a window opened without one reads nothing.
    /// Ask [`Want::reads_nothing`].
    pub template: Option<String>,
}

impl Want {
    /// `true` when the source must NOT be read: its scope is a template (or a slip) and no scope came out of it (nothing chosen yet, an
    /// unknown word, a broken text). Why a predicate: the scope `""` means "all" to a reader (`scope = "all"`, a plain `selected-list`
    /// with nothing chosen), so `""` alone cannot say "nothing". WHO asks: the one that reads the source (the starter, before the first
    /// read and on every `rescope`) must skip a source for which this is `true` instead of reading it with the scope `""`.
    #[must_use]
    pub fn reads_nothing(&self) -> bool {
        self.template.is_some() && self.scope.is_empty()
    }

    /// This want with the record the window was opened with (`--scope`): a source with the host word `opened` (or a template with
    /// `{opened}`) reads that record from the start. Without an id, and for every other source, it stays as it is: an `opened`
    /// source then reads nothing ([`Want::reads_nothing`]), never "all".
    #[must_use]
    pub fn opened_with(&self, id: Option<&Reference>) -> Self {
        let (Some(text), Some(id)) = (self.template.as_deref(), id) else {
            return self.clone();
        };
        // the text of the wire: the scope a module is asked with
        let id = id.canonical();
        let scope = if text == OPENED {
            id
        } else if crate::scope_template::is_of(text, OPENED) {
            crate::scope_template::fill(text, OPENED, &id)
        } else {
            return self.clone();
        };
        Self {
            scope,
            template: None,
            ..self.clone()
        }
    }

    /// This want with the scope the reader chose NOW: a source that follows a choice (`selected-list`) reads the chosen record, and
    /// nothing at all (`""`) while nothing is chosen; every other source stays as it is.
    #[must_use]
    pub fn scoped(&self, chosen: &dyn fs_components_core::page_scope::PageScope) -> Self {
        let Some(name) = &self.follows else {
            return self.clone();
        };
        let iri = chosen.chosen(name).unwrap_or_default();
        let scope = match &self.template {
            Some(t) if !iri.is_empty() => crate::scope_template::fill(t, SELECTED_LIST, &iri),
            Some(_) => String::new(),
            None => iri,
        };
        Self {
            scope,
            ..self.clone()
        }
    }
}

/// The heads of a grouping: the records of another source are the groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadsRef {
    /// The slot of the block the binding is at (`lanes`, `columns`): which use of heads it is.
    pub slot: String,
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
    /// The sources of the heads of a grouping, one per slot with heads that a binding names (`lanes`, `columns`).
    pub heads: Vec<HeadsRef>,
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

/// The scope the `select` of the page chooses in: the scope of the source that feeds it (`boards`); `None` = no select, or its source
/// has no scope of its own.
fn select_scope(layout: &Layout) -> Option<String> {
    let doc = layout.doc();
    doc.pages
        .iter()
        .flat_map(|p| blocks_of(&p.v))
        .filter(|b| b.block == "select")
        .find_map(|b| {
            let s = doc
                .sources
                .get(usize::try_from(doc.source_of(b)).ok()?.checked_sub(1)?)?;
            s.v.scope
                .as_ref()
                .map(|sc| sc.text().to_owned())
                .filter(|t| !is_host_word(t))
        })
}

/// The scope the source number `n` names (`boards`); `None` = no such source, no scope, a word of the host (`all`, `selected-list`,
/// `opened`) or a
/// template (`lanes:column:{selected-list}`: the raw text is no scope of a menu).
#[must_use]
pub fn source_scope(layout: &Layout, n: u32) -> Option<String> {
    let s = layout
        .doc()
        .sources
        .get(usize::try_from(n).ok()?.checked_sub(1)?)?;
    s.v.scope
        .as_ref()
        .map(|sc| sc.text().to_owned())
        .filter(|t| !is_host_word(t) && !crate::scope_template::has_braces(t))
}

/// What to read for every source of `layout`, in order.
#[must_use]
pub fn wants_of(layout: &Layout) -> Vec<Want> {
    let chosen_in = select_scope(layout);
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
            template: template_of(s.v.scope.as_ref()),
            forms: forms_fed_by(layout, n),
            follows: s
                .v
                .scope
                .as_ref()
                .filter(|sc| {
                    sc.text() == SELECTED_LIST
                        || crate::scope_template::is_of(sc.text(), SELECTED_LIST)
                })
                .and(chosen_in.clone()),
        })
        .collect()
}

/// The host word for "the record the reader chose in the `select` of the page".
pub const SELECTED_LIST: &str = "selected-list";

/// The host word for "the record the window was opened with" (`--scope`).
pub const OPENED: &str = "opened";

fn is_host_word(text: &str) -> bool {
    matches!(text, "all" | SELECTED_LIST | OPENED)
}

/// The raw text of a scope that has braces (a template, or a slip such as an unknown word that [`crate::scope_template::notices`]
/// says); `None` = no braces. A slip is carried too, so that [`Want::reads_nothing`] can tell it from `scope = "all"`.
fn template_of(scope: Option<&fs_forms_layout::SourceScope>) -> Option<String> {
    let text = scope?.text();
    (text == OPENED || crate::scope_template::has_braces(text)).then(|| text.to_owned())
}

/// The text the module is given: the host words mean "no scope"; a template is filled only by [`Want::scoped`].
fn host_text(scope: &fs_forms_layout::SourceScope) -> String {
    if is_host_word(scope.text()) || crate::scope_template::has_braces(scope.text()) {
        String::new()
    } else {
        scope.text().to_owned()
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
            let heads = crate::heads_use::HEADS_USES
                .iter()
                .filter_map(|u| {
                    doc.heads_of(b, u.slot()).map(|(h, g)| HeadsRef {
                        slot: u.slot().to_owned(),
                        source: h,
                        data_type: type_of(h).unwrap_or_default(),
                        grouping: g.to_owned(),
                    })
                })
                .collect();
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
