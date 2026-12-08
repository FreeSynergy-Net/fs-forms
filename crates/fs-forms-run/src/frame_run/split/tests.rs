//! Pattern: none (tests).

use super::{Axis, Shares};

#[test]
fn the_axis_word_is_row_or_column_and_row_without_a_word() {
    assert_eq!(Axis::of(None), Some(Axis::Row));
    assert_eq!(Axis::of(Some("row")), Some(Axis::Row));
    assert_eq!(Axis::of(Some("column")), Some(Axis::Column));
    assert_eq!(Axis::of(Some("diagonal")), None);
}

#[test]
fn a_divider_gives_its_pane_the_share_of_what_is_left() {
    let even = Shares::even(3);
    assert!((even.of_rest(0) - 100.0 / 3.0).abs() < 1e-9);
    assert!((even.of_rest(1) - 50.0).abs() < 1e-9);
    let said = Shares::read("35 65", 2).expect("reads");
    assert!((said.of_rest(0) - 35.0).abs() < 1e-9);
}

#[test]
fn sizes_that_do_not_name_every_pane_once_are_not_read() {
    for text in ["35", "1 2 3", "0 1", "a b", "-1 2", ""] {
        assert!(Shares::read(text, 2).is_none(), "{text}");
    }
}
