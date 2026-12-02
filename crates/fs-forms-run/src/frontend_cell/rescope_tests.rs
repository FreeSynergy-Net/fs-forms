//! The page of a window the owner opens (`HostWindows`) tells the records of every choice, also the page made by a change of the
//! frontend (a new page has a new scope).
//!
//! Pattern: none (tests). Mutant (by hand, red): `rescope_on_change` out of `root_page` -> the fake is never called.

use std::sync::Arc;

use fs_components_core::page_scope::PageScope;
use fs_components_words::Locale;

use super::root_page;
use crate::after_write::AfterWrite;
use crate::compose::{Composition, HostState};
use crate::page_scope::rescope_tests::{BOARD, RescopeFake};
use crate::style::StyleCell;
use crate::view::View;
use crate::words::words;

#[test]
fn a_choice_on_the_root_page_reaches_the_records_also_after_a_new_page() {
    let loc = Locale::english();
    let comp = Composition {
        state: HostState::Ready,
        screens: Vec::new(),
        lacking: Vec::new(),
        notices: Vec::new(),
    };
    let fake = RescopeFake::new(true);
    for _ in 0..2 {
        let page = root_page(
            &words(&loc),
            &loc,
            &View::default(),
            &comp,
            fake.clone(),
            Arc::new(StyleCell::default()),
            &std::collections::HashMap::default(),
            AfterWrite::default(),
        );
        page.ctx.scope.choose("boards", Some(BOARD));
        assert_eq!(page.ctx.scope.rescopes(), 1);
    }
    assert_eq!(fake.seen().len(), 2, "each page told them once");
    assert_eq!(
        fake.seen()[0],
        ("boards".to_owned(), Some(BOARD.to_owned()))
    );
}
