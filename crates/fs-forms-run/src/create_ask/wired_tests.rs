//! Tests of the wiring of `empty_state` itself, in a real window (replay by element id, as `steps/create_tests.rs`): "New board" is
//! there always, "New task" only while a board is chosen on the page. Mutants (by hand, red): the scope not handed to the surface
//! (`New task` never), `needs` not handed on (`New task` always), the notice that swallows the other actions. Where the machine has no
//! graphics adapter the test says so and ends green.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_app::replay::parse;
use fs_components_app::{AppWidget, Element, Screen, Surface};
use fs_components_core::page_scope::PageScope;
use fs_components_widgets::states::EmptyState;

use super::empty_state;
use super::tests::{AT, ctx, ctx_with};
use crate::draw::Ctx;
use crate::parts::Part;

const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";

struct Shown(EmptyState);

impl Surface for Shown {
    fn build(&self, _w: f32, _h: f32) -> Box<dyn Element> {
        Box::new(self.0.build())
    }
}

/// The empty state of the place as the host makes it, for a page with a block that draws a form of the records.
fn state(c: &Ctx) -> EmptyState {
    let (block, _) = crate::blocks::forms_of_blocks().remove(0);
    let part = Part::Block {
        source: crate::SourceId::UNSAID,
        place: "p".into(),
        elem: "e".into(),
        block,
        title: None,
        text: None,
        info: crate::place_info::PlaceInfo::default(),
    };
    empty_state(c, &[part], AT, ("Nothing here", None))
}

/// Whether the window has the element `id`; `None` = no graphics adapter here.
fn has(state: &EmptyState, id: &str) -> Option<bool> {
    let w = AppWidget::new(
        "t",
        vec![Screen::new("p", "p", Arc::new(Shown(state.clone())))],
    )
    .unwrap();
    let plan = parse(&format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":{{"{ELEMENT}":"{id}"}},"x":0,"y":0}}]}}]}}"#
    ))
    .unwrap();
    let out = std::env::temp_dir().join(format!("fs-wired-{}-{id}.png", std::process::id()));
    let got = crate::steps::play(&w, &plan, (800, 500), &out, 2, 1);
    let _ = std::fs::remove_file(&out);
    match got {
        Ok(()) => Some(true),
        Err((m, _)) if m.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({m})");
            None
        }
        Err((_, 2)) => Some(false),
        Err((m, c)) => panic!("{m} ({c})"),
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_empty_state_shows_new_task_only_while_a_board_is_chosen() {
    let c = ctx();
    let s = state(&c);
    let Some(board) = has(&s, "empty-state-action") else {
        return;
    };
    assert!(board, "New board is always there");
    assert_eq!(
        has(&s, "empty-state-action-task-create"),
        Some(false),
        "no board chosen"
    );
    c.scope.choose("boards", Some("urn:uuid:board-1"));
    assert_eq!(
        has(&s, "empty-state-action-task-create"),
        Some(true),
        "a board is chosen"
    );
    c.scope.choose("boards", None);
    assert_eq!(
        has(&s, "empty-state-action-task-create"),
        Some(false),
        "the choice is gone"
    );
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_first_action_that_cannot_ask_does_not_swallow_the_others() {
    // `board.create` declares nothing and the form has no naming channel: the person may, nothing can be asked
    let c = ctx_with(Some("board.create"));
    c.scope.choose("boards", Some("urn:uuid:board-1"));
    let s = state(&c);
    let Some(main) = has(&s, "empty-state-action") else {
        return;
    };
    assert!(main, "the askable action stands as the main button");
    assert_eq!(
        has(&s, "empty-state-text"),
        Some(true),
        "the notice is said as well"
    );
}
