//! The blocks of `fs-components` this host draws as elements of a page, and the data each one is given. Which block has which widget is
//! the catalog's (`widget` of the contract) and which component draws a widget is `fs_components::views()`; the host only feeds the
//! view with the form the block names (`forms=` of the contract) and keeps the mounted component over a rebuild, so its state stays.
//! There is no name of a block here except `sidebar`, the one composition left (it needs `tree@1.1.0`); nothing is painted here and
//! nothing is decided here. A control is unlocked only when the description has an action for it and the records can do it (see
//! `write_gate`); every other one is drawn locked with its hint, never silently.
//!
//! A mounted component outlives the build that made or fed it, and Blinc (3.4 on) disposes what a merged build owns at once or at the
//! next merge. So `mount` and `refresh` run owned by NO build (`Owner::detached`): a signal made there lives as long as the program
//! (bounded by the re-mounts of a page: another style, scheme or placement). `build` stays owned by the build.
//!
//! Pattern: Abstract Factory over `fs-components` (block name in, element out), data through the port `Records`.

use crate::form_at::SourceId;
use crate::selection::{SelectionWrite, Selections};
use std::sync::{Arc, OnceLock, PoisonError};

use crate::module_words::SayWith;
use fs_components::blinc::core::owner::Owner;
use fs_components::blinc::layout::div::Div;
use fs_components::blinc::theme::{ColorScheme, ThemeState};
use fs_components::views;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincFormView, BlincMounted, DrawCtx};
use fs_components_styles::StyleId;
use fs_components_widgets::select;
use fs_components_words::{DateNames, Locale};

use crate::after_write::AfterWrite;
use crate::block_input::{input_for, narrowed};
use crate::clock::Clock;
use crate::clock_port::ClockPort;
use crate::feed::Feed;
use crate::page_scope::{HostScope, ScopedWrite};
use crate::panel_slot::PanelSlot;
use crate::place_info::PlaceInfo;
use crate::records::Records;
use crate::view::ActionView;
use crate::write_gate::WriteGate;

mod compositions;
pub(crate) mod mounts;

use compositions::sidebar;

/// The least height of the board, in pixels.
pub(crate) const MIN_H: f32 = 380.0;

/// A component mounted for a block of a page, with the look it was mounted for.
pub(crate) struct Slot {
    block: String,
    /// The declaration of the placement: two placements of one block with other `view=` are two components.
    info: PlaceInfo,
    /// The element id of the placement: two placements of one block are two components, each with the gate of its own place.
    elem: String,
    look: (StyleId, bool),
    mounted: Arc<dyn BlincMounted>,
}

/// The components of a page, kept over a rebuild: their state (selection, search, an open question) lives in them.
pub(crate) type MountSlot = Arc<mounts::Mounts>;

/// What a drawn block needs besides its name.
#[derive(Clone)]
pub(crate) struct Ctx {
    /// The style of the window NOW (asked at every drawing).
    pub style: Arc<dyn Fn() -> StyleId + Send + Sync>,
    pub records: Arc<dyn Records>,
    pub say: Arc<dyn SayWith>,
    /// The `[[action]]`s of the description: only what they name is unlocked.
    pub actions: Arc<Vec<ActionView>>,
    /// The commands that work on a selection (`on = "selected"` of the menu lines).
    pub selections: Arc<Selections>,
    /// The language of the reader.
    pub locale: Locale,
    /// The components of this page (one set per page).
    pub mounts: MountSlot,
    /// Fired after every accepted write of the gate: the window sets its menus again.
    pub after_write: AfterWrite,
    /// Which source feeds which block (by source, form and type, never by the form name alone).
    pub feeds: Arc<Vec<Feed>>,
    /// What "now" is for this window: the ONLY way a block of the host learns the time (`tests/no_wall_clock.rs`).
    pub clock: Arc<dyn Clock>,
    /// The names of weekdays and months in the language of the reader, made once per window (`fs_components_mf2::date_names`).
    pub dates: Arc<dyn DateNames>,
    /// The menus, dialogs and toasts of the window (one for all its places: at most one overlay is open).
    pub overlays: Arc<fs_components_app::BlincOverlays>,
    /// What the reader chose on this page (one set per page): given to every `select` and list, read for `selected-list`, binds `context-bound`.
    pub scope: Arc<HostScope>,
    /// The panels opened by a command in this window (one per window; a child page has an empty one that takes none).
    pub panels: Arc<PanelSlot>,
    /// Which view of the description is shown (one per window).
    pub views: crate::window_views::WindowViews,
    /// The names of the parts of this window (one per window).
    pub names: crate::part_names::PartNames,
}

/// Whether the reader of this window sees the dark scheme.
pub(crate) fn dark() -> bool {
    ThemeState::try_get().is_some_and(|t| t.scheme() == ColorScheme::Dark)
}

/// The views of `fs-components`, made once.
fn all_views() -> &'static [Box<dyn BlincFormView>] {
    static VIEWS: OnceLock<Vec<Box<dyn BlincFormView>>> = OnceLock::new();
    VIEWS.get_or_init(views)
}

/// The view of the widget the catalog names for `block`.
fn view_of(block: &str) -> Option<&'static dyn BlincFormView> {
    let widget = crate::blocks::widget_of(block)?;
    all_views()
        .iter()
        .find(|v| v.widget() == widget)
        .map(|v| &**v)
}

/// Whether a function draws the block: the one composition, or a component with a view.
pub(crate) fn has(name: &str) -> bool {
    name == "sidebar" || view_of(name).is_some()
}

