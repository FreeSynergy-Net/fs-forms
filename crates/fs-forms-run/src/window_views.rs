//! The views of one window: which `[[view]]` of the description is shown. The ONE state is the `ViewChoice` of `fs-components`;
//! the host owns it, lends it to every place and tells it the clicks of the menu View. A place without a fixed `view=` whose block
//! draws views follows it; a view that names a `block` draws that block at the same place. A description where nothing follows
//! gets a [`WindowViews`] that lends nothing and answers nothing.
//!
//! Pattern: Null Object + Facade – the window's views.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::form_view::DrawCtx;
use fs_components_core::page_scope::Subscription;
use fs_components_core::view_choice::{ViewChoice, ViewName};
use fs_types::CheckedName;

use crate::after_write::AfterWrite;
use crate::feed::Feed;
use crate::place_info::PlaceInfo;
use crate::repaint::{BlincRepaint, Repaint};
use crate::view::View;

/// Pattern: Value Object – the views a description declares (`[[view]]` without an owner), each with the block it swaps in, if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeclaredViews(Vec<(ViewName, Option<String>)>);

impl DeclaredViews {
    /// Reads the shared views of a layout; a word that is no view word is not a view.
    pub(crate) fn of(doc: &fs_forms_layout::LayoutDoc) -> Self {
        Self(
            doc.views
                .iter()
                .filter(|v| v.v.owner.is_none())
                .filter_map(|v| Some((ViewName::parse(&v.v.view).ok()?, v.v.block.clone())))
                .collect(),
        )
    }

    fn block_of(&self, view: &ViewName) -> Option<&str> {
        self.0
            .iter()
            .find(|(name, _)| name == view)
            .and_then(|(_, block)| block.as_deref())
    }
}

/// Whether the place shows what the window chose: it fixes no view and its block draws views.
fn follows(block: &str, info: &PlaceInfo) -> bool {
    info.view.is_none() && !crate::blocks::views_of(block).is_empty()
}

/// The blocks of the places that follow the window.
fn followers(view: &View) -> impl Iterator<Item = (&str, u32)> {
    view.pages
        .iter()
        .flat_map(|p| &p.places)
        .filter(|p| follows(&p.block, &p.info))
        .map(|p| (p.block.as_str(), p.source.number()))
}

/// The declared views a place of the window can really draw, in the order of the `kind = "view"` menu lines (the layout keeps
/// `[[view]]` sorted by name, so its order says nothing); the first is the one at the start.
fn drawable(view: &View) -> Vec<ViewName> {
    if followers(view).next().is_none() {
        return Vec::new();
    }
    let can = |name: &ViewName| match view.views.block_of(name) {
        Some(block) => crate::draw::has(block),
        None => followers(view).any(|(block, _)| {
            crate::blocks::views_of(block)
                .iter()
                .any(|v| v.as_str() == name.as_str())
        }),
    };
    let rank = |name: &ViewName| {
        view.menu
            .iter()
            .position(|m| m.is_view() && m.id == name.as_str())
            .unwrap_or(usize::MAX)
    };
    let mut names: Vec<ViewName> = view
        .views
        .0
        .iter()
        .map(|(name, _)| name.clone())
        .filter(|name| can(name))
        .collect();
    names.sort_by_key(rank);
    names
}

/// A view that swaps a block in feeds it like the place it stands in (same source, same type).
pub(crate) fn add_swap_feeds(view: &mut View) {
    let places: Vec<(String, u32)> = followers(view)
        .map(|(block, source)| (block.to_owned(), source))
        .collect();
    for swap in view.views.0.iter().filter_map(|(_, block)| block.clone()) {
        for (block, source) in &places {
            let like = view
                .feeds
                .iter()
                .find(|f| &f.block == block && (f.source == *source || *source == 0))
                .cloned();
            let known = view
                .feeds
                .iter()
                .any(|f| f.block == swap && f.source == *source);
            if let Some(like) = like.filter(|_| !known) {
                view.feeds.push(Feed {
                    block: swap.clone(),
                    ..like
                });
            }
        }
    }
}

/// The views of one window (one for all its pages).
#[derive(Clone, Default)]
pub(crate) struct WindowViews {
    choice: Option<Arc<ViewChoice>>,
    declared: Arc<DeclaredViews>,
    heard: Arc<Mutex<Vec<Subscription>>>,
}

impl WindowViews {
    pub(crate) fn of(view: &View) -> Self {
        let names = drawable(view);
        let choice = names
            .first()
            .cloned()
            .map(|start| Arc::new(ViewChoice::new(names, start)));
        Self {
            choice,
            declared: Arc::new(view.views.clone()),
            heard: Arc::default(),
        }
    }

    /// Whether the window has views at all (else the menu keeps the rule of a fixed description).
    pub(crate) fn any(&self) -> bool {
        self.choice.is_some()
    }

    /// Whether a click on `word` can be shown here.
    pub(crate) fn offers(&self, word: &str) -> bool {
        let Some(choice) = &self.choice else {
            return false;
        };
        choice.views().iter().any(|v| v.as_str() == word)
    }

    /// The context of a place, with the choice of the window when there is one.
    pub(crate) fn lend(&self, ctx: DrawCtx) -> DrawCtx {
        match &self.choice {
            Some(choice) => ctx.with_view_choice(Arc::clone(choice)),
            None => ctx,
        }
    }

    /// Whether the line of the view `word` is the one ticked; without views the line names what the description draws.
    pub(crate) fn ticked(&self, word: &str) -> bool {
        self.choice
            .as_ref()
            .is_none_or(|c| c.current().as_str() == word)
    }

    /// Show the view `word`; `false` = not a view of this window.
    pub(crate) fn show(&self, word: &str) -> bool {
        let Some(choice) = &self.choice else {
            return false;
        };
        ViewName::parse(word).is_ok_and(|name| choice.show(&name).is_ok())
    }

    /// The block to draw at a place that names `block`: the one the current view swaps in, when the place follows the window.
    pub(crate) fn drawn<'a>(&'a self, block: &'a str, info: &PlaceInfo) -> &'a str {
        match &self.choice {
            Some(choice) if follows(block, info) => {
                self.declared.block_of(&choice.current()).unwrap_or(block)
            }
            _ => block,
        }
    }

    /// The blocks the views of this window may swap in (their style sheets are needed from the start).
    pub(crate) fn swaps(&self) -> impl Iterator<Item = &str> {
        self.declared
            .0
            .iter()
            .filter_map(|(_, block)| block.as_deref())
    }

    /// At every change of the view: the menus are set again (`after`) and the window is drawn again.
    pub(crate) fn on_change(&self, after: AfterWrite) {
        let Some(choice) = &self.choice else {
            return;
        };
        let heard = choice.listen(Arc::new(move |_| {
            after.fire();
            BlincRepaint.wake();
        }));
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(heard);
    }
}
