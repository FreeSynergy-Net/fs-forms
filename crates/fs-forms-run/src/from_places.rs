//! The places of one page as the host draws them: the tree of the description as a FLAT list, each child of a frame naming its frame
//! (`inside`), so the passes over the places (checks, locks, menus) need no walk of their own.
//!
//! Which frames are descended into is the walk of `drawn_places`. A frame that cannot be run is a place with the lock that says why
//! (`host-notice-frame-not-built{frame}` for one without an object); what is inside it is then not listed. Nothing is dropped without
//! a word.
//!
//! Pattern: Adapter over the Composite (`PlaceNode` in, the flat `PlaceView` out).

use fs_forms_layout::{EmbedDoc, FrameDoc, Item, Layout, PageDoc, PlaceNode, Placement, Shown};

use crate::drawn_places;
use crate::form_at::SourceId;
use crate::place_info::PlaceInfo;
use crate::view::PlaceText;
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

/// The places of `page`: first the flat list of format 2 (stores and wire still fill it), then the tree, a frame before its children.
pub(crate) fn place_views(layout: &Layout, page: &PageDoc, lang: &str) -> Vec<PlaceView> {
    let mut out = Vec::new();
    for b in &page.blocks {
        let seq = seq_of(&out);
        out.push(block_view(layout, &b.v, b.elem.as_ref(), seq, lang));
    }
    walk(layout, &page.places, lang, &mut out);
    out
}

fn seq_of(out: &[PlaceView]) -> u32 {
    u32::try_from(out.len()).unwrap_or(u32::MAX)
}

/// The views of the tree, by the walk of what is drawn (`drawn_places`): a child names the view of its frame.
fn walk(layout: &Layout, nodes: &[Item<PlaceNode>], lang: &str, out: &mut Vec<PlaceView>) {
    drawn_places::walk::<String>(nodes, None, &mut |n, inside, locks| {
        let seq = seq_of(out);
        let elem = n.elem.as_ref().map(fs_forms_layout::ElemId::as_str);
        let mut view = match &n.v {
            PlaceNode::Block(b) => block_view(layout, b, n.elem.as_ref(), seq, lang),
            PlaceNode::Frame(f) => frame_view(layout, f, (elem, locks), seq, lang),
            PlaceNode::Frontend(e) => embed_view(e, elem, seq),
            // a kind of node this host does not know: said, never skipped
            _ => unknown_view(elem, seq),
        };
        view.inside = inside.cloned();
        let key = view.elem.clone();
        out.push(view);
        key
    });
}

/// A frame: its settings as the info of the place, the locks the walk asked of its object. Its element id names it to its children; a frame without one
/// gets one made of its position.
fn frame_view(
    layout: &Layout,
    f: &FrameDoc,
    (elem, locks): (Option<&str>, Vec<Coded>),
    seq: u32,
    lang: &str,
) -> PlaceView {
    PlaceView {
        place: f.place.clone(),
        seq,
        block: f.frame.clone(),
        title: None,
        text: None,
        source: SourceId::UNSAID,
        locks,
        slot_locks: Vec::new(),
        info: words_said(layout, crate::place_info::from_doc(&f.set), lang),
        elem: elem.map_or_else(|| format!("frame#{seq}"), str::to_owned),
        embed: None,
        inside: None,
    }
}

fn unknown_view(elem: Option<&str>, seq: u32) -> PlaceView {
    PlaceView {
        place: String::new(),
        seq,
        block: String::new(),
        title: None,
        text: None,
        source: SourceId::UNSAID,
        locks: vec![Coded::new("host-notice-frame-not-built").with("frame", "?")],
        slot_locks: Vec::new(),
        info: PlaceInfo::default(),
        elem: elem.unwrap_or_default().to_owned(),
        embed: None,
        inside: None,
    }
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
        text: b
            .text_key
            .as_deref()
            .map(|k| PlaceText::new(text(layout, k, lang))),
        locks: Vec::new(),
        slot_locks: Vec::new(),
        info: words_said(layout, crate::place_info::from_doc(&b.set), lang),
        embed: None,
        inside: None,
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
        text: None,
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
        inside: None,
    }
}