/// Why a block of the catalog is not drawn, in words for the list: its widget has no view, or the contract names none.
pub(crate) fn missing(name: &str) -> String {
    match crate::blocks::widget_of(name) {
        Some(w) => format!("widget {w} has no view"),
        None => "no widget in the contract".to_owned(),
    }
}

/// What the view is given besides the data.
pub(crate) fn draw_ctx(
    ctx: &Ctx,
    block: &str,
    (elem, source): (&str, SourceId),
    look: (StyleId, bool),
    info: &PlaceInfo,
) -> DrawCtx {
    let form = crate::blocks::forms_of(block)
        .first()
        .map(|f| f.name().to_owned())
        .unwrap_or_default();
    let (records, block, say, feeds) = (
        ctx.records.clone(),
        block.to_owned(),
        ctx.say.clone(),
        ctx.feeds.clone(),
    );
    let shown = info.clone();
    let made = DrawCtx::new(
        info.clone(),
        look,
        crate::place_words::says(say, info),
        ctx.locale.clone(),
        Arc::new(SelectionWrite {
            inner: Arc::new(ScopedWrite {
                inner: Arc::new(WriteGate {
                    records: ctx.records.clone(),
                    actions: ctx.actions.clone(),
                    form,
                    block: block.clone(),
                    source,
                    place: elem.to_owned(),
                    after: ctx.after_write.clone(),
                    say: ctx.say.clone(),
                }),
                scope: ctx.scope.clone(),
            }),
            selections: ctx.selections.clone(),
            records: ctx.records.clone(),
            scope: ctx.scope.clone(),
        }),
        Arc::new(move || narrowed(input_for(&*records, (&block, source), &feeds), &shown)),
    )
    .with_overlays(ctx.overlays.clone())
    .with_dates(ctx.dates.clone())
    .with_clock(Arc::new(ClockPort(ctx.clock.clone())))
    .with_page_scope(ctx.scope.clone());
    ctx.views.lend(made)
}

/// The view of the block for THIS page: the `select` is given the scope of the page (the shared views hold none), every other block
/// has the one shared view.
fn view_for(ctx: &Ctx, name: &str) -> Option<ViewFor> {
    let shared = view_of(name)?;
    if shared.widget() == select::form_view::WIDGET {
        return Some(ViewFor::Own(Box::new(select::form_view::View::with_scope(
            ctx.scope.clone(),
        ))));
    }
    Some(ViewFor::Shared(shared))
}

/// A view of this page or the shared one.
enum ViewFor {
    Own(Box<dyn BlincFormView>),
    Shared(&'static dyn BlincFormView),
}

impl ViewFor {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Owner::detached(|| match self {
            Self::Own(v) => v.mount(input, ctx),
            Self::Shared(v) => v.mount(input, ctx),
        })
    }
}

/// The new data for a kept component, owned by no build like its mount.
fn refresh_kept(mounted: &dyn BlincMounted, input: FormInput) {
    Owner::detached(|| mounted.refresh(input));
}

/// The component of the placement: the kept one for (block, look, info), else a new one.
fn mount(
    ctx: &Ctx,
    name: &str,
    (elem, source): (&str, SourceId),
    info: &PlaceInfo,
) -> Option<Arc<dyn BlincMounted>> {
    let view = view_for(ctx, name)?;
    let look = ((ctx.style)(), dark());
    let input = narrowed(input_for(&*ctx.records, (name, source), &ctx.feeds), info);
    let made = crate::made::offered(&ctx.scope, name, info, &input);
    let mut slots = ctx.mounts.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(slot) = slots
        .iter()
        .find(|s| s.block == name && s.look == look && s.info == *info && s.elem == elem)
    {
        refresh_kept(&*slot.mounted, input);
        let mounted = slot.mounted.clone();
        drop(slots);
        crate::made::choose(&ctx.scope, made);
        return Some(mounted);
    }
    let mounted: Arc<dyn BlincMounted> =
        Arc::from(view.mount(input, draw_ctx(ctx, name, (elem, source), look, info)));
    slots.retain(|s| !(s.block == name && s.info == *info && s.elem == elem));
    slots.push(Slot {
        block: name.to_owned(),
        info: info.clone(),
        elem: elem.to_owned(),
        look,
        mounted: mounted.clone(),
    });
    drop(slots);
    crate::made::choose(&ctx.scope, made);
    Some(mounted)
}

/// The block as an element, or `None` when this host has no drawing for it (the caller says so).
pub(crate) fn block(
    name: &str,
    info: &PlaceInfo,
    (elem, source): (&str, SourceId),
    ctx: &Ctx,
    width: f32,
    height: f32,
) -> Option<Div> {
    if name == "sidebar" {
        return Some(sidebar(ctx, width, height));
    }
    // the view of the window may draw another block at this place; each block keeps its own component
    let name = ctx.views.drawn(name, info);
    let mounted = mount(ctx, name, (elem, source), info)?;
    Some(mounted.build(width, height))
}

#[cfg(test)]
mod view_tests;

#[cfg(test)]
mod owner_tests;

#[cfg(test)]
mod place_tests;

#[cfg(test)]
mod reread_tests;

#[cfg(test)]
mod made_tests;

#[cfg(test)]
mod calendar_add_tests;

#[cfg(test)]
mod calendar_all_day_tests;

#[cfg(test)]
mod calendar_all_day_switch_tests;

#[cfg(test)]
mod calendar_drag_tests;

#[cfg(test)]
mod quick_add_tests;
