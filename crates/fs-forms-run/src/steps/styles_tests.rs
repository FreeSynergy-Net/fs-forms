//! The window of a description with a board carries the rules of the board (`.fs-board-grid ...`): the style sheet of the window is
//! the one of its surfaces, and the page hands over the sheets of the widgets it shows. Without them the board is drawn without cell
//! frames and the keyboard ring of the grid stands around the first column (found in the starter, container run pin-18).
//!
//! Pattern: none (tests). Mutant (by hand, red): `Page::styles` without `block_styles::of`.

use std::sync::Arc;

use crate::file::FileLink;
use crate::link::LayoutLink;
use crate::write::fixture::{FakeWriter, data, records};

#[test]
fn the_style_sheet_of_a_window_with_a_board_holds_the_rules_of_the_board() {
    let dir =
        tempfile::tempdir_in(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"))
            .unwrap();
    let file = dir.path().join("board.toml");
    std::fs::write(&file, include_str!("../../tests/fixtures/board.toml")).unwrap();
    let locale = crate::words::session_locale();
    let texts = crate::words::words(&locale);
    let view = FileLink::new(file, "en").resolve("", "").unwrap();
    let comp = crate::compose::compose(&view, &crate::blocks::Blocks);
    let writer = Arc::new(FakeWriter::default());
    let widget = crate::window::app_styled(
        &texts,
        &locale,
        &view,
        &comp,
        Arc::new(records(&writer, data())),
        Arc::new(crate::style::StyleCell::default()),
    )
    .unwrap();
    let sheet = widget.styles();
    assert!(
        sheet.contains(".fs-board-grid"),
        "the rules of the board are in the sheet of the window"
    );
}
