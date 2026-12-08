//! The frame `tabs`: a set of named children shown by an exchangeable look. WHERE the names come from is [`super::names_from`], HOW
//! they are shown is the look registry of `fs-components` (`look`), on which edge is `position`. The choice is the page scope's, so
//! `selected-list`, menu lines of a selection and "the new record is chosen" work as with a `select`.
//!
//! Pattern: Mediator (names, look and the page's drawing of a child brought together); nothing is painted here.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components::blinc::core::owner::Owner;
use fs_components::blinc::layout::div::{Div, div};
use fs_components_widgets::named_children::{
    Edge, Keyed, MountedLook, Named, NamedChildren, UNKNOWN_LOOK, looks, resolve,
};
use fs_forms_layout::FrameDoc;

use super::names_from::{LiveNames, source_of_names};
use super::{DrawChild, FramePart, FrameRun, MountedFrame, set_of};
use crate::draw::Ctx;
use crate::view::Coded;

/// The code of the notice for a `position` word that is no edge.
pub(super) const UNKNOWN_POSITION: &str = "frame-position-unknown";

/// The object of the frame `tabs`.
pub(super) struct TabsRun;

impl Keyed for TabsRun {
    fn key(&self) -> &'static str {
        "tabs"
    }
}

impl FrameRun for TabsRun {
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        source_of_names(set_of(frame, "from")).locks(frame)
    }

    fn notices(&self, frame: &FrameDoc) -> Vec<Coded> {
        let mut out = Vec::new();
        if let Some(word) = resolve(&looks(), set_of(frame, "look")).unknown {
            out.push(Coded::new(UNKNOWN_LOOK).with("look", word));
        }
        if let Some(word) = set_of(frame, "position").filter(|w| Edge::named(w).is_none()) {
            out.push(Coded::new(UNKNOWN_POSITION).with("position", word));
        }
        out
    }

    fn styles(&self) -> String {
        // the tabs, and the plain `select` that stands in while there is no name yet
        format!(
            "{}{}",
            fs_components_widgets::tabs::STYLES,
            fs_components_widgets::select::STYLES
        )
    }

    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Arc<dyn MountedFrame>> {
        let names = source_of_names(frame.info.option("from")).mount(frame, ctx)?;
        let edge = frame
            .info
            .option("position")
            .and_then(Edge::named)
            .unwrap_or_default();
        let word = frame.info.option("look").map(str::to_owned);
        let look = Mutex::new(mounted_look(names.set(), word.as_deref(), edge));
        Some(Arc::new(MountedTabs {
            names,
            edge,
            word,
            look,
        }))
    }
}

/// The look over the names it was mounted with.
type Look = (Vec<Named>, Box<dyn MountedLook>);

fn mounted_look(set: Arc<dyn NamedChildren>, word: Option<&str>, edge: Edge) -> Look {
    let names = set.names();
    let all = looks();
    let look = Owner::detached(|| resolve(&all, word).look.mount(set, edge));
    (names, look)
}

struct MountedTabs {
    names: Box<dyn LiveNames>,
    edge: Edge,
    word: Option<String>,
    look: Mutex<Look>,
}

impl MountedFrame for MountedTabs {
    fn draw(
        &self,
        frame: &FramePart<'_>,
        ctx: &Ctx,
        (width, height): (f32, f32),
        child: &DrawChild<'_>,
    ) -> Div {
        self.names.refresh(frame, ctx);
        let set = self.names.set();
        let names = set.names();
        if names.is_empty() {
            return self
                .names
                .nameless(frame.children)
                .map_or_else(div, |part| child(part, width, height));
        }
        let mut look = self.look.lock().unwrap_or_else(PoisonError::into_inner);
        // other names: mounted again, owned by no build, so what the look keeps outlives this drawing
        if look.0 != names {
            *look = mounted_look(set, self.word.as_deref(), self.edge);
        }
        look.1.build(width, height, &|key, w, h| {
            self.names
                .child_of(key, frame.children)
                .map_or_else(div, |part| child(part, w, h))
        })
    }
}
