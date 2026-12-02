//! The window tells the records of every choice on a page: a choice reaches `Records::rescope` with the IRI, clearing it with `None`,
//! and the page counts that the sources were read again (real `AppWidget`, the scope of the page). The page behind tells its own scope.
//!
//! Pattern: none (tests). Mutant (by hand, red): `rescope_on_change` out of `screens_of` -> the fake is never called, both tests fail.

use std::sync::Arc;

use fs_components_core::page_scope::PageScope;
use fs_components_words::Locale;

use super::window_parts;
use crate::compose::ScreenTree;
use crate::compose::{Composition, HostState};
use crate::page_scope::rescope_tests::{BOARD, RescopeFake};
use crate::style::StyleCell;
use crate::view::View;
use crate::words::words;

fn window(fake: Arc<RescopeFake>) -> super::PageScopes {
    let loc = Locale::english();
    let comp = Composition {
        state: HostState::Ready,
        screens: ["board", "list"]
            .map(|p| ScreenTree {
                page: p.to_owned(),
                frame: String::new(),
                nodes: Vec::new(),
            })
            .to_vec(),
        lacking: Vec::new(),
        notices: Vec::new(),
    };
    let (_w, _, scopes) = window_parts(
        &words(&loc),
        &loc,
        &View::default(),
        &comp,
        fake,
        Arc::new(StyleCell::default()),
        (
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    )
    .expect("a window");
    scopes
}

#[test]
fn a_choice_on_a_page_reaches_the_records_and_clearing_it_too() {
    let fake = RescopeFake::new(true);
    let scopes = window(fake.clone());
    scopes[0].1.choose("boards", Some(BOARD));
    scopes[0].1.choose("boards", None);
    assert_eq!(
        fake.seen(),
        vec![
            ("boards".to_owned(), Some(BOARD.to_owned())),
            ("boards".to_owned(), None)
        ]
    );
    assert_eq!(scopes[0].1.rescopes(), 2, "counted, the window is woken");
}

#[test]
fn the_page_behind_tells_the_records_through_its_own_scope() {
    let fake = RescopeFake::new(false);
    let scopes = window(fake.clone());
    scopes[1].1.choose("boards", Some(BOARD));
    assert_eq!(fake.seen().len(), 1);
    assert_eq!(
        (scopes[1].1.rescopes(), scopes[0].1.rescopes()),
        (0, 0),
        "the records read nothing: no count"
    );
}
