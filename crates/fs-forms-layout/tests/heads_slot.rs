//! `heads_of` is asked per slot: the slots `columns` and `lanes` of a board both take heads (fs-components 0.2.2), and a grouping of
//! `columns` must never be read as the lanes (and the other way round).
mod support;

use fs_forms_layout::*;
use support::*;

fn grouping(slot: &str, group: &str, source: Option<u32>) -> Item<BindingDoc> {
    item(
        &format!("binding:board/main/{slot}/0"),
        BindingDoc {
            slot: slot.into(),
            nth: 0,
            from: BindFrom::Grouping(group.into()),
            schemes: None,
            source,
        },
    )
}

fn board(bindings: Vec<Item<BindingDoc>>) -> (LayoutDoc, BlockDoc) {
    let d = doc("board");
    let mut b = d.pages[0].v.blocks[0].v.clone();
    b.bindings = bindings;
    (d, b)
}

#[test]
fn the_heads_of_a_slot_are_the_heads_of_that_slot_only() {
    // `columns` comes FIRST in the description: the old "first grouping with a source" answered it for the lanes
    let (d, b) = board(vec![
        grouping("columns", "status", Some(3)),
        grouping("lanes", "assignee", Some(2)),
    ]);
    assert_eq!(d.heads_of(&b, "lanes"), Some((2, "assignee")));
    assert_eq!(d.heads_of(&b, "columns"), Some((3, "status")));
}

#[test]
fn a_board_with_heads_for_its_columns_only_has_no_lanes() {
    let (d, b) = board(vec![grouping("columns", "status", Some(3))]);
    assert_eq!(d.heads_of(&b, "lanes"), None);
    let (d, b) = board(vec![grouping("lanes", "assignee", Some(2))]);
    assert_eq!(d.heads_of(&b, "columns"), None);
}

#[test]
fn a_grouping_without_a_source_of_its_own_has_no_heads() {
    let (d, b) = board(vec![grouping("lanes", "assignee", None)]);
    assert_eq!(d.heads_of(&b, "lanes"), None);
}
