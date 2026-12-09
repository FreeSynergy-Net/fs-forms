//! Tests: the empty state offers one button per action bound to `activate` (the slot takes up to four, fs-components 0.1.4): "New board"
//! always, "New task" only while a board is chosen on the page (`needs` = the `context` that `task.create` declares at its parameter
//! `board`, planning 0.1.1 commands.json). The reading of `needs` from the page scope is the one of the surface (`EmptyState::scope`), the
//! tests ask the scope the same way (`chosen`).
//!
//! Pattern: none (tests). Mutants (by hand, red): only the first action offered; `needs` always `None`; the gate of a button built over
//! all actions of the place (ambiguous gesture, no button at all).

use crate::{FormAt, SourceId};
use std::sync::Arc;

use fs_components_core::page_scope::PageScope;
use fs_components_mf2::{NoDates, date_names};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_module::CommandKind;

use super::offers;
use crate::after_write::AfterWrite;
use crate::command_params::DeclaredCommand;
use crate::draw::Ctx;
use crate::form_data::FormData;
use crate::records::{Records, SideItem};
use crate::view::ActionView;

pub(super) const AT: &str = "block:board/empty";

/// Records of a module that declares the commands of planning and allows all of them; a record is named by `name`.
pub(super) struct Planning(
    pub Vec<DeclaredCommand>,
    pub Option<String>,
    pub Arc<Vec<FormData>>,
);

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        self.0.iter().find(|c| c.key == command).cloned()
    }
    fn naming_field(&self, _: FormAt<'_>) -> Option<String> {
        self.1.clone()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.2.clone()
    }
}

pub(super) fn action(command: &str, label: &str) -> ActionView {
    ActionView {
        source: crate::SourceId::UNSAID,
        trigger: "activate".into(),
        at: Some(AT.into()),
        command: command.into(),
        open: None,
        confirm: false,
        label: label.into(),
        hint: String::new(),
    }
}

pub(super) fn ctx() -> Ctx {
    ctx_with(None)
}

/// The context with the records of `Planning`; `declared` = the commands (all of planning when `None`), a form the page draws is offered.
pub(super) fn ctx_with(skip: Option<&str>) -> Ctx {
    let text = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");
    let mut decl = fs_module::read_commands(text, |_| CommandKind::Set).expect("planning commands");
    decl.retain(|c| Some(c.key.as_str()) != skip);
    let naming = skip.is_none().then(|| "name".to_owned());
    let (_, forms) = crate::blocks::forms_of_blocks().remove(0);
    let mut data = crate::write::fixture::data();
    forms[0].name().clone_into(&mut data.declared.form.name);
    Ctx {
        views: crate::window_views::WindowViews::default(),
        names: crate::part_names::PartNames::default(),
        style: Arc::new(|| StyleId::Craft),
        records: Arc::new(Planning(decl, naming, Arc::new(vec![data]))),
        say: Arc::new(|key: &str| key.to_owned()),
        actions: Arc::new(vec![
            action("board.create", "New board"),
            action("task.create", "New task"),
        ]),
        selections: Arc::default(),
        locale: Locale::english(),
        mounts: Arc::default(),
        after_write: AfterWrite::default(),
        feeds: Arc::default(),
        clock: Arc::new(crate::clock::SystemClock),
        dates: date_names(&NoDates, &Locale::english()),
        overlays: Arc::new(fs_components_app::BlincOverlays::new(Arc::new(
            |k: &str| k.to_owned(),
        ))),
        scope: crate::page_scope::HostScope::new(),
        panels: Arc::default(),
    }
}

/// What the surface offers now: the names of the offers whose `needs` the scope answers (the rule of `EmptyState`).
fn shown(ctx: &Ctx) -> Vec<String> {
    offers(ctx, "board", AT)
        .into_iter()
        .filter(|o| {
            o.needs
                .as_deref()
                .is_none_or(|scope| ctx.scope.chosen(scope).is_some())
        })
        .map(|o| o.label)
        .collect()
}

#[test]
fn both_actions_are_offers_and_only_the_task_needs_a_board() {
    let c = ctx();
    let got: Vec<_> = offers(&c, "board", AT)
        .into_iter()
        .map(|o| (o.name, o.needs, o.question.origin))
        .collect();
    assert_eq!(
        got,
        [
            ("board-create".to_owned(), None, format!("{AT}-action")),
            (
                "task-create".to_owned(),
                Some("boards".to_owned()),
                format!("{AT}-action-task-create")
            ),
        ]
    );
}

#[test]
fn new_board_is_always_there_and_new_task_only_while_a_board_is_chosen() {
    let c = ctx();
    assert_eq!(shown(&c), ["New board"], "no board chosen");
    c.scope.choose("boards", Some("urn:uuid:board-1"));
    assert_eq!(shown(&c), ["New board", "New task"], "a board is chosen");
    c.scope.choose("boards", None);
    assert_eq!(shown(&c), ["New board"], "the choice is gone again");
}

#[test]
fn each_button_asks_its_own_command() {
    let c = ctx();
    let offers = offers(&c, "board", AT);
    let titles: Vec<_> = offers.iter().map(|o| o.question.ask().title).collect();
    assert_eq!(titles, ["New board", "New task"]);
}
