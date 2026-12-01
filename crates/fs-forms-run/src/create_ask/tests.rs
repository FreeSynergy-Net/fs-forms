//! Tests: the empty state offers one button per action bound to `activate` (the slot takes up to four, fs-components 0.1.4): "New board"
//! always, "New task" only while a board is chosen on the page (`needs` = the `context` that `task.create` declares at its parameter
//! `board`, planning 0.1.1 commands.json). The reading of `needs` from the page scope is the one of the surface (`EmptyState::scope`), the
//! tests ask the scope the same way (`chosen`).
//!
//! Pattern: none (tests). Mutants (by hand, red): only the first action offered; `needs` always `None`; the gate of a button built over
//! all actions of the place (ambiguous gesture, no button at all).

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
use crate::records::{Records, SideItem};
use crate::view::ActionView;

const AT: &str = "block:board/empty";

/// Records of a module that declares the commands of planning and allows all of them; a record is named by `name`.
struct Planning(Vec<DeclaredCommand>);

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _f: &str, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn command_decl(&self, command: &str) -> Option<DeclaredCommand> {
        self.0.iter().find(|c| c.key == command).cloned()
    }
    fn naming_field(&self, _form: &str) -> Option<String> {
        Some("name".to_owned())
    }
}

fn action(command: &str, label: &str) -> ActionView {
    ActionView {
        trigger: "activate".into(),
        at: Some(AT.into()),
        command: command.into(),
        open: None,
        confirm: false,
        label: label.into(),
        hint: String::new(),
    }
}

fn ctx() -> Ctx {
    let text = include_str!("../../tests/fixtures/b8/planning-0.1.1-commands.json");
    let decl = fs_module::read_commands(text, |_| CommandKind::Set).expect("planning commands");
    Ctx {
        style: Arc::new(|| StyleId::Craft),
        records: Arc::new(Planning(decl)),
        say: Arc::new(|key: &str| key.to_owned()),
        actions: Arc::new(vec![
            action("board.create", "New board"),
            action("task.create", "New task"),
        ]),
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
