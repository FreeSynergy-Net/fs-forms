//! The rule of the regions of a page, without a window.
//!
//! Pattern: Specification (a pure function over example parts).

use super::{MIN_MAIN, SIDE_W, split, widths};
use crate::parts::Part;

fn block(place: &str) -> Part {
    Part::Block {
        source: crate::SourceId::UNSAID,
        place: place.to_owned(),
        block: "board".to_owned(),
        title: None,
        text: None,
        elem: String::new(),
        info: crate::place_info::PlaceInfo::default(),
    }
}

#[test]
fn in_a_workbench_the_side_goes_beside_the_main_area_and_the_order_is_kept() {
    let parts = [block("main"), block("side"), block("detail")];
    let r = split("workbench", &parts);
    assert_eq!(r.side, vec![block("side")]);
    assert_eq!(r.main, vec![block("main"), block("detail")]);
}

#[test]
fn a_locked_side_stays_in_the_strip_and_another_frame_has_no_strip() {
    let locked = Part::Locked {
        name: "side".into(),
        lines: vec!["x".into()],
    };
    assert_eq!(
        split("workbench", std::slice::from_ref(&locked)).side,
        vec![locked.clone()]
    );
    let r = split("detail-page", &[block("side"), locked]);
    assert_eq!(r.side, Vec::<Part>::new());
    assert_eq!(r.main.len(), 2);
}

#[test]
fn the_strip_gives_way_in_a_narrow_window_and_the_widths_add_up() {
    assert_eq!(widths(1000.0, false), (0.0, 1000.0));
    assert_eq!(widths(1000.0, true), (SIDE_W, 1000.0 - SIDE_W));
    let (side, main) = widths(400.0, true);
    assert!((side - 80.0).abs() < f32::EPSILON && (main - MIN_MAIN).abs() < f32::EPSILON);
    assert_eq!(widths(100.0, true), (0.0, 100.0));
}
