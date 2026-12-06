//! The heads of the slot `columns` (a source of columns, e.g. the lane list of planning) become the `choices` of the channel `column`,
//! so the board draws the named columns also when they have no card. The channel is the one the block reads (`column`), whatever the
//! binding calls its `grouping`. A list that cannot be used leaves the choices alone and says so (`host-notice-columns-missing`); a lock
//! of the slot `columns` never shuts the lanes.
//!
//! Mutants: choices not set (`the_named_columns_come_...`), slot filter of `about_heads` out (`a_lock_of_columns_...`).
//!
//! Pattern: none (tests).
mod lanes_support;

use fs_forms_bind::SlotRole;
use fs_forms_run::{Coded, Feed, FormData, FormRow, HeadsRef, placed};
use lanes_support::{card, cards_entry, codes, lane, records, rows_entry};

fn columns_feed(grouping: &str) -> Vec<Feed> {
    vec![Feed {
        block: "board".into(),
        source: 1,
        data_type: "Task".into(),
        heads: vec![HeadsRef {
            slot: "columns".into(),
            source: 3,
            data_type: "Lane".into(),
            grouping: grouping.into(),
        }],
        slot_locks: Vec::new(),
    }]
}

fn four() -> Vec<FormRow> {
    vec![
        lane("todo", "To do"),
        lane("doing", "Doing"),
        lane("done", "Done"),
        lane("closed", "Closed"),
    ]
}

fn forms(cards: Vec<FormRow>) -> Vec<FormData> {
    vec![cards_entry(cards), rows_entry(3, "Lane", true, four())]
}

fn choices(p: &fs_forms_run::Placed) -> Vec<(String, String)> {
    p.input
        .channel("column")
        .map(|c| c.choices.clone())
        .unwrap_or_default()
}

fn named() -> Vec<(String, String)> {
    [
        ("todo", "To do"),
        ("doing", "Doing"),
        ("done", "Done"),
        ("closed", "Closed"),
    ]
    .iter()
    .map(|(k, l)| ((*k).to_owned(), (*l).to_owned()))
    .collect()
}

#[test]
fn the_named_columns_come_in_the_order_of_the_source_also_without_a_card() {
    // all cards in `todo`; the other three columns have none
    let p = placed(
        &records(forms(vec![card("t1", "Anna")])),
        "board",
        &columns_feed("column"),
    );
    println!("choices = {:?}", choices(&p));
    assert_eq!(choices(&p), named());
    assert_eq!(codes(&p), Vec::<&str>::new());
    assert_eq!(p.input.rows.len(), 1, "the cards stay");
}

#[test]
fn the_channel_is_the_one_the_block_reads_whatever_the_binding_calls_its_grouping() {
    for grouping in ["board", "column", "nonsense"] {
        let p = placed(
            &records(forms(vec![card("t1", "Anna")])),
            "board",
            &columns_feed(grouping),
        );
        assert_eq!(choices(&p), named(), "grouping = {grouping}");
        assert!(p.input.channel(grouping).is_none() || grouping == "column");
    }
}

#[test]
fn a_card_outside_the_source_is_kept_and_the_source_is_not_extended() {
    let out = FormRow::of(
        "t9",
        &[("title", "t9"), ("column", "later"), ("assignee", "Anna")],
    );
    let p = placed(
        &records(forms(vec![card("t1", "Anna"), out])),
        "board",
        &columns_feed("column"),
    );
    assert_eq!(choices(&p), named(), "the block draws `later` behind them");
    assert_eq!(p.input.rows.len(), 2, "the card is never lost");
}

#[test]
fn a_source_that_is_not_there_leaves_the_choices_and_says_so() {
    let p = placed(
        &records(vec![cards_entry(vec![card("t1", "Anna")])]),
        "board",
        &columns_feed("column"),
    );
    assert_eq!(choices(&p), Vec::new(), "columns of the cards, as before");
    assert_eq!(codes(&p)[0], "host-notice-columns-missing");
    assert_eq!(p.input.heads, None, "the lanes were not asked");
}

#[test]
fn a_lock_of_the_slot_columns_does_not_shut_the_lanes() {
    let mut f = lanes_support::feeds();
    f[0].heads.extend(columns_feed("column").remove(0).heads);
    f[0].slot_locks = vec![
        Coded::new("bind-error-heads-form-missing")
            .for_slot(SlotRole::Heads)
            .in_slot("columns"),
    ];
    let mut all = lanes_support::all_forms();
    all.push(rows_entry(3, "Lane", true, four()));
    let p = placed(&records(all), "board", &f);
    assert!(
        matches!(p.plan, fs_components_kanban::LanePlan::On { .. }),
        "lanes stay on: {:?}",
        codes(&p)
    );
    assert_eq!(
        codes(&p),
        [
            "host-notice-columns-missing",
            "bind-error-heads-form-missing"
        ]
    );
}
