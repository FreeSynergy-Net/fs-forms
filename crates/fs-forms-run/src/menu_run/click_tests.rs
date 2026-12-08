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
fn the_views_are_radio_lines_of_the_one_menu_view_and_real_frontends_follow_a_separator() {
    use crate::menus::menus_of;
    use fs_components_commands::FrontendRow;
    let texts = words(&Locale::english());
    let view = description("calendar/calendar.toml", "en");
    let edit = fs_components_app::Menu::new("Edit", Vec::new());
    let rows = [FrontendRow::new("calendar"), FrontendRow::new("dispatch")];
    let menus = menus_of(&texts, &view, &rows, "calendar", (edit, None));
    let menu = menus.last().expect("a menu");
    assert_eq!(menu.label, "View");
    let lines: Vec<&str> = menu.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        lines,
        [
            "month",
            "week",
            "day",
            "agenda",
            "gantt",
            "",
            "layout.frontend.calendar",
            "layout.frontend.dispatch"
        ]
    );
    assert!(menu.entries[..5].iter().all(|e| !e.disabled));
    assert!(menu.entries[0].checked && !menu.entries[1].checked);
}

fn ticked(view: &crate::view::View, c: &Click) -> Vec<String> {
    let texts = words(&Locale::english());
    crate::menus::program_menus(&texts, view, Some(c))
        .iter()
        .flat_map(|m| &m.entries)
        .filter(|e| e.checked)
        .map(|e| e.id.clone())
        .collect()
}

#[test]
fn a_click_switches_the_view_of_the_same_window_and_the_choice_moves_the_tick() {
    use fs_types::CheckedName;
    let view = description("calendar/calendar.toml", "en");
    let mut c = click(Arc::new(NoRecords));
    let mut ctx = (*c.ctx).clone();
    ctx.views = crate::window_views::WindowViews::of(&view);
    c.ctx = Arc::new(ctx);
    assert_eq!(ticked(&view, &c), ["month"]);
    assert!(run(&view.menu, &c, "week"));
    assert_eq!(ticked(&view, &c), ["week"]);
    // what the toolbar of the grid does: it tells the choice it was lent
    let info = crate::place_info::PlaceInfo::default();
    let lent = crate::draw::draw_ctx(
        &c.ctx,
        "calendar-grid",
        (
            "block:calendar/main",
            crate::form_at::SourceId::from_layout(1),
        ),
        ((c.ctx.style)(), false),
        &info,
    );
    let start = fs_components_core::view_choice::ViewName::parse("month").expect("word");
    let choice = lent.view_choice(&start);
    let day = fs_components_core::view_choice::ViewName::parse("day").expect("word");
    choice.show(&day).expect("offered");
    assert_eq!(ticked(&view, &c), ["day"]);
    // the mini month fixes its view: it does not follow
    let mini = crate::place_info::from_set([("view", "month")]);
    assert_eq!(c.ctx.views.drawn("calendar-grid", &mini), "calendar-grid");
    assert!(run(&view.menu, &c, "gantt"));
    assert_eq!(c.ctx.views.drawn("calendar-grid", &info), "timeline");
    assert_eq!(c.ctx.views.drawn("calendar-grid", &mini), "calendar-grid");
}
/// The board has four view lines but its placements name none of them: no line is on or open (before: all four were), so the menu
/// never shows a line that looks open and does nothing. The calendar offers its five views. Mutant (by hand,
/// red): `resolved` that opens every view line.
#[test]
fn only_view_lines_the_description_can_draw_are_open() {
    let board = description("../crates/fs-forms-run/tests/fixtures/board.toml", "en");
    let views: Vec<_> = board.menu.iter().filter(|m| m.is_view()).collect();
    assert_eq!(views.len(), 4, "the fixture has four view lines");
    let c = click(Arc::new(NoRecords));
    for m in resolved(&board, Some(&c)).iter().filter(|m| m.is_view()) {
        assert_eq!(m.state, MenuState::Coming, "{}", m.id);
    }
    let month = description("calendar/calendar.toml", "en");
    let on: Vec<_> = resolved(&month, Some(&c))
        .into_iter()
        .filter(|m| m.is_view() && m.state == MenuState::Enabled)
        .map(|m| m.id)
        .collect();
    assert_eq!(on, ["month", "week", "day", "agenda", "gantt"]);
}

/// A description without `[[view]]` beside a second frontend: one tick, the chosen frontend.
#[test]
fn a_description_without_views_has_one_tick_beside_two_frontends() {
    use crate::menus::menus_of;
    use fs_components_commands::FrontendRow;
    let texts = words(&Locale::english());
    let view = description("../docs/folded-calendar-views/C-F1-monat.toml", "en");
    let edit = fs_components_app::Menu::new("Edit", Vec::new());
    let rows = [FrontendRow::new("month"), FrontendRow::new("dispatch")];
    let c = click(Arc::new(NoRecords));
    let menus = menus_of(&texts, &view, &rows, "month", (edit, Some(&c)));
    let menu = menus.last().expect("a menu");
    let ticks: Vec<&str> = menu
        .entries
        .iter()
        .filter(|e| e.checked)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ticks, ["layout.frontend.month"]);
    assert!(menu.entries.iter().any(|e| e.id == "month" && e.disabled));
}
