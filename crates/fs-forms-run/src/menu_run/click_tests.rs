//! The click on a line of the program menu (second half of the tests of `menu_run`, split for size): an open line opens the dialog of
//! its command, a locked line or a line of a selection opens nothing, the view line of the description stands in the one menu view.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};

use super::tests::{MAKE, click, description, may, only};
use super::{Click, resolved, run};
use crate::records::{NoRecords, Records};
use crate::view::{MenuItem, MenuState};
use crate::words::words;
use fs_components_words::Locale;

/// An overlays double that records the titles of the dialogs it was asked to open.
#[derive(Default)]
struct Rec(Mutex<Vec<String>>);

impl Overlays for Rec {
    fn open_menu(&self, _: MenuRequest) {}
    fn ask(&self, req: AskRequest) {
        self.0.lock().unwrap().push(req.ask.title);
    }
    fn toast(&self, _: &str, _: bool) {}
}

fn click_rec(records: Arc<dyn Records>) -> (Click, Arc<Rec>) {
    let rec = Arc::new(Rec::default());
    let mut c = click(records);
    c.overlays = rec.clone();
    (c, rec)
}

fn make_line(state: MenuState) -> MenuItem {
    let mut i = MenuItem::new(MAKE, "New", state);
    i.command = Some(MAKE.to_owned());
    i
}

#[test]
fn a_click_on_an_open_line_opens_the_dialog_of_its_command_once() {
    let (c, rec) = click_rec(may(true));
    let items = resolved(&only(make_line(MenuState::Coming)), Some(&c));
    assert!(run(&items, &c, MAKE));
    assert_eq!(rec.0.lock().unwrap().len(), 1, "one dialog");
}

#[test]
fn a_click_opens_nothing_without_the_may_of_the_page_or_on_a_line_of_a_selection() {
    let (c, rec) = click_rec(may(false));
    let items = resolved(&only(make_line(MenuState::Coming)), Some(&c));
    assert!(
        run(&items, &c, MAKE),
        "the line is known, so the click is taken"
    );
    assert!(rec.0.lock().unwrap().is_empty(), "no `may`: no dialog");
    let (c, rec) = click_rec(may(true));
    let mut sel = make_line(MenuState::Enabled);
    sel.needs_record = true;
    assert!(run(&[sel], &c, MAKE));
    let hidden = make_line(MenuState::Hidden);
    assert!(run(&[hidden], &c, MAKE));
    assert!(
        rec.0.lock().unwrap().is_empty(),
        "selection and hidden: no dialog"
    );
}

#[test]
fn an_unknown_id_or_a_view_line_is_not_taken_so_the_frontend_handler_goes_on() {
    let (c, rec) = click_rec(may(true));
    let items = [
        make_line(MenuState::Enabled),
        MenuItem::new("month", "Month", MenuState::Coming),
    ];
    assert!(!run(&items, &c, "layout.frontend.x"));
    assert!(!run(&items, &c, "month"));
    assert!(rec.0.lock().unwrap().is_empty());
}

#[test]
fn the_view_line_of_the_description_stands_in_the_one_menu_view_of_the_host_not_in_a_second_one() {
    use crate::menus::menus_of;
    use fs_components_commands::FrontendRow;
    let l = Locale::english();
    let texts = words(&l);
    let view = description("calendar/C-F1-monat.toml", "en");
    let edit = fs_components_app::Menu::new("Edit", Vec::new());
    let rows = [
        FrontendRow::new("calendar-month"),
        FrontendRow::new("calendar-week"),
    ];
    let menus = menus_of(&texts, &view, &rows, "calendar-month", (edit.clone(), None));
    let titles: Vec<&str> = menus.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(
        titles,
        ["Event", "Calendar", "Edit", "View"],
        "one View, not two"
    );
    let lines: Vec<&str> = menus[3].entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        lines,
        [
            "month",
            "layout.frontend.calendar-month",
            "layout.frontend.calendar-week"
        ],
        "the view of the description first, then the frontends"
    );
    // one tick in the group: the chosen frontend; the line of the description only names the view (shown, not ticked, not chosen)
    let ticked: Vec<&str> = menus[3]
        .entries
        .iter()
        .filter(|e| e.checked)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ticked, ["layout.frontend.calendar-month"]);
    assert!(menus[3].entries[0].disabled);
    // one frontend only: no choice of frontends, the description's own view line stays
    let alone = menus_of(&texts, &view, &rows[..1], "calendar-month", (edit, None));
    let view_menu = alone.last().expect("a menu");
    assert_eq!(view_menu.label, "View");
    assert_eq!(view_menu.entries.len(), 1);
    assert!(
        view_menu.entries[0].checked,
        "no choice: the description IS that view"
    );
    assert!(!view_menu.entries[0].disabled, "no `coming soon`");
}

/// The board has four view lines but its placements name none of them: no line is on or open (before: all four were), so the menu
/// never shows a line that looks open and does nothing. The calendar names one `view=` and exactly that line is on. Mutant (by hand,
/// red): `resolved` that opens every view line.
#[test]
fn only_the_view_line_the_description_draws_is_open() {
    let board = description("../crates/fs-forms-run/tests/fixtures/board.toml", "en");
    let views: Vec<_> = board.menu.iter().filter(|m| m.command.is_none()).collect();
    assert_eq!(views.len(), 4, "the fixture has four view lines");
    let c = click(Arc::new(NoRecords));
    for m in resolved(&board, Some(&c))
        .iter()
        .filter(|m| m.command.is_none())
    {
        assert_eq!(m.state, MenuState::Coming, "{}", m.id);
    }
    let month = description("calendar/C-F1-monat.toml", "en");
    let on: Vec<_> = resolved(&month, Some(&c))
        .into_iter()
        .filter(|m| m.command.is_none() && m.state == MenuState::Enabled)
        .map(|m| m.id)
        .collect();
    assert_eq!(on, ["month"]);
}
