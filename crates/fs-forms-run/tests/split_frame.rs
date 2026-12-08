//! The frame `split` (MT-3), on the manager template filled by the test fill: the frame is a node with its list and its detail, both
//! are fed, the list is the place the detail follows, and what cannot be run or read is said.
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{Blocks, Composition, HostState, Node, compose, feeds_of, view_of, wants_of};

const FILL: &str = include_str!("fixtures/templates/manager.fill.toml");

/// A split with one pane only: a split of format 4 as the fill gives it, minus the detail.
const ONE_PANE: &str = r#"
[[op]]
op = "remove"
kind = "action"
elem = "action:update"

[[op]]
op = "remove"
kind = "action"
elem = "action:delete"

[[op]]
op = "remove"
kind = "block"
elem = "block:records/detail"
"#;

fn layout(text: &str) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("t.fill.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

fn composed(text: &str) -> Composition {
    compose(&view_of(&layout(text), "en"), &Blocks)
}

#[test]
fn the_split_is_a_node_with_its_list_and_its_detail_and_nothing_lacks() {
    let comp = composed(FILL);
    let panes = comp.screens[0]
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Frame {
                frame, children, ..
            } if frame == "split" => Some(children),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the frame is a node: {:?}", comp.screens[0].nodes));
    let placed: Vec<&str> = panes
        .iter()
        .filter_map(|n| match n {
            Node::Block { block, .. } => Some(block.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(placed, ["grid", "detail-page"]);
    assert_eq!(comp.state, HostState::Ready, "{:?}", comp.lacking);
}

#[test]
fn the_blocks_in_the_panes_are_fed_and_the_detail_follows_the_list() {
    let layout = layout(FILL);
    let fed: Vec<(String, u32)> = feeds_of(&layout)
        .into_iter()
        .map(|f| (f.block, f.source))
        .collect();
    assert!(
        fed.contains(&("grid".to_owned(), 1)) && fed.contains(&("detail-page".to_owned(), 2)),
        "{fed:?}"
    );
    assert_eq!(wants_of(&layout)[1].follows.as_deref(), Some("all"));
}

#[test]
fn a_split_with_one_pane_is_said_and_not_drawn() {
    let codes: Vec<String> = composed(&format!("{FILL}\n{ONE_PANE}")).screens[0]
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Locked { codes, .. } => Some(codes.iter().map(|c| c.code.clone())),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(codes, ["frame-split-two-panes"]);
}

#[test]
fn the_words_of_the_split_have_sentences_in_both_languages() {
    for key in [
        "frame-split-two-panes",
        "frame-axis-unknown",
        "frame-sizes-unreadable",
        "frame-split-divider",
    ] {
        for lang in ["en", "de"] {
            let locale = fs_components_words::Locale::parse(lang).unwrap();
            let said = fs_forms_run::words(&locale).plain(key);
            assert!(!said.is_empty() && said != key, "{lang} {key}");
        }
    }
}
