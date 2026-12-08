//! The frame `tabs` with one name per record (TF-F1, TF-F2), on the board of fs-tasks with its select and board inside the frame
//! (`fixtures/tabs/board-tabs.toml`): the description passes the real catalog, the blocks inside the frame are fed and bound like
//! blocks of the page, the frame is a node with its children, and what cannot be run is said.
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{Blocks, Composition, HostState, Node, compose, feeds_of, view_of, wants_of};

const TEXT: &str = include_str!("fixtures/tabs/board-tabs.toml");
const SET: &str = "set = { from = \"records\", position = \"top\", look = \"tabs\" }";

fn layout(text: &str) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("board.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

fn composed(text: &str) -> Composition {
    compose(&view_of(&layout(text), "en"), &Blocks)
}

#[test]
fn the_strict_check_of_the_real_catalog_finds_no_problem() {
    let doc =
        read_layout(&mut TEXT.as_bytes(), Path::new("board.toml"), Format::Toml).expect("reads");
    let found = doc.check(&Blocks::rules(), &Limits::declared());
    assert!(found.is_ok(), "{:?}", found.err());
}

#[test]
fn the_blocks_inside_the_frame_are_fed_follow_the_choice_and_bind_their_commands() {
    let layout = layout(TEXT);
    let feeds = feeds_of(&layout);
    let fed: Vec<(&str, u32)> = feeds.iter().map(|f| (f.block.as_str(), f.source)).collect();
    assert!(
        fed.contains(&("select", 2)) && fed.contains(&("board", 1)),
        "{fed:?}"
    );
    assert_eq!(wants_of(&layout)[0].follows.as_deref(), Some("boards"));
    let actions = view_of(&layout, "en").actions;
    assert!(
        actions
            .iter()
            .any(|a| a.trigger == "create" && a.at.as_deref() == Some("block:board/boards")),
        "{actions:?}"
    );
}

#[test]
fn the_frame_is_a_node_with_its_names_and_its_tab_and_nothing_lacks() {
    let comp = composed(TEXT);
    let children = comp.screens[0]
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Frame {
                frame, children, ..
            } if frame == "tabs" => Some(children),
            _ => None,
        })
        .expect("the frame is a node");
    let placed: Vec<(&str, &str)> = children
        .iter()
        .filter_map(|n| match n {
            Node::Block { place, block, .. } => Some((place.as_str(), block.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(placed, [("names", "select"), ("tab", "board")]);
    assert_eq!(comp.state, HostState::Ready, "{:?}", comp.lacking);
}

fn codes_of(text: &str) -> Vec<String> {
    composed(text).screens[0]
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Locked { codes, .. } => Some(codes.iter().map(|c| c.code.clone())),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn names_from_places_is_not_built_yet_and_says_so() {
    for set in [
        "set = { from = \"places\" }",
        "set = { position = \"top\" }",
    ] {
        assert_eq!(
            codes_of(&TEXT.replace(SET, set)),
            ["frame-from-not-built"],
            "{set}"
        );
    }
}

#[test]
fn records_want_one_child_at_tab_and_one_that_gives_the_names() {
    let two = TEXT.replace(
        "[[page.place.place]]\nelem = \"block:board/main\"",
        "[[page.place.place]]\nelem = \"block:board/second\"\nat = \"tab\"\nblock = \"table\"\nsource = 1\n\n[[page.place.place]]\nelem = \"block:board/main\"",
    );
    assert_eq!(codes_of(&two), ["frame-records-one-child"]);
    let nameless = TEXT.replace("at = \"names\"", "at = \"tab\"");
    assert_eq!(
        codes_of(&nameless),
        ["frame-records-no-names", "frame-records-one-child"]
    );
}

#[test]
fn an_unknown_look_or_position_is_said_and_the_frame_still_stands() {
    let text = TEXT.replace(
        SET,
        "set = { from = \"records\", position = \"middle\", look = \"carousel\" }",
    );
    let comp = composed(&text);
    let codes: Vec<&str> = comp.notices.iter().map(|c| c.code.as_str()).collect();
    assert!(
        codes.contains(&"frame-look-unknown") && codes.contains(&"frame-position-unknown"),
        "{codes:?}"
    );
    assert_eq!(comp.state, HostState::Ready);
    let plain = composed(TEXT);
    assert!(plain.notices.iter().all(|c| !c.code.starts_with("frame-")));
}

#[test]
fn every_code_of_the_frame_has_words_in_both_languages() {
    let en = fs_forms_run::words(&fs_components_words::Locale::english());
    let de = fs_forms_run::words(&fs_components_words::Locale::parse("de").unwrap());
    for code in [
        "frame-records-one-child",
        "frame-records-no-names",
        "frame-from-not-built",
        "frame-look-unknown",
        "frame-position-unknown",
    ] {
        let (a, b) = (en.plain(code), de.plain(code));
        assert!(a != code && b != code && a != b, "{code}: {a} / {b}");
    }
}

/// The frame as three kinds of "not drawn": locked by its names, by its child count, and without an object in this host.
fn undrawn() -> [String; 3] {
    [
        TEXT.replace(SET, "set = { from = \"places\" }"),
        TEXT.replace("at = \"names\"", "at = \"tab\""),
        TEXT.replace("frame = \"tabs\"", "frame = \"split\""),
    ]
}

#[test]
fn the_blocks_of_a_frame_that_is_not_drawn_are_not_fed_and_get_no_actions() {
    for text in undrawn() {
        let layout = layout(&text);
        assert!(
            feeds_of(&layout)
                .iter()
                .all(|f| f.block != "select" && f.block != "board"),
            "{:?}",
            feeds_of(&layout)
        );
        let wants = wants_of(&layout);
        assert!(wants.iter().all(|w| w.follows.is_none()), "{wants:?}");
        assert!(wants.iter().all(|w| w.forms.is_empty()), "{wants:?}");
        let actions = view_of(&layout, "en").actions;
        let at: Vec<&str> = actions.iter().filter_map(|a| a.at.as_deref()).collect();
        // what stands outside the frame keeps its action
        assert_eq!(at, ["block:board/empty"], "{actions:?}");
    }
}

#[test]
fn a_locked_slot_of_a_block_inside_the_frame_makes_the_window_partial() {
    let mut view = view_of(&layout(TEXT), "en");
    view.pages[0]
        .places
        .iter_mut()
        .find(|p| p.elem == "block:board/main")
        .expect("the board is placed")
        .slot_locks
        .push(fs_forms_run::Coded::new("form-source-unknown"));
    let comp = compose(&view, &Blocks);
    assert_eq!(comp.state, HostState::Partial);
    assert_eq!(comp.lacking, ["tab"]);
}
