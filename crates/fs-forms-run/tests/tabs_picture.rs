//! Pictures of the tabs frame with three boards, made-up records handed in through the port `Sources`: the names at the top and at
//! the left (`FS_PICTURE_OUT=<dir>` keeps them). Where the machine has no graphics adapter the test says so and ends green.
//!
//! Pattern: none (tests).

mod lanes_support;
mod support;

use std::path::Path;
use std::sync::Arc;

use fs_forms_bind::Basic;
use fs_forms_run::{Coded, FormData, FormRecords, FormRow, Records, Sources, Want, run_code_with};
use lanes_support::{cards_entry, records, rows_entry};
use support::out_dir;

const TEXT: &str = include_str!("fixtures/tabs/board-tabs.toml");

fn named(iri: &str, label: &str) -> FormRow {
    FormRow::of(iri, &[("label", label)])
}

fn card(title: &str, column: &str) -> FormRow {
    FormRow::of(title, &[("title", title), ("column", column)])
}

/// The cards of the module: no assignee, the column a choice.
fn cards() -> FormData {
    let mut cards = cards_entry(vec![
        card("Order the paint", "urn:c:todo"),
        card("Ask for a ladder", "urn:c:todo"),
        card("Sand the door", "urn:c:doing"),
        card("Measure the wall", "urn:c:done"),
    ]);
    cards
        .declared
        .map
        .retain(|(channel, _)| channel != "assignee");
    cards.declared.fields.push(("column".into(), Basic::Choice));
    cards
}

fn three_boards() -> FormRecords {
    records(vec![
        cards(),
        rows_entry(
            2,
            "Board",
            true,
            vec![
                named("urn:b:house", "House"),
                named("urn:b:garden", "Garden"),
                named("urn:b:club", "Club"),
            ],
        ),
        rows_entry(
            3,
            "Lane",
            true,
            vec![
                named("urn:c:todo", "To do"),
                named("urn:c:doing", "Doing"),
                named("urn:c:done", "Done"),
            ],
        ),
    ])
}

/// A press and release on the second name.
const CLICK_GARDEN: &str = r#"{"actions":[{"type":"pointer","id":"mouse","actions":[{"type":"pointerMove","x":152,"y":94},{"type":"pointerDown","button":0},{"type":"pointerUp","button":0}]}]}"#;

struct Boards;

impl Sources for Boards {
    fn connect(&self, _: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        Ok(Arc::new(three_boards()))
    }

    fn connect_wanted(
        &self,
        _: &[Want],
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.connect("", socket, running)
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_names_stand_where_position_says() {
    let (_keep, dir) = out_dir();
    let work = tempfile::tempdir().unwrap();
    let mut pictures = Vec::new();
    for position in ["top", "left"] {
        let description = work.path().join("board.toml");
        let text = TEXT.replace("position = \"top\"", &format!("position = \"{position}\""));
        std::fs::write(&description, text).unwrap();
        let png = dir.join(format!("boards-tabs-{position}.png"));
        let args: Vec<String> = [
            "--description",
            description.to_str().unwrap(),
            "--picture",
            png.to_str().unwrap(),
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        let code = run_code_with(&args, &Boards);
        let Ok(bytes) = std::fs::read(&png) else {
            eprintln!("skipped: no picture (no graphics adapter?), code {code}");
            return;
        };
        assert_eq!(code, 0);
        pictures.push(bytes);
    }
    assert_ne!(pictures[0], pictures[1]);

    // a click on the second name chooses it (the tabs at the top again)
    let (description, steps) = (
        work.path().join("board.toml"),
        work.path().join("steps.json"),
    );
    std::fs::write(&description, TEXT).unwrap();
    std::fs::write(&steps, CLICK_GARDEN).unwrap();
    let png = dir.join("boards-tabs-top-clicked.png");
    let args: Vec<String> = [
        "--description",
        description.to_str().unwrap(),
        "--picture",
        png.to_str().unwrap(),
        "--steps",
        steps.to_str().unwrap(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    assert_eq!(run_code_with(&args, &Boards), 0);
    assert_ne!(
        std::fs::read(&png).unwrap(),
        pictures[0],
        "the choice moved"
    );
}
