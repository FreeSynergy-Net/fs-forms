//! `delegate_gestures!` forwards `rescope`: a wrapper over records that read again answers `true` and the records inside see the choice.
//! Without it the starter's `HeldRecords` would swallow every choice (the default answers `false`).
//!
//! Pattern: none (tests; a Test Double stands for the records). Mutant (by hand, red): the macro answers only `false` for `rescope`.

use std::sync::Arc;

use crate::page_scope::rescope_tests::{BOARD, RescopeFake};
use crate::records::{Records, SideItem};

struct Wrapper {
    inner: Arc<RescopeFake>,
}

impl Records for Wrapper {
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    crate::delegate_gestures!(me => me.inner);
}

#[test]
fn a_wrapper_with_the_macro_forwards_rescope_and_its_answer() {
    let fake = RescopeFake::new(true);
    let wrapper = Wrapper {
        inner: Arc::clone(&fake),
    };

    assert!(
        wrapper.rescope("boards", Some(BOARD)),
        "the answer comes back"
    );
    assert_eq!(
        fake.seen(),
        vec![("boards".to_owned(), Some(BOARD.to_owned()))],
        "the records inside saw the choice"
    );
}
