//! Pattern: none (tests).

use super::run_of;

#[test]
fn tabs_is_built_and_a_frame_without_an_object_is_the_null_object() {
    assert!(run_of("tabs").builds());
    assert!(!run_of("split").builds() && !run_of("").builds());
    assert!(run_of("tabs").styles().contains(".fs-frame-tabs"));
}
