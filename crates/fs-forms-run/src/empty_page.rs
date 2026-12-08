//! The place `empty` of a description (block `empty-state`) is a STATE of the page, not a part that is always there: it is drawn when
//! records it stands for have no row, and then it takes the place of the parts that draw nothing (a board without cards is no board,
//! a list without rows is no list); with such records present it is not drawn at all. Without a place `empty` nothing changes.
//!
//! The records it stands for are the ones its actions make (`[[action]] trigger = "activate"` at the place, their `source`): a
//! calendar that has calendars but no appointment IS empty. A state without an action stands for all records of the page. A part whose
//! own source has rows keeps standing (the `select` of the calendars, without which nothing could be chosen).
//!
//! Before this rule the place was drawn under a records block that fills the whole height of the window, so with no record the
//! sentence stood below the fold of the scroll area, and with records the state block showed a "not finished yet" placeholder.
//!
//! Pattern: Specification (one predicate "this part is shown for this state of the data") over the parts of a region; pure, so the
//! rule is testable without a window.

use crate::form_at::SourceId;
use crate::parts::Part;
use crate::view::ActionView;

/// The block of the state this module decides on.
const EMPTY_STATE: &str = "empty-state";

fn is_empty_state(part: &Part) -> bool {
    matches!(part, Part::Block { block, .. } if block == EMPTY_STATE)
}

/// The parts built, returned in the order of `parts`, with the empty state BUILT after all others: its buttons ask the choice of the
/// page when they are built, and a `select` makes its start choice when IT is built. Built in the order of the page the state (which
/// stands first) would ask before anything was chosen, and a first drawing would have no button.
pub(crate) fn state_built_last<T>(parts: &[Part], mut build: impl FnMut(&Part) -> T) -> Vec<T> {
    let mut order: Vec<(usize, &Part)> = parts.iter().enumerate().collect();
    order.sort_by_key(|(_, p)| is_empty_state(p));
    let mut done: Vec<(usize, T)> = order.into_iter().map(|(n, p)| (n, build(p))).collect();
    done.sort_by_key(|(n, _)| *n);
    done.into_iter().map(|(_, b)| b).collect()
}

/// Whether the part draws the records of the page (its block has a form in the contract): that is what the state replaces.
fn draws_records(part: &Part) -> bool {
    part.walk().into_iter().any(
        |p| matches!(p, Part::Block { block, .. } if !crate::blocks::forms_shown(block).is_empty()),
    )
}

/// Whether the part keeps standing without a record: its block declares `empty = "keep"` in the contract (a time grid is the frame
/// in which the first record will land), so the notice goes BESIDE it, as `partial-notice` does.
fn is_kept(part: &Part) -> bool {
    part.walk()
        .into_iter()
        .any(|p| matches!(p, Part::Block { block, .. } if crate::blocks::keeps_when_empty(block)))
}

/// Whether a block that stays and fills the page follows `part` (a part of `parts`): then `part` takes from its height. The empty
/// state is not counted, it is drawn after the block.
pub(crate) fn stands_above_a_kept_block(parts: &[Part], part: &Part) -> bool {
    !is_empty_state(part)
        && parts
            .iter()
            .skip_while(|p| !std::ptr::eq(*p, part))
            .skip(1)
            .any(|p| is_kept(p) || crate::frame_run::fills(p))
}

/// Whether a block that says a `text` of its own stands as that sentence now: it draws records, is not kept when empty, and its
/// source has no row (the detail beside a list before anything is chosen).
pub(crate) fn speaks_for_itself(
    block: &str,
    source: SourceId,
    has: &dyn Fn(SourceId) -> bool,
) -> bool {
    !crate::blocks::forms_shown(block).is_empty()
        && !crate::blocks::keeps_when_empty(block)
        && !has(source)
}

/// The sources whose records the empty state `elem` stands for: those of the actions bound to `activate` there.
fn stands_for(actions: &[ActionView], elem: &str) -> Vec<SourceId> {
    actions
        .iter()
        .filter(|a| a.trigger == "activate" && a.at.as_deref() == Some(elem))
        .map(|a| a.source)
        .collect()
}

/// Whether the records the empty state `elem` stands for are missing; `has` says whether a source has a row (unsaid = any source).
pub(crate) fn is_missing(
    actions: &[ActionView],
    elem: &str,
    has: &dyn Fn(SourceId) -> bool,
) -> bool {
    let sources = stands_for(actions, elem);
    if sources.is_empty() {
        !has(SourceId::UNSAID)
    } else {
        !sources.into_iter().any(has)
    }
}

