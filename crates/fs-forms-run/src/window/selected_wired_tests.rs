//! The window sets its menu lines again at every choice on a page: a line of a selection (`on = "selected"`) is `Enabled` while a board is
//! chosen on the page in front and `Coming` again when the choice is cleared (real `AppWidget`, the scope of the page).
//!
//! Pattern: none (tests). Mutant (by hand, red): the page scope not signed up (`menus_on_change` out of `screens_of`) -> the line stays
//! `Coming` after the choice and the first test fails.

use crate::{FormAt, SourceId};
use std::sync::Arc;

use fs_components_app::{AppWidget, MenuEntry};
use fs_components_core::page_scope::PageScope;
use fs_components_words::Locale;

use super::window_parts;
use crate::command_params::{DeclaredCommand, declared, param};
use crate::compose::{Composition, HostState, ScreenTree};
use crate::form_data::FormData;
use crate::records::{Records, SideItem};
use crate::style::StyleCell;
use crate::view::{MenuItem, MenuState, View};
use crate::words::words;

const RENAME: &str = "board.rename";
const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

/// Lets `board.rename` run on a record and says it binds the scope `boards`.
struct Planning(Arc<Vec<FormData>>, bool);

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn can_command(&self, _: FormAt<'_>, _command: &str, record: Option<&str>) -> bool {
        record.is_some()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        // `bound`: the command names the scope itself; else (planning 0.1.4) only a `name`, the scope is the one of the source of the entry
        let board = if self.1 {
            param("board", true).with_context("boards")
        } else {
            param("name", true)
        };
        (command == RENAME).then(|| declared(RENAME, vec![board]))
    }
    fn naming_field(&self, _: FormAt<'_>) -> Option<String> {
        Some("name".to_owned())
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.0)
    }
}

fn window() -> (AppWidget, super::PageScopes) {
    window_of(true, None)
}

fn window_of(bound: bool, source_scope: Option<&str>) -> (AppWidget, super::PageScopes) {
    let loc = Locale::english();
    let mut item = MenuItem::new(RENAME, "Rename", MenuState::Coming);
    item.command = Some(RENAME.to_owned());
    item.needs_record = true;
    item.source_scope = source_scope.map(str::to_owned);
    let view = View {
        menu: vec![item],
        ..View::default()
    };
    let comp = Composition {
        state: HostState::Ready,
        screens: ["board", "list"]
            .map(|p| ScreenTree {
                page: p.to_owned(),
                frame: String::new(),
                nodes: Vec::new(),
            })
            .to_vec(),
        lacking: Vec::new(),
        notices: Vec::new(),
    };
    let (w, _, scopes) = window_parts(
        &words(&loc),
        &loc,
        &view,
        &comp,
        Arc::new(Planning(
            Arc::new(vec![crate::write::fixture::data_with(&[BOARD])]),
            bound,
        )),
        Arc::new(StyleCell::default()),
        (
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    )
    .expect("a window");
    (w, scopes)
}

fn find(entries: &[MenuEntry], id: &str) -> Option<bool> {
    entries.iter().find_map(|e| {
        (e.id == id)
            .then_some(e.disabled)
            .or_else(|| find(&e.children, id))
    })
}

fn locked(w: &AppWidget) -> bool {
    w.with_shell(|s| {
        s.menus()
            .iter()
            .find_map(|m| find(&m.entries, RENAME))
            .expect("the line Rename")
    })
}

#[test]
fn a_choice_on_the_page_in_front_opens_the_line_and_clearing_it_locks_it() {
    let (w, scopes) = window();
    assert!(locked(&w), "nothing chosen");
    scopes[0].1.choose("boards", Some(BOARD));
    assert!(!locked(&w), "a board is chosen: the line is open");
    scopes[0].1.choose("boards", None);
    assert!(locked(&w), "the choice is cleared: locked again");
}

#[test]
fn a_choice_on_the_page_behind_does_not_open_the_line_of_the_page_in_front() {
    let (w, scopes) = window();
    scopes[1].1.choose("boards", Some(BOARD));
    assert!(locked(&w), "the page in front chose nothing");
}

#[test]
fn a_command_without_context_follows_the_scope_of_the_source_of_the_entry() {
    let (w, scopes) = window_of(false, Some("boards"));
    assert!(locked(&w), "nothing chosen");
    scopes[0].1.choose("boards", Some(BOARD));
    assert!(
        !locked(&w),
        "a board is chosen: open by the scope of the source"
    );
    scopes[0].1.choose("boards", None);
    assert!(locked(&w), "cleared: locked again");
}
