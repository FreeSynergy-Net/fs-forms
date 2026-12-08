//! What the host reads of the plan: a narrow projection of the `Plan` of `fs-forms-bind` (probe H1, `7dde60c` plus the builder's
//! unpushed work): the window state, pages with placements in `seq` order, the locks and notices as codes with parameters, the
//! menu. It carries no decision: which block to draw was chosen by the catalog inside the plan.
//!
//! Pattern: Anti-corruption mirror (value objects). Replaced by `From<&fs_forms_bind::Plan>` when that crate is pinned.

use fs_components_widgets::states::EmptyState;
use fs_forms_layout::FrontendKey;

use crate::form_at::SourceId;

/// A code with its parameters (`bind-error-locked{part, cause}` and the codes it carries).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coded {
    /// The full code, e.g. `bind-error-provider-unreachable`.
    pub code: String,
    /// Named parameters.
    pub params: Vec<(String, String)>,
    /// The role of the slot the code is about, as the producer (bind) set it; the host filters by this, never by the code text.
    pub slot_role: Option<fs_forms_bind::SlotRole>,
    /// The name of the slot the code is about, when the producer says it (`None` = it names none).
    pub slot: Option<String>,
}

impl Coded {
    /// A code without parameters (about no slot role).
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            params: Vec::new(),
            slot_role: None,
            slot: None,
        }
    }

    /// The code is about the slot of this name.
    #[must_use]
    pub fn in_slot(mut self, slot: &str) -> Self {
        self.slot = Some(slot.to_owned());
        self
    }

    /// The code is about the slot of this role.
    #[must_use]
    pub fn for_slot(mut self, role: fs_forms_bind::SlotRole) -> Self {
        self.slot_role = Some(role);
        self
    }

    /// With one more parameter.
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<String>) -> Self {
        self.params.push((name.to_owned(), value.into()));
        self
    }
}

/// A frontend of another (or the same) program placed here (the layout node `PlaceNode::Frontend`, S6-7): the host never draws it
/// by itself, the owner of the open frontends opens it as a panel in this place or as a window of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbedView {
    /// The id of the node (the window id of the child is made of it).
    pub elem: String,
    /// The frontend: (`AppStream` id of its program, name).
    pub key: FrontendKey,
    /// `true`: a panel in this place; `false`: a window of its own.
    pub panel: bool,
    /// `true`: only by an action `open` (not with the parent).
    pub on_open: bool,
    /// The element id of the neighbour whose selection is the `scope` of the child.
    pub scope_from: Option<String>,
}

/// Pattern: Value Object - the second sentence of a placement (its `text`: what to do about what the title says), already in the
/// reader's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceText(String);

impl PlaceText {
    /// The sentence as it is said.
    #[must_use]
    pub fn new(said: impl Into<String>) -> Self {
        Self(said.into())
    }

    /// `state` with this sentence below its title.
    pub(crate) fn below(&self, state: EmptyState) -> EmptyState {
        state.text(&self.0)
    }
}

/// One placement of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceView {
    /// The name.
    pub place: String,
    /// The position (Tab order).
    pub seq: u32,
    /// The block the catalog chose.
    pub block: String,
    /// The source of the description that feeds the placement (`LayoutDoc::source_of`): what a gesture on its records is asked about.
    pub source: SourceId,
    /// The words of the placement's title (already in the reader's language), if the description gives one.
    pub title: Option<String>,
    /// The words below the title (`text` of the placement), if the description gives them.
    pub text: Option<PlaceText>,
    /// Not drawn: every lock (the host draws a `partial-notice` with all of them). Empty = drawn.
    pub locks: Vec<Coded>,
    /// Locks of single slots (the block is still drawn).
    pub slot_locks: Vec<Coded>,
    /// `view=` and `variant=` of the placement (`None` where it says nothing).
    pub info: crate::place_info::PlaceInfo,
    /// The element id of the placement (`block:board/main`): what an `[[action]]` names with `at`. Empty where the layout gives none.
    pub elem: String,
    /// The frontend placed here (`block` is then `frontend`); `None` for a block.
    pub embed: Option<EmbedView>,
    /// The element id of the frame this place stands in; `None` = a place of the page.
    pub inside: Option<String>,
}

/// One page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageView {
    /// The name.
    pub page: String,
    /// The position among the pages.
    pub seq: u32,
    /// The frame block.
    pub frame: String,
    /// Locks of the page itself.
    pub locks: Vec<Coded>,
    /// The placements.
    pub places: Vec<PlaceView>,
}

/// What a menu entry does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuState {
    /// Works.
    Enabled,
    /// Locked, says "coming".
    Coming,
    /// Not shown (no right; rights come before "coming").
    Hidden,
}

