//! The frame `split`: its panes beside each other (`axis = "row"`, the default) or one above the other (`"column"`), a movable
//! divider between each two. `sizes` gives one number per pane (`"35 65"`), without it the panes are even. A split of more than two
//! panes is a chain: the first pane, and a split of the others. Each pane scrolls by itself. The divider is the `splitter` of
//! `fs-components`; where it stands is kept with the page, not beyond it.
//!
//! Pattern: Mediator (the splitter of `fs-components` and the page's drawing of a child brought together); nothing is painted here.

use std::sync::{Arc, Mutex};

use fs_components::blinc::layout::div::{Div, div};
use fs_components::blinc::layout::widgets::scroll::{Scroll, ScrollPhysics};
use fs_components_widgets::named_children::Keyed;
use fs_components_widgets::splitter::{self, Splitter};
use fs_forms_layout::FrameDoc;

use super::{DrawChild, FramePart, FrameRun, MountedFrame, set_of};
use crate::draw::Ctx;
use crate::parts::Part;
use crate::view::Coded;

/// A split with fewer than two panes is no split.
const TWO_PANES: &str = "frame-split-two-panes";
/// The notice for an `axis` word that is neither `row` nor `column`.
const UNKNOWN_AXIS: &str = "frame-axis-unknown";
/// The notice for `sizes` that do not give every pane one number.
const UNREADABLE_SIZES: &str = "frame-sizes-unreadable";
/// The name of a divider, for who cannot see it.
const DIVIDER: &str = "frame-split-divider";

/// The thickness of the splitter's divider (`view::BAR` there, 8 px; the module does not export it).
const BAR: f32 = 8.0;
/// No pane can be dragged below this share (percent) of what its divider divides.
const LEAST: f64 = 10.0;
/// One press of an arrow key, in percent.
const STEP: f64 = 5.0;

/// Along which line the panes stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Row,
    Column,
}

impl Axis {
    /// The axis of the word `axis`; `None` = a word nobody knows.
    fn of(word: Option<&str>) -> Option<Self> {
        match word {
            None | Some("row") => Some(Self::Row),
            Some("column") => Some(Self::Column),
            Some(_) => None,
        }
    }

    fn divider(self, name: &str, share: f64) -> Splitter {
        let make = match self {
            Self::Row => Splitter::new,
            Self::Column => Splitter::stacked,
        };
        make(name, share, LEAST, 100.0 - LEAST, STEP)
    }

    /// `(width, height)` as `(along the axis, across it)`, and back.
    fn turn(self, (a, b): (f32, f32)) -> (f32, f32) {
        match self {
            Self::Row => (a, b),
            Self::Column => (b, a),
        }
    }
}

/// How much of the frame each pane gets: one positive weight per pane.
#[derive(Clone, Debug, PartialEq)]
struct Shares(Vec<f64>);

impl Shares {
    fn even(panes: usize) -> Self {
        Self(vec![1.0; panes])
    }

    /// The weights of `text`; `None` unless it gives exactly `panes` positive numbers.
    fn read(text: &str, panes: usize) -> Option<Self> {
        let all: Vec<f64> = text
            .split_whitespace()
            .map(|w| w.parse().ok().filter(|n: &f64| n.is_finite() && *n > 0.0))
            .collect::<Option<_>>()?;
        (all.len() == panes).then_some(Self(all))
    }

    /// The share of pane `n` in what is left for it and the panes after it, in percent: where its divider stands.
    fn of_rest(&self, n: usize) -> f64 {
        let rest: f64 = self.0.iter().skip(n).sum();
        self.0.get(n).map_or(0.0, |own| own / rest * 100.0)
    }
}

/// The object of the frame `split`.
pub(super) struct SplitRun;

impl Keyed for SplitRun {
    fn key(&self) -> &'static str {
        "split"
    }
}