/// The parts of a region for the state of the data.
///
/// - no part `empty-state` in the region: all parts, unchanged;
/// - its records are there: every part but the `empty-state`;
/// - its records are missing: the `empty-state`, the parts that do not draw records (a notice, a side strip), the parts whose own source
///   has rows and the blocks with `empty = "keep"` (a month grid stays); the `empty-state` comes first (stable sort), the others keep
///   their order.
pub(crate) fn shown(
    parts: &[Part],
    actions: &[ActionView],
    has: &dyn Fn(SourceId) -> bool,
) -> Vec<Part> {
    let Some(elem) = parts.iter().find_map(|p| match p {
        Part::Block { block, elem, .. } if block == EMPTY_STATE => Some(elem.as_str()),
        _ => None,
    }) else {
        return parts.to_vec();
    };
    let missing = is_missing(actions, elem, has);
    let own = |p: &Part| {
        p.walk().into_iter().any(|p| matches!(p, Part::Block { source, .. } if *source != SourceId::UNSAID && has(*source)))
    };
    let mut out: Vec<Part> = parts
        .iter()
        .filter(|p| {
            if missing {
                !draws_records(p) || is_kept(p) || own(p)
            } else {
                !is_empty_state(p)
            }
        })
        .cloned()
        .collect();
    if missing {
        // a kept block fills the height of the window: the notice stands ABOVE it, or it would sit below the fold of the scroll area
        out.sort_by_key(|p| !is_empty_state(p));
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::form_at::SourceId;
    use crate::parts::Part;
    use crate::place_info::PlaceInfo;
    use crate::view::ActionView;

    /// A page whose empty state has no action: it stands for all records.
    fn shown(parts: &[Part], has_data: bool) -> Vec<Part> {
        super::shown(parts, &[], &|_| has_data)
    }

    /// A calendar: appointments (source 1) are what the empty state makes, calendars (source 2) are there.
    #[test]
    fn the_state_stands_for_the_records_its_action_makes_and_the_choice_stays() {
        let of = |place: &str, name: &str, n: u32| match block(place, name) {
            Part::Block {
                place,
                elem,
                block,
                title,
                text,
                info,
                ..
            } => Part::Block {
                source: SourceId::from_layout(n),
                place,
                elem,
                block,
                title,
                text,
                info,
            },
            other => other,
        };
        let parts = [
            of("panel", "select", 2),
            of("main", "table", 1),
            of("empty", "empty-state", 0),
        ];
        let create = [ActionView {
            source: SourceId::from_layout(1),
            trigger: "activate".into(),
            at: Some("block:x/empty".into()),
            command: "event.create".into(),
            open: None,
            confirm: false,
            label: String::new(),
            hint: String::new(),
        }];
        let has = |s: SourceId| s != SourceId::from_layout(1);
        assert_eq!(
            places(&super::shown(&parts, &create, &has)),
            vec!["empty", "panel"]
        );
        assert_eq!(
            places(&super::shown(&parts, &create, &|_| true)),
            vec!["panel", "main"]
        );
    }

    fn block(place: &str, block: &str) -> Part {
        Part::Block {
            source: crate::SourceId::UNSAID,
            place: place.to_owned(),
            elem: format!("block:x/{place}"),
            block: block.to_owned(),
            title: Some("t".to_owned()),
            text: None,
            info: PlaceInfo::default(),
        }
    }

    fn places(parts: &[Part]) -> Vec<&str> {
        parts
            .iter()
            .map(|p| match p {
                Part::Block { place, .. } => place.as_str(),
                _ => "",
            })
            .collect()
    }

    #[test]
    fn without_a_record_the_state_takes_the_place_of_the_records_block() {
        let parts = [block("main", "board"), block("empty", "empty-state")];
        assert_eq!(places(&shown(&parts, false)), vec!["empty"]);
    }

    #[test]
    fn with_records_the_state_is_not_drawn_and_the_records_stay() {
        let parts = [block("main", "board"), block("empty", "empty-state")];
        assert_eq!(places(&shown(&parts, true)), vec!["main"]);
    }

    #[test]
    fn a_page_without_the_state_is_never_changed() {
        let parts = [block("main", "board"), block("partial", "partial-notice")];
        assert_eq!(shown(&parts, false), parts.to_vec());
        assert_eq!(shown(&parts, true), parts.to_vec());
    }

    #[test]
    fn a_block_with_empty_keep_stays_below_the_state_without_a_record() {
        let parts = [
            block("side", "calendar-grid"),
            block("main", "calendar-grid"),
            block("empty", "empty-state"),
        ];
        assert_eq!(places(&shown(&parts, false)), vec!["empty", "side", "main"]);
        assert_eq!(places(&shown(&parts, true)), vec!["side", "main"]);
    }

    #[test]
    fn only_a_kept_block_is_kept_a_board_still_goes() {
        let parts = [
            block("a", "calendar-grid"),
            block("b", "board"),
            block("empty", "empty-state"),
        ];
        assert_eq!(places(&shown(&parts, false)), vec!["empty", "a"]);
        assert!(crate::blocks::keeps_when_empty("calendar-grid"));
        assert!(!crate::blocks::keeps_when_empty("board"));
    }

    #[test]
    fn a_part_that_draws_no_records_stays_when_the_state_shows() {
        let parts = [
            block("partial", "partial-notice"),
            block("main", "table"),
            block("empty", "empty-state"),
        ];
        assert_eq!(places(&shown(&parts, false)), vec!["empty", "partial"]);
    }

    #[test]
    fn a_records_block_speaks_for_itself_only_while_its_source_has_no_row() {
        let two = SourceId::from_layout(2);
        assert!(super::speaks_for_itself("detail-page", two, &|_| false));
        assert!(!super::speaks_for_itself("detail-page", two, &|_| true));
        // a kept block stays itself, a block without records has nothing to wait for
        assert!(!super::speaks_for_itself("calendar-grid", two, &|_| false));
        assert!(!super::speaks_for_itself("partial-notice", two, &|_| false));
    }

    #[test]
    fn the_state_is_built_last_and_stays_where_it_stands() {
        let parts = [
            block("empty", "empty-state"),
            block("panel", "select"),
            block("main", "table"),
        ];
        let mut built = Vec::new();
        let shown = super::state_built_last(&parts, |p| {
            built.push(p.place().to_owned());
            p.place().to_owned()
        });
        assert_eq!(built, ["panel", "main", "empty"]);
        assert_eq!(shown, ["empty", "panel", "main"]);
    }
}
