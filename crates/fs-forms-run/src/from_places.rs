//! The places of one page as the host draws them today: ONE level (A5 F6, "the picture stays the same").
//!
//! A block at depth 1 is a [`PlaceView`] like before. A frame at depth 1 is not built yet: it becomes a place that carries the
//! lock `host-notice-frame-not-built{frame}` (the window draws a `partial-notice`, state `partial`); the blocks inside it are
//! not drawn, and the notice names the frame. Nothing is dropped without a word.
//!
//! Pattern: Adapter over the Composite (`PlaceNode` in, the flat `PlaceView` out) with an explicit "not built" arm.

use fs_forms_layout::{EmbedDoc, Layout, PageDoc, PlaceNode, Placement, Shown};

use crate::form_at::SourceId;
use crate::place_info::PlaceInfo;
use crate::view::{Coded, EmbedView, PlaceView};

fn text(layout: &Layout, key: &str, lang: &str) -> String {
    let find = |l: &str| {
        layout
            .doc()
            .messages
            .iter()
            .find(|m| m.v.key == key && m.v.lang == l)
            .map(|m| m.v.message.clone())
    };
    find(lang)
        .or_else(|| find("en"))
        .unwrap_or_else(|| key.to_owned())
}

/// The depth-1 places of `page`: first the flat list of format 2 (stores and wire still fill it), then the tree.
pub(crate) fn place_views(layout: &Layout, page: &PageDoc, lang: &str) -> Vec<PlaceView> {
    let mut out = Vec::new();
    let mut seq = 0u32;
    let mut next = || {
        seq += 1;
        seq - 1
    };
    for b in &page.blocks {
        out.push(block_view(layout, &b.v, b.elem.as_ref(), next(), lang));
    }
    for n in &page.places {
        out.push(match &n.v {
            PlaceNode::Block(b) => block_view(layout, b, n.elem.as_ref(), next(), lang),
            PlaceNode::Frame(f) => PlaceView {
                place: f.place.clone(),
                seq: next(),
                block: f.frame.clone(),
                title: None,
                source: SourceId::UNSAID,
                locks: vec![Coded::new("host-notice-frame-not-built").with("frame", &f.frame)],
                slot_locks: Vec::new(),
                info: PlaceInfo::default(),
                elem: n
                    .elem
                    .as_ref()
                    .map_or_else(String::new, |e| e.as_str().to_owned()),
                embed: None,
            },
            PlaceNode::Frontend(e) => embed_view(
                e,
                n.elem.as_ref().map(fs_forms_layout::ElemId::as_str),
                next(),
            ),
            // a kind of node this host does not know: said, never skipped
            _ => PlaceView {
                place: String::new(),
                seq: next(),
                block: String::new(),
                title: None,
                source: SourceId::UNSAID,
                locks: vec![Coded::new("host-notice-frame-not-built").with("frame", "?")],
                slot_locks: Vec::new(),
                info: PlaceInfo::default(),
                elem: n
                    .elem
                    .as_ref()
                    .map_or_else(String::new, |e| e.as_str().to_owned()),
                embed: None,
            },
        });
    }
    out
}

fn block_view(
    layout: &Layout,
    b: &fs_forms_layout::BlockDoc,
    elem: Option<&fs_forms_layout::ElemId>,
    seq: u32,
    lang: &str,
) -> PlaceView {
    PlaceView {
        elem: elem.map_or_else(String::new, |e| e.as_str().to_owned()),
        source: SourceId::from_layout(layout.doc().source_of(b)),
        place: b.place.clone(),
        seq,
        block: b.block.clone(),
        title: b.title_key.as_deref().map(|k| text(layout, k, lang)),
        locks: Vec::new(),
        slot_locks: Vec::new(),
        info: words_said(layout, crate::place_info::from_doc(&b.set), lang),
        embed: None,
    }
}

/// The option `what` of a placement is a message key of the description (`what = "board-what"`): the word it says in the language of the
/// reader replaces the key, so the component asks the window for a sentence and never gets a key (a key that names no message stays as
/// it is: the word itself). Only the host's own word chain and the module's texts were asked before, and neither knows a message of the
/// description, so the placeholder said "No board-what yet".
fn words_said(layout: &Layout, mut info: PlaceInfo, lang: &str) -> PlaceInfo {
    if let Some(key) = info.options.get("what").cloned() {
        info.options
            .insert("what".to_owned(), text(layout, &key, lang));
    }
    info
}

/// A frontend node: the host does not draw it, the owner of the open frontends opens it (panel here, or a window of its own).
fn embed_view(e: &EmbedDoc, elem: Option<&str>, seq: u32) -> PlaceView {
    PlaceView {
        place: e.place.clone(),
        seq,
        block: "frontend".to_owned(),
        source: SourceId::UNSAID,
        title: None,
        locks: Vec::new(),
        slot_locks: Vec::new(),
        info: PlaceInfo::default(),
        elem: elem.unwrap_or_default().to_owned(),
        embed: Some(EmbedView {
            elem: elem.unwrap_or(&e.place).to_owned(),
            key: e.key.clone(),
            panel: e.mode == Placement::Panel,
            on_open: e.shown == Shown::OnOpen,
            scope_from: e.scope_from.as_ref().map(|i| i.as_str().to_owned()),
        }),
    }
}
