//! The column source of the tasks board descriptions: the column list of the chosen board feeds the slot `columns` of every board
//! block (never the slot `lanes`), seen also on mutants of the text; and every description keeps the planning catalog range.
//!
//! Pattern: Specification (the rules as small pure checks over the read description).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{BlockDoc, LayoutDoc, PlaceNode};

fn text_of(name: &str) -> String {
    let path = format!("{}/../../forms/tasks/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

fn read(name: &str, text: &str) -> LayoutDoc {
    read_layout(&mut text.as_bytes(), Path::new(name), Format::Toml)
        .unwrap_or_else(|e| panic!("{name}: the exchange reader says {e:?}"))
}

/// Every description of `forms/tasks` (the file count itself is held by `tasks_descriptions.rs`).
fn all_files() -> Vec<String> {
    let dir = format!("{}/../../forms/tasks", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("forms/tasks")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    names.sort();
    names
}

#[test]
fn every_description_keeps_the_planning_catalog_range() {
    // The starter compares the contract range with the version of the module CATALOG (commands.json), not of the crate:
    // planning 0.3.0 has catalog 0.1.1, so `>=0.3.0` would lock every source. The column source exists since catalog 0.1.4 of lanes.
    for name in all_files() {
        let text = text_of(&name);
        let contracts: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("contract = "))
            .collect();
        assert!(!contracts.is_empty(), "{name}: no contract line");
        for line in contracts {
            assert_eq!(
                line, "contract = \"planning@>=0.1.0, <0.2.0\"",
                "{name}: the range of the module"
            );
        }
    }
}

/// The four board descriptions: each lists the columns of the chosen board as a source of its own.
const BOARDS: [&str; 4] = [
    "board-plain.toml",
    "board-swimlanes.toml",
    "board-wip.toml",
    "board.toml",
];

/// The scope of the column list of the chosen board (type `Lane`): the host puts the board of the select in place of the word.
const COLUMN_SCOPE: &str = "lanes:column:{selected-list}";

/// `None` when the column-list source is bound the right way: to the slot `columns` of every board block (the catalog gives that slot
/// `heads = rows@^1.0.0`, fs-components 0.2.2), and NOT to the slot `lanes`; else the reason. One answer per description, so a
/// mutant of the text can be shown to fail without a panic.
fn column_source_misplaced(doc: &LayoutDoc) -> Option<String> {
    let numbers: Vec<u32> = (1..)
        .zip(&doc.sources)
        .filter(|(_, s)| {
            s.v.data_type == "Lane" && s.v.scope.as_ref().is_some_and(|x| x.text() == COLUMN_SCOPE)
        })
        .map(|(n, _)| n)
        .collect();
    let [n] = numbers[..] else {
        return Some(format!(
            "expected ONE source `{COLUMN_SCOPE}`, found {numbers:?}"
        ));
    };
    // the blocks of the first level, as the host draws them (flat blocks and the block leaves of the place tree; `feed::blocks_of`)
    let blocks: Vec<&BlockDoc> = doc
        .pages
        .iter()
        .flat_map(|p| {
            let flat = p.v.blocks.iter().map(|b| &b.v);
            let tree = p.v.places.iter().filter_map(|n| match &n.v {
                PlaceNode::Block(b) => Some(b),
                _ => None,
            });
            flat.chain(tree)
        })
        .filter(|b| b.bindings.iter().any(|x| x.v.slot == "columns"))
        .collect();
    if blocks.is_empty() {
        return Some("no block binds the slot `columns`".into());
    }
    for b in blocks {
        if doc.heads_of(b, "columns").map(|h| h.0) != Some(n) {
            return Some(format!(
                "the slot `columns` takes its heads from {:?}, not from source {n}",
                doc.heads_of(b, "columns")
            ));
        }
        if doc.heads_of(b, "lanes").map(|h| h.0) == Some(n) {
            return Some(format!(
                "the slot `lanes` takes source {n}, the column list"
            ));
        }
    }
    None
}

#[test]
fn the_column_list_feeds_the_slot_columns_and_never_the_lanes() {
    for name in BOARDS {
        let doc = read(name, &text_of(name));
        assert_eq!(column_source_misplaced(&doc), None, "{name}");
    }
}

/// Mutants of the text: the column list moved to the slot `lanes`, or its `source` taken away. Each must be seen.
#[test]
fn a_column_list_at_the_wrong_slot_is_seen() {
    for name in BOARDS {
        let text = text_of(name);
        let at = text
            .find("slot = \"columns\"")
            .unwrap_or_else(|| panic!("{name}: no binding of `columns`"));
        let end = at + text[at..].find("\n\n").expect("end of the binding");
        let binding = &text[at..end];
        assert!(
            binding.contains("\nsource = "),
            "{name}: the binding of `columns` has no `source`"
        );
        let moved = binding.replace("slot = \"columns\"", "slot = \"lanes\"");
        let dropped: String = binding
            .lines()
            .filter(|l| !l.starts_with("source = "))
            .collect::<Vec<_>>()
            .join("\n");
        for (what, bad) in [("moved to lanes", moved), ("source dropped", dropped)] {
            let mutant = format!("{}{bad}{}", &text[..at], &text[end..]);
            let doc = read(name, &mutant);
            assert!(
                column_source_misplaced(&doc).is_some(),
                "{name}: the mutant `{what}` was not seen"
            );
        }
    }
}
