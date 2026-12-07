//! A locked line that waits for a choice says so: no "coming soon" where the reason is that nothing is chosen on the page, and one
//! sentence that names what (the word `what` of the select of that scope), in English and German.
//!
//! Pattern: none (tests). Mutants (by hand, red): `missing` always `None` -> `a_line_that_waits_for_a_choice_names_it` fails;
//! `missing` that ignores the choice -> `with_a_choice_the_line_is_not_called_waiting` fails; `missing` that does not ask for a select
//! of the scope -> `a_scope_nothing_on_the_page_offers_stays_coming` fails.

use std::sync::Arc;

use fs_components_app::MenuEntry;
use fs_components_core::page_scope::PageScope;
use fs_components_words::Locale;

use super::Click;
use super::tests::{click, description};
use crate::command_params::{DeclaredCommand, declared, param};
use crate::form_at::{FormAt, SourceId};
use crate::menus::program_menus;
use crate::page_scope::HostScope;
use crate::records::{Records, SideItem};
use crate::view::View;
use crate::words::words;

/// A module whose `task.create` takes the board of the page; nothing may be run (the lines stay locked).
struct Planning;

impl Records for Planning {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == "task.create").then(|| {
            declared(
                "task.create",
                vec![param("board", false).with_context("boards")],
            )
        })
    }
    fn can_command(&self, _: FormAt<'_>, _: &str, _: Option<&str>) -> bool {
        false
    }
}

fn setup() -> (Click, Arc<HostScope>) {
    let mut c = click(Arc::new(Planning));
    let scope = HostScope::new();
    c.scope = scope.clone();
    (c, scope)
}

/// The line of the program menu whose word starts with `word`.
fn line(view: &View, c: &Click, lang: &str, word: &str) -> MenuEntry {
    let locale = Locale::from_posix(lang).expect("a locale");
    program_menus(&words(&locale), view, Some(c))
        .into_iter()
        .flat_map(|m| m.entries)
        .find(|e| e.label.starts_with(word))
        .unwrap_or_else(|| panic!("no line {word}"))
}

#[test]
fn a_line_that_waits_for_a_choice_names_it() {
    for (lang, new, rename, why) in [
        (
            "en",
            "New task",
            "Rename board",
            "Nothing is chosen at “Board” yet: choose or create it on this page first.",
        ),
        (
            "de",
            "Neue Aufgabe",
            "Board umbenennen",
            "Bei „Board“ ist noch nichts gewählt: erst auf dieser Seite wählen oder anlegen.",
        ),
    ] {
        let view = description("tasks/board.toml", lang);
        let (c, _) = setup();
        for word in [new, rename] {
            let entry = line(&view, &c, lang, word);
            assert!(entry.disabled, "{word}");
            assert_eq!(entry.label, word, "no `coming soon` on it");
            assert_eq!(entry.reason.as_deref(), Some(why), "{word}");
        }
    }
}

#[test]
fn with_a_choice_the_line_is_not_called_waiting() {
    let view = description("tasks/board.toml", "en");
    let (c, scope) = setup();
    scope.choose("boards", Some("urn:uuid:1"));
    let entry = line(&view, &c, "en", "New task");
    assert_eq!(
        entry.label, "New task (coming soon)",
        "the module still says no"
    );
}

#[test]
fn a_scope_nothing_on_the_page_offers_stays_coming() {
    let mut view = description("tasks/board.toml", "en");
    view.pages.clear();
    let (c, _) = setup();
    let entry = line(&view, &c, "en", "New task");
    assert_eq!(entry.label, "New task (coming soon)");
}
