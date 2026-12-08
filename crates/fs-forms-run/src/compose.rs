//! The plan becomes a tree of nodes: a block that is drawn, a part that is locked with its codes, an empty page. Pure: no window,
//! no clock, no I/O, so every rule of the host is testable without Blinc.
//!
//! A frontend node (`PlaceNode::Frontend`) is a node of the tree like a block: [`Node::Frontend`] says which frontend is placed where and
//! how (panel or window). The tree stays pure; the owner of the open frontends (`HostWindows`) opens the child, composes ITS plan
//! the same way (the recursion) and puts the child's page into the place of the panel.
//!
//! Pattern: Interpreter (plan in, tree out) with the catalog asked for every block (Abstract Factory seen from the host: it never
//! picks, it only asks whether the chosen block is built). Nothing is dropped: every lock of the plan is in the tree.

use crate::form_at::SourceId;
use crate::view::PlaceText;
use fs_forms_bind::BindCode;

use crate::catalog::Catalog;
use crate::frame_run::run_of;
use crate::place_info::PlaceInfo;
use crate::view::{Coded, EmbedView, PageView, PlaceView, View};

/// How the window stands (the host's own states of the plan, `Teilweise` and so on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostState {
    /// Everything is drawn.
    Ready,
    /// At least one part is locked, refused or unavailable (never a mere notice); the rest runs.
    Partial,
    /// Nothing can be drawn; the window shows the notices only.
    Refused,
}

/// One part of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// A block that is built, in its place.
    Block {
        /// The placement.
        place: String,
        /// The element id of the placement (what an `[[action]]` names with `at`).
        elem: String,
        /// The block the catalog chose.
        block: String,
        /// The source that feeds the placement.
        source: SourceId,
        /// Locks of single slots (the block shows them itself).
        slot_locks: Vec<Coded>,
        /// The words of the placement's title, if there are any.
        title: Option<String>,
        /// The words below the title.
        text: Option<PlaceText>,
        /// `view=` and `variant=` of the placement.
        info: PlaceInfo,
    },
    /// A frontend placed here (the child is opened by the owner; a window-mode node draws nothing in this tree).
    Frontend {
        /// The placement.
        place: String,
        /// What is placed.
        embed: EmbedView,
    },
    /// A frame this host runs (`frame_run`), with the nodes of its places.
    Frame {
        /// The placement.
        place: String,
        /// The element id of the frame.
        elem: String,
        /// The frame.
        frame: String,
        /// Its settings.
        info: PlaceInfo,
        /// What stands in it.
        children: Vec<Node>,
    },
    /// A part that is not drawn: a `partial-notice` with every code. `place` is `None` for the page itself.
    Locked {
        /// The placement, if the lock is of one.
        place: Option<String>,
        /// Every code.
        codes: Vec<Coded>,
    },
    /// A page without placements.
    Empty {
        /// The page.
        page: String,
    },
}

impl Node {
    /// This node and everything inside it, a frame before its children.
    pub(crate) fn walk(&self) -> Vec<&Node> {
        let mut out = vec![self];
        if let Self::Frame { children, .. } = self {
            out.extend(children.iter().flat_map(Node::walk));
        }
        out
    }
}

/// One screen: a page and its parts, in Tab order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenTree {
    /// The page.
    pub page: String,
    /// The frame block.
    pub frame: String,
    /// The parts in `seq` order.
    pub nodes: Vec<Node>,
}

/// The whole window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition {
    /// The state.
    pub state: HostState,
    /// The screens in `seq` order.
    pub screens: Vec<ScreenTree>,
    /// The parts that are really lacking (not reachable, not allowed, no module or command): their names, once each; `""` = the
    /// window itself (a notice). A part that is only empty is never in it. Empty = nothing lacks.
    pub lacking: Vec<String>,
    /// Notices of the window (from the plan, and the host's own).
    pub notices: Vec<Coded>,
}

/// Why a block is not drawn: the catalog does not know it, or this build has no drawing for it yet.
fn not_built(block: &str, catalog: &dyn Catalog) -> Coded {
    let code = if catalog.known(block) {
        "host-error-block-not-built"
    } else {
        "host-error-block-unknown"
    };
    Coded::new(code).with("block", block)
}