/// One entry of the program menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// The command id.
    pub id: String,
    /// The words of the entry (already in the reader's language, from the layout's MF2).
    pub label: String,
    /// What it does now. The description only NAMES an entry; [`crate::menu_run::resolved`] sets `Enabled` from the facts at the time
    /// the menu is made (a command the page may run and a click that does something), so a layout alone says `Coming`.
    pub state: MenuState,
    /// The title of the menu the entry stands in (in the reader's language, from the `[[message]]` of its `label`); empty = the
    /// description names none and the window shows the word of the host.
    pub group: String,
    /// The command key the entry calls; `None` = the entry is a view of the description, not a command.
    pub command: Option<String>,
    /// The entry works on a selection (`on = "selected"`): open only while the page in front has a choice in the scope its command binds ([`crate::menu_run`]).
    pub needs_record: bool,
    /// The scope of the source the entry calls (`[[source]] scope = "boards"`, a word of the host is none): the record a line of a
    /// selection works on is the choice in this scope when its command binds no scope of its own (`menu_run::chosen_record`).
    pub source_scope: Option<String>,
    /// The source the entry calls (`source =` of the line); [`SourceId::UNSAID`] for a view line and a menu made by hand.
    pub source: SourceId,
    /// The description asks before this command ([`fs_forms_layout::LayoutDoc::asks_before`]).
    pub confirm: bool,
}

impl MenuItem {
    /// An entry without a menu title, a command or a selection need (a menu that is only a list of lines).
    #[must_use]
    pub fn new(id: &str, label: &str, state: MenuState) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            state,
            group: String::new(),
            command: None,
            needs_record: false,
            source_scope: None,
            source: SourceId::UNSAID,
            confirm: false,
        }
    }

    /// A line that names a view of the description (no command, no standard line).
    pub(crate) fn is_view(&self) -> bool {
        self.command.is_none() && crate::standard::find(&self.id).is_none()
    }
}

/// One `[[action]]` of the description: what triggers it (`quick-add`, `drop`, `submit`, `button`, `menu`, `key`) and the command of the
/// source it calls. The host connects a gesture of a block to a record operation only through these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionView {
    /// The trigger.
    pub trigger: String,
    /// The source whose command the action calls (`source =` of the action, or of the place whose slot binds it).
    pub source: SourceId,
    /// The element id of the place whose command slot the action binds (`block:board/main`); `None` = a trigger of the page.
    pub at: Option<String>,
    /// The command name (`create`, `move`, ...); actions that start a workflow are not read here.
    pub command: String,
    /// For the action `open`: the element id of the frontend node it opens; `None` for a command.
    pub open: Option<String>,
    /// The action asks the reader first (`confirm` of the description is `confirm` or `choice`): the gate builds the question (`ask_of`)
    /// and carries the gesture out only after the reader answered (`Gesture::answered`), else `confirm-needed`.
    pub confirm: bool,
    /// The words of the action in the language of the reader, from the messages of the description under the key of the command (dots as
    /// dashes: `person-profile-create`): the label of its button and the title of its question; empty = none was made (a test).
    pub label: String,
    /// The hint of the field of its question (`<key>-placeholder`).
    pub hint: String,
}

impl View {
    /// What to read per source: the `wants` the layout gave, or (a view made by hand with only `sources`) the ranges alone.
    #[must_use]
    pub fn wants_or_ranges(&self) -> Vec<crate::feed::Want> {
        if !self.wants.is_empty() {
            return self.wants.clone();
        }
        self.sources
            .iter()
            .zip(1u32..)
            .map(|(r, n)| crate::feed::Want {
                n,
                range: r.clone(),
                data_type: String::new(),
                scope: String::new(),
                forms: Vec::new(),
                follows: None,
                template: None,
            })
            .collect()
    }

    /// The feeds with the slot locks the places carry NOW (the bind step adds them after the view is made).
    #[must_use]
    pub fn feeds_now(&self) -> Vec<crate::feed::Feed> {
        let locks = |block: &str, source: u32| {
            self.places()
                .find(|pl| {
                    pl.block == block
                        && (pl.source == SourceId::UNSAID || pl.source.number() == source)
                })
                .map(|pl| pl.slot_locks.clone())
                .unwrap_or_default()
        };
        self.feeds
            .iter()
            .map(|f| crate::feed::Feed {
                slot_locks: locks(&f.block, f.source),
                ..f.clone()
            })
            .collect()
    }
}

/// The plan as the host reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The actions of the description.
    pub actions: Vec<ActionView>,
    /// The contract range of each `[[source]]` (`tasks@>=0.2, <0.3`), in order: what the host picks its records by.
    pub sources: Vec<String>,
    /// What to read for each `[[source]]` (range, type, scope), in order: `Sources::connect_wanted` gets these.
    pub wants: Vec<crate::feed::Want>,
    /// Which source feeds which block.
    pub feeds: Vec<crate::feed::Feed>,
    /// The frontend key.
    pub frontend: String,
    /// The title of the window.
    pub title: String,
    /// The style the description names (`default` or none: the style set for the program).
    pub style: Option<String>,
    /// The pages.
    pub pages: Vec<PageView>,
    /// The program menu.
    pub menu: Vec<MenuItem>,
    /// The words the description gives to the heads of its tables, as `(key a component asks, sentence)` (`head_words`).
    pub heads: Vec<(String, String)>,
    /// The views the description declares (`[[view]]`).
    pub views: crate::window_views::DeclaredViews,
    /// Notices of the whole window.
    pub notices: Vec<Coded>,
}
