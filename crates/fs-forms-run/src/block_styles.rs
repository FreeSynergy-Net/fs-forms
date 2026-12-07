//! The style sheets of the blocks a page shows. A widget crate brings its own sheet (`fs_components_kanban::styles()` holds every rule of
//! the board: the grid, the cells, the cards); the surface of a page must hand it to the window, or the board is drawn without its
//! rules (no cell frames, the keyboard ring of the grid around the first column). The blocks name their widget in the contract
//! (`widget` = the crate); this table says which crates bring a sheet. Sheets the page always needs stay in `Page::styles`.
//!
//! Pattern: Strategy table (widget of the contract -> sheet), looked up for the parts a page really has; a sheet comes once.

use crate::frame_run::run_of;
use crate::parts::Part;

/// The function that makes the sheet of a widget.
type Sheet = fn() -> String;

/// The widgets (crates of `fs-components`) whose sheet is not part of the sheets every page loads, with the function that makes it.
const SHEETS: [(&str, Sheet); 1] = [("fs-components-kanban", fs_components_kanban::styles)];

/// The sheets of the widgets of `parts`, each once, in the order of the table.
pub(crate) fn of(parts: &[Part]) -> String {
    let all: Vec<&Part> = parts.iter().flat_map(Part::walk).collect();
    let widgets: Vec<String> = all
        .iter()
        .filter_map(|p| match p {
            Part::Block { block, .. } => crate::blocks::widget_of(block),
            _ => None,
        })
        .collect();
    let mut frames: Vec<&str> = all
        .iter()
        .filter_map(|p| match p {
            Part::Frame { frame, .. } => Some(frame.as_str()),
            _ => None,
        })
        .collect();
    frames.sort_unstable();
    frames.dedup();
    SHEETS
        .iter()
        .filter(|(widget, _)| widgets.iter().any(|w| w == widget))
        .map(|(_, sheet)| sheet())
        .chain(frames.into_iter().map(|f| run_of(f).styles()))
        .collect()
}

/// Every sheet of the table: for a window that may show parts it does not know yet.
pub(crate) fn all() -> String {
    SHEETS.iter().map(|(_, sheet)| sheet()).collect()
}

#[cfg(test)]
mod tests {
    use super::of;
    use crate::parts::Part;
    use crate::place_info::PlaceInfo;

    fn block(name: &str) -> Part {
        Part::Block {
            source: crate::SourceId::UNSAID,
            place: "main".into(),
            elem: "block:x/main".into(),
            block: name.into(),
            title: None,
            text: None,
            info: PlaceInfo::default(),
        }
    }

    #[test]
    fn every_widget_of_the_table_is_named_by_a_block_of_the_contract() {
        for (widget, _) in super::SHEETS {
            assert!(
                crate::blocks::names_widget(widget),
                "{widget}: no block of the contract draws it (a renamed crate would silently load no sheet)"
            );
        }
    }

    #[test]
    fn a_board_brings_the_rules_of_the_board_and_a_page_without_one_does_not() {
        let with = of(&[block("board"), block("board")]);
        assert!(with.contains(".fs-board-grid"), "the grid rules are there");
        assert_eq!(
            with,
            fs_components_kanban::styles(),
            "once, however many boards"
        );
        assert_eq!(of(&[block("empty-state")]), "");
        assert_eq!(of(&[]), "");
    }
}
