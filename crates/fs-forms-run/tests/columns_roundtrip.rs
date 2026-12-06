//! A columns source that cannot be used must not shut the lanes on the next draw: the notices of `placed` become the slot locks of the
//! place (`show_notices`) and come back as `Feed.slot_locks` (`feeds_now`). Also: an empty, readable source empties the choices.
//!
//! Mutant: `in_slot` removed in the error branch of `placed` turns `broken_columns_...` red (the empty-source test pins the behaviour only).
//!
//! Pattern: none (tests).
mod lanes_support;
use fs_forms_run::{Feed, HeadsRef, placed};
use lanes_support::{all_forms, card, cards_entry, codes, feeds, lane, records, rows_entry};

fn with_columns() -> Vec<Feed> {
    let mut f = feeds();
    f[0].heads.push(HeadsRef {
        slot: "columns".into(),
        source: 3,
        data_type: "Lane".into(),
        grouping: "column".into(),
    });
    f
}

#[test]
fn broken_columns_do_not_shut_the_lanes_on_the_next_draw() {
    let mut f = with_columns();
    let mut all = all_forms();
    all.push(rows_entry(3, "Other", true, vec![lane("todo", "To do")]));
    let first = placed(&records(all.clone()), "board", &f);
    assert!(matches!(
        first.plan,
        fs_components_kanban::LanePlan::On { .. }
    ));
    assert_eq!(codes(&first)[0], "host-notice-columns-missing");
    f[0].slot_locks = first.notices.clone();
    let second = placed(&records(all), "board", &f);
    assert!(
        matches!(second.plan, fs_components_kanban::LanePlan::On { .. }),
        "lanes shut by columns: {:?}",
        codes(&second)
    );
    assert!(!codes(&second).contains(&"host-notice-lanes-missing"));
}

#[test]
fn an_empty_readable_source_empties_the_choices() {
    let mut f = with_columns();
    f[0].heads.retain(|h| h.slot == "columns");
    let p = placed(
        &records(vec![
            cards_entry(vec![card("t1", "Anna")]),
            rows_entry(3, "Lane", true, Vec::new()),
        ]),
        "board",
        &f,
    );
    let c = p.input.channel("column").map(|c| c.choices.clone());
    assert_eq!(c, Some(Vec::new()), "the source wins: {:?}", codes(&p));
}