/// The nodes of the places that stand in `inside` (`None` = of the page), each frame with its own.
fn nodes_of(page: &PageView, inside: Option<&str>, catalog: &dyn Catalog) -> Vec<Node> {
    let mut places: Vec<_> = page
        .places
        .iter()
        .filter(|p| p.inside.as_deref() == inside)
        .collect();
    places.sort_by_key(|p| p.seq); // stable: equal positions keep the order of the plan; Tab order = `seq`
    places
        .into_iter()
        .map(|p| node_of(page, p, catalog))
        .collect()
}

fn node_of(page: &PageView, p: &PlaceView, catalog: &dyn Catalog) -> Node {
    let place = p.place.clone();
    if !p.locks.is_empty() {
        Node::Locked {
            place: Some(place),
            codes: p.locks.clone(),
        }
    } else if let Some(embed) = &p.embed {
        Node::Frontend {
            place,
            embed: embed.clone(),
        }
    } else if !catalog.draws(&p.block) {
        Node::Locked {
            place: Some(place),
            codes: vec![not_built(&p.block, catalog)],
        }
    } else if run_of(&p.block).builds() {
        Node::Frame {
            place,
            elem: p.elem.clone(),
            frame: p.block.clone(),
            info: p.info.clone(),
            children: nodes_of(page, Some(&p.elem), catalog),
        }
    } else {
        Node::Block {
            place,
            elem: p.elem.clone(),
            block: p.block.clone(),
            source: p.source,
            slot_locks: p.slot_locks.clone(),
            title: p.title.clone(),
            text: p.text.clone(),
            info: p.info.clone(),
        }
    }
}

fn screen(page: &PageView, catalog: &dyn Catalog) -> ScreenTree {
    let mut nodes = Vec::new();
    if !page.locks.is_empty() {
        nodes.push(Node::Locked {
            place: None,
            codes: page.locks.clone(),
        });
    }
    if !catalog.built(&page.frame) {
        nodes.push(Node::Locked {
            place: None,
            codes: vec![not_built(&page.frame, catalog)],
        });
    }
    nodes.extend(nodes_of(page, None, catalog));
    if nodes.is_empty() {
        nodes.push(Node::Empty {
            page: page.page.clone(),
        });
    }
    ScreenTree {
        page: page.page.clone(),
        frame: page.frame.clone(),
        nodes,
    }
}

/// Whether a code only says "there is nothing here" (an empty page): that is no lack of a command or a module.
fn only_empty(c: &Coded) -> bool {
    let empty = BindCode::PageEmpty.key();
    c.code == empty || c.params.iter().any(|(k, v)| k == "cause" && *v == empty)
}

/// The names of the parts that really lack something: a placement with a lock of a slot, a part that is locked for another reason
/// than being empty (not reachable, not allowed, no module, block not built). An empty page or an empty part never counts.
/// A notice of the window is no lack: it stays a line of its own.
///
/// Pattern: Specification (one predicate "really lacks", asked of every node).
fn lacking_of(screens: &[ScreenTree]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in screens {
        for n in s.nodes.iter().flat_map(Node::walk) {
            let name = match n {
                Node::Block {
                    place, slot_locks, ..
                } if !slot_locks.is_empty() => place.clone(),
                Node::Locked { place, codes } if !codes.iter().all(only_empty) => {
                    place.clone().unwrap_or_else(|| s.page.clone())
                }
                _ => continue,
            };
            if !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// Put the plan together. Never fails, never panics; a part that cannot be drawn is a `Locked` node with the reason.
#[must_use]
pub fn compose(view: &View, catalog: &dyn Catalog) -> Composition {
    let mut pages: Vec<_> = view.pages.iter().collect();
    pages.sort_by_key(|p| p.seq);
    let screens: Vec<ScreenTree> = pages.into_iter().map(|p| screen(p, catalog)).collect();
    let mut notices = view.notices.clone();
    if screens.is_empty() {
        notices.push(Coded::new("host-error-no-pages"));
    }
    let drawn = screens
        .iter()
        .flat_map(|s| &s.nodes)
        .flat_map(Node::walk)
        .any(|n| matches!(n, Node::Block { .. } | Node::Frontend { .. }));
    let lacking = lacking_of(&screens);
    let state = match (drawn, lacking.is_empty()) {
        (true, true) => HostState::Ready,
        (true, false) => HostState::Partial,
        (false, _) => HostState::Refused,
    };
    Composition {
        state,
        screens,
        lacking,
        notices,
    }
}
