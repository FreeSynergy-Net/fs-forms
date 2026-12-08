//! The parser of the scope template on a real description (the board of fs-tasks 0.0.15 with its source 1 scope written as a template):
//! `lanes:column:{selected-list}` is a template that follows the `select`, an unknown word in braces is a notice
//! `host-notice-scope-word-unknown{source, word}` and the source reads nothing (never the raw text).
//!
//! Pattern: Specification (small pure checks over the read description).
//! Mutant (by hand, red): the notices left out of `view_of` -> `an_unknown_word_is_said_and_reads_nothing`.

use fs_types::{BasicValue, Reference};
use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{HostFill, view_of, wants_of};

const TEXT: &str = include_str!("fixtures/b7/tasks-board-4ad14bd.toml");

fn layout_with(scope: &str) -> Layout {
    let text = TEXT.replacen(
        "scope = \"selected-list\"",
        &format!("scope = \"{scope}\""),
        1,
    );
    assert!(
        text.contains(&format!("scope = \"{scope}\"")),
        "the fixture has the scope to replace"
    );
    read_layout(&mut text.as_bytes(), Path::new("board.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

#[test]
fn the_template_is_read_and_follows_the_select() {
    let w = &wants_of(&layout_with("lanes:column:{selected-list}"))[0];
    assert_eq!(w.template.as_deref(), Some("lanes:column:{selected-list}"));
    assert_eq!(w.follows.as_deref(), Some("boards"));
    assert_eq!(w.scope, "", "until a board is chosen nothing is read");
    assert!(w.reads_nothing());
}

#[test]
fn scope_all_is_not_reads_nothing() {
    let w = &wants_of(&layout_with("all"))[0];
    assert_eq!((w.template.as_deref(), w.scope.as_str()), (None, ""));
    assert!(!w.reads_nothing(), "scope all: the reader takes everything");
}

#[test]
fn the_plain_word_stays_the_old_case() {
    let w = &wants_of(&layout_with("selected-list"))[0];
    assert_eq!(w.template, None);
    assert_eq!(w.follows.as_deref(), Some("boards"));
    assert!(
        !w.reads_nothing(),
        "the plain word reads all while nothing is chosen"
    );
}

#[test]
fn an_unknown_word_is_said_and_reads_nothing() {
    let layout = layout_with("lanes:{board}:{selected-list}");
    let w = &wants_of(&layout)[0];
    assert_eq!(
        (
            w.template.as_deref(),
            w.follows.as_deref(),
            w.scope.as_str()
        ),
        (Some("lanes:{board}:{selected-list}"), None, "")
    );
    assert!(w.reads_nothing(), "an unknown word is not `all`");
    let broken = &wants_of(&layout_with("lanes:{open"))[0];
    assert!(broken.reads_nothing() && broken.follows.is_none());
    let n = view_of(&layout, "en").notices;
    let c = n
        .iter()
        .find(|c| c.code == "host-notice-scope-word-unknown")
        .unwrap_or_else(|| panic!("{n:?}"));
    assert!(c.params.contains(&("word".into(), "{board}".into())));
    assert!(c.params.contains(&("source".into(), "1".into())));
}

#[test]
fn a_template_is_no_menu_scope() {
    let view = view_of(&layout_with("lanes:column:{selected-list}"), "en");
    let lines: Vec<_> = view
        .menu
        .iter()
        .filter_map(|i| i.source_scope.as_deref())
        .collect();
    assert!(
        !lines.iter().any(|t| t.contains('{')),
        "the raw text is no scope: {lines:?}"
    );
}

#[test]
fn the_word_opened_of_a_description_reads_nothing_until_the_window_has_an_id() {
    for (text, bound) in [("opened", "urn:x:1"), ("one:{opened}", "one:urn:x:1")] {
        let w = &wants_of(&layout_with(text))[0];
        assert!(w.follows.is_none() && w.reads_nothing(), "{text}");
        assert_eq!(
            w.filled(&HostFill {
                opened: Some(&Reference::parse("urn:x:1").expect("an id")),
                ..HostFill::default()
            })
            .scope,
            bound,
            "{text}"
        );
    }
}
