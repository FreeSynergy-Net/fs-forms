//! The place `empty` of a description (block `empty-state`) is a STATE of the page, not a part that is always there: it is drawn when
//! the records of the page have no row, and then it takes the place of the parts that draw those records (a board without cards is
//! no board, a list without rows is no list); with records present it is not drawn at all. Without a place `empty` nothing changes.
//!
//! Before this rule the place was drawn under a records block that fills the whole height of the window, so with no record the
//! sentence stood below the fold of the scroll area, and with records the state block showed a "not finished yet" placeholder.
//!
//! Pattern: Specification (one predicate "this part is shown for this state of the data") over the parts of a region; pure, so the
//! rule is testable without a window.

use crate::parts::Part;

/// The block of the state this module decides on.
const EMPTY_STATE: &str = "empty-state";

fn is_empty_state(part: &Part) -> bool {
    matches!(part, Part::Block { block, .. } if block == EMPTY_STATE)
}

/// Whether the part draws the records of the page (its block has a form in the contract): that is what the state replaces.
fn draws_records(part: &Part) -> bool {
    matches!(part, Part::Block { block, .. } if !crate::blocks::forms_of(block).is_empty())
}

/// The parts of a region for the state of the data: `has_data` = some form has a row.
///
/// - no part `empty-state` in the region: all parts, unchanged;
/// - records are there: every part but the `empty-state`;
/// - no record: the `empty-state` and the parts that do not draw records (a notice, a side strip), in order.
pub(crate) fn shown(parts: &[Part], has_data: bool) -> Vec<Part> {
    if !parts.iter().any(is_empty_state) {
        return parts.to_vec();
    }
    parts
        .iter()
        .filter(|p| {
            if has_data {
                !is_empty_state(p)
            } else {
                !draws_records(p)
            }
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::shown;
    use crate::parts::Part;
    use crate::place_info::PlaceInfo;

    fn block(place: &str, block: &str) -> Part {
        Part::Block {
            place: place.to_owned(),
            elem: format!("block:x/{place}"),
            block: block.to_owned(),
            title: Some("t".to_owned()),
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
    fn a_part_that_draws_no_records_stays_when_the_state_shows() {
        let parts = [
            block("partial", "partial-notice"),
            block("main", "table"),
            block("empty", "empty-state"),
        ];
        assert_eq!(places(&shown(&parts, false)), vec!["partial", "empty"]);
    }
}
