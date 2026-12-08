//! How the host runs the frames that stand INSIDE a page (a frame node of the place tree): one object per frame of the contract in one
//! registry, found by the frame name. A frame nobody registered hits the Null Object: it is said (`host-notice-frame-not-built`), its
//! children are neither placed nor drawn. The frames of the page itself (`workbench` ...) are not here: they are shells (`blocks`).
//!
//! Pattern: Strategy in a Registry ([`FrameRun`]) with a Null Object (`NotBuilt`); [`MountedFrame`] is the half that lives with a page.

use std::sync::{Arc, OnceLock};

use fs_components::blinc::layout::div::Div;
use fs_components_widgets::named_children::{Keyed, Registry};
use fs_forms_layout::{FrameDoc, Item, Layout, PlaceNode};

use crate::draw::Ctx;
use crate::parts::Part;
use crate::place_info::PlaceInfo;
use crate::view::Coded;

mod names_from;
mod split;
mod tabs;

/// A frame as it is drawn: its element id, its settings and its children as parts.
pub(crate) struct FramePart<'a> {
    pub elem: &'a str,
    pub info: &'a PlaceInfo,
    pub children: &'a [Part],
}

/// Draws a child of a frame into the given width and height, as the page draws a part. Owned: a frame whose panes are drawn again
/// by themselves (a moved divider) keeps it.
pub(crate) type DrawChild = Arc<dyn Fn(&Part, f32, f32) -> Div + Send + Sync>;

/// Pattern: Strategy in a Registry - how the host runs one frame of the contract; [`Keyed::key`] is the frame name.
pub(crate) trait FrameRun: Keyed + Send + Sync {
    /// Whether this host draws the frame.
    fn builds(&self) -> bool {
        true
    }

    /// Whether the frame fills what is left of the page (its panes scroll by themselves): what stands above takes from its height.
    fn fills(&self) -> bool {
        false
    }

    /// Why this frame as described cannot be run; with a lock its children are not placed.
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded>;

    /// What is said about settings of a frame that still runs.
    fn notices(&self, _frame: &FrameDoc) -> Vec<Coded> {
        Vec::new()
    }

    /// The style sheets the frame needs beside those of its children.
    fn styles(&self) -> String {
        String::new()
    }

    /// The frame for one page; `None` = nothing can be drawn.
    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Arc<dyn MountedFrame>>;
}

/// Pattern: Strategy - the mounted half of a [`FrameRun`]; it is kept over a rebuild of the page.
pub(crate) trait MountedFrame: Send + Sync {
    /// The frame in `width` x `height`; `child` draws one of its parts.
    fn draw(&self, frame: &FramePart<'_>, ctx: &Ctx, size: (f32, f32), child: &DrawChild) -> Div;
}

/// The Null Object: a frame this host has no object for.
struct NotBuilt;

impl Keyed for NotBuilt {
    fn key(&self) -> &'static str {
        ""
    }
}

impl FrameRun for NotBuilt {
    fn builds(&self) -> bool {
        false
    }

    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        vec![Coded::new("host-notice-frame-not-built").with("frame", &frame.frame)]
    }

    fn mount(&self, _frame: &FramePart<'_>, _ctx: &Ctx) -> Option<Arc<dyn MountedFrame>> {
        None
    }
}

/// Every frame there is: a new frame is a new object and one line here.
fn all() -> &'static Registry<dyn FrameRun> {
    static ALL: OnceLock<Registry<dyn FrameRun>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Registry<dyn FrameRun> = Registry::new();
        // a refusal (a key taken twice) would be a mistake of this list; the tests see it
        let _ = all.register(Box::new(tabs::TabsRun));
        let _ = all.register(Box::new(split::SplitRun));
        all
    })
}

/// The object of the frame `name`, or the Null Object.
pub(crate) fn run_of(name: &str) -> &'static dyn FrameRun {
    all().get(name).unwrap_or(&NotBuilt)
}

/// Whether the part is a frame that fills what is left of the page.
pub(crate) fn fills(part: &Part) -> bool {
    matches!(part, Part::Frame { frame, .. } if run_of(frame).fills())
}

/// What the frames of `layout` say about their settings.
pub(crate) fn notices(layout: &Layout) -> Vec<Coded> {
    fn walk(nodes: &[Item<PlaceNode>], out: &mut Vec<Coded>) {
        for node in nodes {
            if let PlaceNode::Frame(f) = &node.v {
                out.extend(run_of(&f.frame).notices(f));
                walk(&f.children, out);
            }
        }
    }
    let mut out = Vec::new();
    for page in &layout.doc().pages {
        walk(&page.v.places, &mut out);
    }
    out
}

/// A setting of the frame, by name.
fn set_of<'a>(frame: &'a FrameDoc, name: &str) -> Option<&'a str> {
    frame
        .set
        .iter()
        .find(|a| a.v.name == name)
        .map(|a| a.v.value.as_str())
}

#[cfg(test)]
mod tests;
