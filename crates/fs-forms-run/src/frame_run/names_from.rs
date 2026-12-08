//! Where the names of a tabs frame come from (the setting `from`), one object each. `records`: one name per record of the child at
//! `names` (an ordinary `select` node: source, scope, `at-start`, `after-removal`), and the ONE child at `tab` shows the chosen one.
//! `places` (the default of the contract) has no object yet: the frame says so.
//!
//! Pattern: Strategy in a Registry ([`NamesFrom`]) with a Null Object (`NotYet`); [`LiveNames`] is the mounted half.

use std::sync::{Arc, OnceLock};

use fs_components::blinc::core::owner::Owner;
use fs_components_core::named_children::NamedChildren;
use fs_components_core::page_scope::PageScope;
use fs_components_widgets::named_children::{Keyed, Registry};
use fs_components_widgets::select::RecordNames;
use fs_forms_layout::{FrameDoc, PlaceNode};

use super::{FramePart, set_of};
use crate::draw::{self, Ctx};
use crate::form_at::SourceId;
use crate::parts::Part;
use crate::place_info::PlaceInfo;
use crate::view::Coded;

/// The word of `from` when the description says none (the contract).
const DEFAULT_FROM: &str = "places";
/// The place of the child that says which records give the names.
const NAMES: &str = "names";
/// The place of the children that are shown.
const TAB: &str = "tab";

/// Pattern: Strategy in a Registry - where the names of a set of children come from; [`Keyed::key`] is the word of `from`.
pub(super) trait NamesFrom: Keyed + Send + Sync {
    /// Why the children of the description do not fit this kind of names.
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded>;

    /// The names of one page.
    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Box<dyn LiveNames>>;
}

/// Pattern: Adapter - the names of a mounted frame, fed from the data of the page.
pub(super) trait LiveNames: Send + Sync {
    /// The names and the choice, as the look takes them.
    fn set(&self) -> Arc<dyn NamedChildren>;
    /// Take the data of now.
    fn refresh(&self, frame: &FramePart<'_>, ctx: &Ctx);
    /// The child shown for the name `key`.
    fn child_of<'a>(&self, key: &str, children: &'a [Part]) -> Option<&'a Part>;
    /// The child shown while there is no name.
    fn nameless<'a>(&self, children: &'a [Part]) -> Option<&'a Part>;
}

/// The object of the word `from` (unset = the contract's default `places`), or the Null Object.
pub(super) fn source_of_names(word: Option<&str>) -> &'static dyn NamesFrom {
    static ALL: OnceLock<Registry<dyn NamesFrom>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut all: Registry<dyn NamesFrom> = Registry::new();
        let _ = all.register(Box::new(Records));
        all
    });
    all.get(word.unwrap_or(DEFAULT_FROM)).unwrap_or(&NotYet)
}

/// The Null Object: a word without an object.
struct NotYet;

impl Keyed for NotYet {
    fn key(&self) -> &'static str {
        ""
    }
}

impl NamesFrom for NotYet {
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        let word = set_of(frame, "from").unwrap_or(DEFAULT_FROM);
        vec![Coded::new("frame-from-not-built").with("from", word)]
    }

    fn mount(&self, _frame: &FramePart<'_>, _ctx: &Ctx) -> Option<Box<dyn LiveNames>> {
        None
    }
}

/// `from = "records"`.
struct Records;

impl Keyed for Records {
    fn key(&self) -> &'static str {
        "records"
    }
}

/// The child at `names` as a block: its name, element id, source and settings.
fn names_child(children: &[Part]) -> Option<(&str, &str, SourceId, &PlaceInfo)> {
    children.iter().find_map(|p| match p {
        Part::Block {
            place,
            elem,
            block,
            source,
            info,
            ..
        } if place == NAMES => Some((block.as_str(), elem.as_str(), *source, info)),
        _ => None,
    })
}

impl NamesFrom for Records {
    fn locks(&self, frame: &FrameDoc) -> Vec<Coded> {
        let at = |place: &'static str| frame.children.iter().filter(move |c| c.v.place() == place);
        let mut out = Vec::new();
        if !at(NAMES).any(|c| matches!(c.v, PlaceNode::Block(_))) {
            out.push(Coded::new("frame-records-no-names"));
        }
        if let Some(code) = RecordNames::lock_for(at(TAB).count()) {
            out.push(Coded::new(code));
        }
        out
    }

    fn mount(&self, frame: &FramePart<'_>, ctx: &Ctx) -> Option<Box<dyn LiveNames>> {
        let (block, elem, source, info) = names_child(frame.children)?;
        let input = crate::block_input::input_for(&*ctx.records, (block, source), &ctx.feeds);
        let look = ((ctx.style)(), draw::dark());
        let of_names = draw::draw_ctx(ctx, block, (elem, source), look, info);
        let scope: Arc<dyn PageScope> = ctx.scope.clone();
        let names = Owner::detached(|| RecordNames::new(&input, &of_names, &scope));
        Some(Box::new(LiveRecords(Arc::new(names))))
    }
}

struct LiveRecords(Arc<RecordNames>);

impl LiveNames for LiveRecords {
    fn set(&self) -> Arc<dyn NamedChildren> {
        self.0.clone()
    }

    fn refresh(&self, frame: &FramePart<'_>, ctx: &Ctx) {
        let Some((block, _, source, info)) = names_child(frame.children) else {
            return;
        };
        let input = crate::block_input::input_for(&*ctx.records, (block, source), &ctx.feeds);
        // a record a create has just made is chosen once it is one of the names
        let made = crate::made::offered(&ctx.scope, block, info, &input);
        Owner::detached(|| self.0.refresh(&input));
        crate::made::choose(&ctx.scope, made);
    }

    fn child_of<'a>(&self, _key: &str, children: &'a [Part]) -> Option<&'a Part> {
        children.iter().find(|p| p.place() == TAB)
    }

    fn nameless<'a>(&self, children: &'a [Part]) -> Option<&'a Part> {
        children.iter().find(|p| p.place() == NAMES)
    }
}