impl FrameRun for SplitRun {
    fn fills(&self) -> bool {
        true
    }

    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        if frame.children.len() < 2 {
            return vec![Coded::new(TWO_PANES)];
        }
        Vec::new()
    }

    fn notices(&self, frame: &FrameDoc) -> Vec<Coded> {
        let mut out = Vec::new();
        if let Some(word) = set_of(frame, "axis").filter(|w| Axis::of(Some(w)).is_none()) {
            out.push(Coded::new(UNKNOWN_AXIS).with("axis", word));
        }
        let panes = frame.children.len();
        if let Some(text) = set_of(frame, "sizes").filter(|t| Shares::read(t, panes).is_none()) {
            out.push(Coded::new(UNREADABLE_SIZES).with("sizes", text));
        }
        out
    }

    fn styles(&self) -> String {
        splitter::STYLES.to_owned()
    }

    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Arc<dyn MountedFrame>> {
        let panes = frame.children.len();
        let axis = Axis::of(frame.info.option("axis")).unwrap_or(Axis::Row);
        let shares = frame
            .info
            .option("sizes")
            .and_then(|t| Shares::read(t, panes))
            .unwrap_or_else(|| Shares::even(panes));
        let name = crate::words::words(&ctx.locale).plain(DIVIDER);
        let dividers = (0..panes.saturating_sub(1))
            .map(|n| {
                axis.divider(&name, shares.of_rest(n))
                    .id(&format!("{}-{n}", frame.elem))
            })
            .collect();
        let scrolls = (0..panes)
            .map(|_| Arc::new(Mutex::new(ScrollPhysics::default())))
            .collect();
        Some(Arc::new(MountedSplit {
            axis,
            dividers,
            scrolls,
        }))
    }
}

struct MountedSplit {
    axis: Axis,
    dividers: Vec<Splitter>,
    scrolls: Vec<Arc<Mutex<ScrollPhysics>>>,
}

/// The first pane of `divider` in a run of `run` pixels: the same sum as the splitter's own, at the position it has NOW.
fn first_of(divider: &Splitter, run: f32) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let first = run * (divider.position() / 100.0) as f32;
    first.max(0.0)
}

/// One drawing of a split: what the closures of the splitters keep, so a moved divider can draw its panes again.
struct Drawing {
    axis: Axis,
    dividers: Vec<Splitter>,
    scrolls: Vec<Arc<Mutex<ScrollPhysics>>>,
    panes: Vec<Part>,
    child: DrawChild,
}

impl Drawing {
    /// Pane `n` in `along` x `across`, scrolling by itself.
    fn pane(&self, n: usize, along: f32, across: f32) -> Div {
        let (width, height) = self.axis.turn((along, across));
        let (Some(part), Some(scroll)) = (self.panes.get(n), self.scrolls.get(n)) else {
            return div();
        };
        div().w(width).h(height).child(
            Scroll::with_physics(scroll.clone())
                .w(width)
                .h(height)
                .content((self.child)(part, width, height)),
        )
    }

    /// The panes from `n` on, in `along` x `across`.
    fn from(self: Arc<Self>, n: usize, along: f32, across: f32) -> Div {
        let Some(divider) = self.dividers.get(n).cloned() else {
            return self.pane(n, along, across);
        };
        let run = (along - BAR).max(1.0);
        let (one, rest) = (self.clone(), self.clone());
        let (at_one, at_rest) = (divider.clone(), divider.clone());
        let built = divider.build(
            along,
            across,
            move || one.pane(n, first_of(&at_one, run), across),
            move || {
                let left = (run - first_of(&at_rest, run)).max(0.0);
                rest.clone().from(n + 1, left, across)
            },
        );
        let (width, height) = self.axis.turn((along, across));
        div().w(width).h(height).child(built)
    }
}

impl MountedFrame for MountedSplit {
    fn draw(&self, frame: &FramePart<'_>, _ctx: &Ctx, size: (f32, f32), child: &DrawChild) -> Div {
        let (along, across) = self.axis.turn(size);
        Arc::new(Drawing {
            axis: self.axis,
            dividers: self.dividers.clone(),
            scrolls: self.scrolls.clone(),
            panes: frame.children.to_vec(),
            child: child.clone(),
        })
        .from(0, along, across)
    }
}

#[cfg(test)]
mod tests;
