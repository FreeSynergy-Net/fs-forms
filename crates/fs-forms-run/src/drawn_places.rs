//! THE walk over the place tree of a page as the host draws it: a frame that its object (`frame_run`) does not run - not built, or
//! locked as described - is visited itself, what is inside it is not. Everything that lists, feeds or binds placed blocks goes this
//! way, so nothing is read or offered for a block nobody sees.
//!
//! Pattern: Visitor over the Composite (`PlaceNode`); the descent is decided by the Strategy of the frame, asked here and nowhere else.

use fs_forms_layout::{BlockDoc, ElemId, Item, PageDoc, PlaceNode};

use crate::frame_run::run_of;
use crate::view::Coded;

/// What [`walk`] calls for every node.
type Visit<'a, 'v, K> = dyn FnMut(&'a Item<PlaceNode>, Option<&K>, Vec<Coded>) -> K + 'v;

/// Visits `nodes` in document order, a frame before its children. `visit` gets the node, what it returned for the frame around it
/// (`inside`) and why the node, being a frame, is not run (empty for every other node).
pub(crate) fn walk<'a, K>(
    nodes: &'a [Item<PlaceNode>],
    inside: Option<&K>,
    visit: &mut Visit<'a, '_, K>,
) {
    for node in nodes {
        let (locks, children) = match &node.v {
            PlaceNode::Frame(f) => {
                let locks = run_of(&f.frame).locks(f);
                let children = locks.is_empty().then_some(&f.children);
                (locks, children)
            }
            _ => (Vec::new(), None),
        };
        let key = visit(node, inside, locks);
        if let Some(children) = children {
            walk(children, Some(&key), visit);
        }
    }
}

/// The blocks of `page` that are drawn, each with its element id: the flat list of format 2, then those of the tree.
pub(crate) fn blocks(page: &PageDoc) -> Vec<(Option<&ElemId>, &BlockDoc)> {
    let mut out: Vec<_> = page
        .blocks
        .iter()
        .map(|b| (b.elem.as_ref(), &b.v))
        .collect();
    walk::<()>(&page.places, None, &mut |node, _, _| {
        if let PlaceNode::Block(b) = &node.v {
            out.push((node.elem.as_ref(), b));
        }
    });
    out
}

/// The element ids of the blocks of `page` that are placed but not drawn.
pub(crate) fn hidden(page: &PageDoc) -> Vec<&str> {
    let drawn: Vec<_> = blocks(page).into_iter().filter_map(|b| b.0).collect();
    page.leaves()
        .filter_map(|l| l.elem.as_ref())
        .filter(|e| !drawn.contains(e))
        .map(ElemId::as_str)
        .collect()
}
