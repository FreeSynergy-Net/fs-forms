//! The six tasks descriptions (board, board-plain, board-swimlanes, board-wip, day, list; copies byte for byte of `fs-tasks/forms`)
//! read with the exchange reader and checked STRICTLY against the REAL block catalog of this build, as the people and calendar descriptions.
//! Known gaps (the places `side`, `bar`, `rows`, `add` and the `f-*` of the edit page are not in the frames) are named here by code and
//! element: a NEW problem turns the test red, and so does a gap that is closed (then this table shrinks). On top: the card menu has Edit
//! before Delete and Delete asks first, `activate` is bound only where the block has that slot (a gesture on a block without the slot
//! is `action-invalid`), and every description carries `[sample]` that the test data can be derived from.
//!
//! Pattern: Specification (the rules as small pure checks over the read description); the catalog is the real adapter `Blocks`.

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{
    ActionTarget, BlockDoc, Confirm, ErrorCode, LayoutDoc, Limits, PlaceNode, Trigger,
};
use fs_forms_run::{Blocks, CatalogBlockForms};
use fs_forms_testdata::SampleSpec;

const FILES: [&str; 6] = [
    "board-plain.toml",
    "board-swimlanes.toml",
    "board-wip.toml",
    "board.toml",
    "day.toml",
    "list.toml",
];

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

/// The problems of the strict check as `code elem`, sorted; empty = the description passes.
fn problems(doc: &LayoutDoc) -> Vec<String> {
    let Err(list) = doc.clone().check(&Blocks::rules(), &Limits::declared()) else {
        return Vec::new();
    };
    let mut out: Vec<String> = list
        .iter()
        .map(|c| format!("{} {}", c.code.as_str(), c.param("elem").unwrap_or("")))
        .collect();
    out.sort();
    out
}

/// The known gaps per file (none for the files that pass).
fn known(name: &str) -> Vec<String> {
    let mut v: Vec<String> = match name {
        "board-wip.toml" => vec!["place-takes block:board-wip/bar".into()],
        "day.toml" => vec![
            "place-count page:day".into(),
            "place-unknown block:day/add".into(),
            "place-unknown block:day/rows".into(),
        ],
        "list.toml" => [
            "f-description",
            "f-due",
            "f-labels",
            "f-people",
            "f-percent",
            "f-priority",
            "f-related",
            "f-repeat",
            "f-sensitive",
            "f-status",
            "f-status-ext",
            "f-title",
            "f-zone",
        ]
        .iter()
        .map(|f| format!("place-unknown block:edit/{f}"))
        .collect(),
        _ => Vec::new(),
    };
    v.sort();
    v
}

#[test]
fn there_are_six_tasks_descriptions() {
    let dir = format!("{}/../../forms/tasks", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("forms/tasks")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    names.sort();
    assert_eq!(names, FILES, "the files of forms/tasks");
}

#[test]
fn every_description_keeps_the_planning_catalog_range() {
    // The starter compares the contract range with the version of the module CATALOG (commands.json), not of the crate:
    // planning 0.3.0 has catalog 0.1.1, so `>=0.3.0` would lock every source. The column source exists since catalog 0.1.4 of lanes.
    for name in FILES {
        let text = text_of(name);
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

#[test]
fn the_strict_check_finds_exactly_the_known_gaps() {
    for name in FILES {
        let doc = read(name, &text_of(name));
        assert_eq!(problems(&doc), known(name), "{name}");
    }
}

#[test]
fn edit_comes_before_delete_in_the_menu_and_delete_asks_first() {
    for name in FILES.iter().filter(|n| **n != "list.toml") {
        let doc = read(name, &text_of(name));
        let menu: Vec<_> = doc
            .actions
            .iter()
            .filter(|a| a.v.trigger == Trigger::Menu)
            .map(|a| {
                let ActionTarget::Command { command, .. } = &a.v.target else {
                    panic!("{name}: a menu action without a command");
                };
                (command.as_str(), a.v.confirm)
            })
            .collect();
        assert_eq!(
            menu,
            [("task.edit", None), ("task.delete", Some(Confirm::Confirm))],
            "{name}: menu order and confirm"
        );
    }
}

#[test]
fn a_gesture_on_a_block_without_that_slot_is_refused() {
    // The files that pass the strict check: the same text plus one `activate` at a block that has no such slot must NOT pass.
    for (name, at, trigger) in [
        ("board-plain.toml", "block:board/empty", "menu"),
        (
            "board-swimlanes.toml",
            "block:board-swimlanes/partial",
            "activate",
        ),
    ] {
        let text = text_of(name);
        assert!(problems(&read(name, &text)).is_empty(), "{name} passes");
        let bad = format!(
            "{text}\n[[action]]\nelem = \"action:x\"\nat = \"{at}\"\ntrigger = \"{trigger}\"\nsource = 1\ncommand = \"task.edit\"\n"
        );
        let got = problems(&read(name, &bad));
        assert_eq!(
            got,
            ["action-invalid action:x"],
            "{name}: {trigger} at {at}"
        );
    }
    // `activate` on the edit page (frame `detail-page`): the blocks there are form fields, which have no such slot either.
    let text = text_of("list.toml");
    let bad = format!(
        "{text}\n[[action]]\nelem = \"action:x\"\nat = \"block:edit/f-title\"\ntrigger = \"activate\"\nsource = 1\ncommand = \"task.edit\"\n"
    );
    let got = problems(&read("list.toml", &bad));
    assert!(
        got.iter().any(|p| p.starts_with("action-invalid ")),
        "list.toml: activate at a form field slipped through: {got:?}"
    );
}

#[test]
fn every_description_carries_sample_and_the_test_data_follow() {
    for name in FILES {
        let doc = read(name, &text_of(name));
        let sample = doc.sample.clone();
        assert!(sample.is_some(), "{name}: no [sample]");
        let layout = doc
            .check(&fs_forms_layout::OpenCatalog, &Limits::declared())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let specs = SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
            .unwrap_or_else(|e| panic!("{name}: {:?}", e.code()));
        assert!(!specs.is_empty(), "{name}: no source");
        for s in &specs {
            let set = s.build().unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let slice = set.slices.first().expect("a slice");
            let rows = set
                .rows(&slice.form)
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(rows.len() >= 3, "{name}: {} rows", rows.len());
        }
    }
}

/// The lines of the board menu that work on a selection carry the scope of the source they call (`boards`, source 2), the host's
/// fall-back for a command that binds no scope itself (`board.rename`, `board.delete`); `task.create` (source 1, `selected-list`) none.
#[test]
fn the_board_menu_lines_carry_the_scope_of_their_source() {
    use fs_forms_run::{FileLink, LayoutLink};
    let file = format!(
        "{}/../../forms/tasks/board.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let view = FileLink::new(file, "en")
        .resolve("", "")
        .expect("the description reads");
    let scope = |id: &str| {
        view.menu
            .iter()
            .find(|i| i.id == id)
            .unwrap_or_else(|| panic!("the line {id}"))
            .source_scope
            .clone()
    };
    assert_eq!(scope("board.rename").as_deref(), Some("boards"));
    assert_eq!(scope("board.delete").as_deref(), Some("boards"));
    assert_eq!(scope("task.create"), None);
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
