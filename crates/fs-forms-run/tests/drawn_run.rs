//! One drawn run per window (review blinc34 M1, M2): open a page, type, resize (live drag), type again, open and close a menu and a
//! dialog, switch to dark, rebuild twice, type and scroll. Blinc 3.4 merges where 3.3 made a fresh tree, so nothing may go dead.
//! `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: none (tests).

mod drawn_common;
mod sample_source;
mod unmarked;

use drawn_common::{Drawn, differing};

const SEARCH: (f32, f32) = (185.0, 188.0);
const LIST: (u32, u32, u32, u32) = (30, 260, 310, 440);
const BAR_BELOW: (u32, u32, u32, u32) = (200, 44, 300, 200);
const WHOLE: (u32, u32, u32, u32) = (0, 0, 1000, 760);
const FIELD: (u32, u32, u32, u32) = (160, 372, 300, 24);
const DETAIL: (u32, u32, u32, u32) = (360, 100, 600, 580);

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn contacts_stay_alive_over_resize_menu_and_dark() {
    let Some(mut w) = Drawn::open("people/P-F4-kontakte", &[]) else {
        return;
    };
    let all = w.shot("contacts-1-open");
    w.click_at(SEARCH.0, SEARCH.1);
    w.type_text("so");
    let typed = w.shot("contacts-2-typed");
    assert!(differing(&all, &typed, LIST) > 500, "typing filters");

    w.drag_resize();
    let resized = w.shot("contacts-3-resized");
    assert!(
        differing(&typed, &resized, LIST) < 100,
        "the search and its list survive a resize"
    );
    w.click_at(SEARCH.0, SEARCH.1);
    w.type_text("o-");
    let again = w.shot("contacts-4-typed-again");
    assert!(differing(&resized, &again, LIST) > 500, "typing still acts");

    w.click_at(273.0, 22.0);
    let menu = w.shot("contacts-5-menu");
    assert!(differing(&again, &menu, BAR_BELOW) > 500, "the menu opens");
    w.ui.key(27);
    w.ui.advance(600);
    w.ui.settle();
    let closed = w.shot("contacts-6-menu-closed");
    assert!(differing(&again, &closed, BAR_BELOW) < 100, "and closes");

    w.go_dark();
    w.drag_resize();
    w.drag_resize();
    let dark = w.shot("contacts-7-dark");
    w.click_at(SEARCH.0, SEARCH.1);
    w.type_text("tar");
    let dark_typed = w.shot("contacts-8-dark-typed");
    assert!(
        differing(&dark, &dark_typed, LIST) > 500,
        "the re-mounted page reacts to typing"
    );
    w.ui.move_to(660.0, 500.0);
    w.ui.scroll(0.0, -300.0);
    w.ui.advance(600);
    w.ui.settle();
    let scrolled = w.shot("contacts-9-dark-scrolled");
    assert!(
        differing(&dark_typed, &scrolled, DETAIL) > 500,
        "and to scrolling"
    );
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_event_dialog_opens_types_over_a_resize_and_closes() {
    let Some(mut w) = Drawn::open("calendar/C-F1-monat", &["event.create"]) else {
        return;
    };
    let page = w.shot("calendar-1-open");
    w.click_at(372.0, 22.0);
    let menu = w.shot("calendar-2-menu");
    assert!(differing(&page, &menu, BAR_BELOW) > 500, "the menu opens");
    w.click_at(368.0, 59.0);
    w.ui.advance(600);
    w.ui.settle();
    let dialog = w.shot("calendar-3-dialog");
    assert!(
        differing(&page, &dialog, WHOLE) > 20_000,
        "the dialog opens"
    );
    w.type_text("Team");
    let typed = w.shot("calendar-4-dialog-typed");
    assert!(
        differing(&dialog, &typed, FIELD) > 40,
        "the field takes text"
    );
    w.drag_resize();
    let resized = w.shot("calendar-5-dialog-resized");
    assert!(
        differing(&typed, &resized, FIELD) < 100,
        "dialog and text survive a resize"
    );
    w.type_text(" lunch");
    let again = w.shot("calendar-6-dialog-typed-again");
    assert!(differing(&resized, &again, FIELD) > 40, "it still types");
    w.click_at(737.0, 437.0);
    w.ui.advance(600);
    w.ui.settle();
    let closed = w.shot("calendar-7-closed");
    assert!(
        differing(&page, &closed, WHOLE) < 500,
        "the dialog closes and the page is back"
    );
    w.click_at(372.0, 22.0);
    let menu = w.shot("calendar-8-menu-again");
    assert!(
        differing(&closed, &menu, BAR_BELOW) > 500,
        "the menu opens again"
    );
}
