//! The program menu from the real descriptions: the titles and words are the description's (German and English), a line is open only
//! when the page may run its command AND a click has something to do, a line of a selection never is, `Hidden` is not shown.
//!
//! Pattern: none (tests). Mutants (by hand, red): `resolved` that opens a view line only with a click (a view line `Coming`), and `resolved` that never opens a line (everything `Coming` as before) fails
//! `a_command_the_page_may_run_is_open_and_one_it_may_not_stays_coming`.

use std::sync::Arc;

use fs_components_words::Locale;

use super::{Click, resolved, run};
use crate::after_write::AfterWrite;
use crate::clock::SystemClock;
use crate::file::FileLink;
use crate::link::LayoutLink;
use crate::menus::program_menus;
use crate::records::{NoRecords, Records};
use crate::view::{MenuItem, MenuState, View};
use crate::window::ctx_of;
use crate::words::words;
use crate::write::fixture::{FakeWriter, data, records};
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};
use std::sync::Mutex;

const MAKE: &str = "event.create";

fn description(file: &str, lang: &str) -> View {
    let path = format!("{}/../../forms/{file}", env!("CARGO_MANIFEST_DIR"));
    FileLink::new(path, lang)
        .resolve("", "")
        .expect("the description reads")
}

fn click(records: Arc<dyn Records>) -> Click {
    let locale = Locale::english();
    Click::of(&ctx_of(
        &words(&locale),
        &locale,
        &View::default(),
        records,
        Arc::new(crate::style::StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    ))
}

/// Records whose page may run `MAKE` (or not).
fn may(yes: bool) -> Arc<dyn Records> {
    let mut d = data();
    d.commands.push(MAKE.to_owned());
    if yes {
        d.may.push(MAKE.to_owned());
    }
    Arc::new(records(&Arc::new(FakeWriter::default()), d))
}

fn titles(view: &View, lang: &str) -> Vec<String> {
    let l = Locale::from_posix(lang).expect("a locale");
    program_menus(&words(&l), view, None)
        .iter()
        .map(|m| m.label.clone())
        .collect()
}

#[test]
fn the_titles_and_words_of_the_menu_are_the_descriptions_in_both_languages() {
    for (lang, menu, new, view_menu) in [
        ("en", "Event", "New", "View"),
        ("de", "Termin", "Neu", "Ansicht"),
    ] {
        let view = description("calendar/C-F1-monat.toml", lang);
        assert_eq!(titles(&view, lang), [menu, view_menu], "{lang}");
        let make = view.menu.iter().find(|m| m.id == MAKE).expect("the line");
        assert_eq!(make.label, new, "{lang}: the word, never `{MAKE}`");
        assert_eq!(make.group, menu);
        assert!(view.menu.iter().all(|m| m.label != m.id), "{lang}");
    }
}

#[test]
fn a_line_without_a_label_takes_the_words_of_its_command_never_the_bare_name() {
    // C-F1 with the `label` of its "New" line taken out: the words of the action `event-create` are there and are used
    // a checkout on Windows may turn the line ends into CRLF: the text is made LF first, the test does not depend on the checkout
    let text = include_str!("../../../../forms/calendar/C-F1-monat.toml").replace("\r\n", "\n");
    let cut = text.replacen("label = \"menu-new\"\n", "", 1);
    assert_ne!(cut, text, "the line was there");
    let dir = std::env::temp_dir().join(format!("fs-menu-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join("c.toml");
    std::fs::write(&file, cut).expect("written");
    let view = FileLink::new(&file, "en").resolve("", "").expect("reads");
    std::fs::remove_dir_all(&dir).ok();
    let make = view.menu.iter().find(|m| m.id == MAKE).expect("the line");
    assert_ne!(make.label, MAKE);
    assert!(!make.label.contains('.'), "{}", make.label);
}

#[test]
fn a_command_the_page_may_run_is_open_and_one_it_may_not_stays_coming() {
    let view = description("calendar/C-F1-monat.toml", "en");
    let state_of = |records: Arc<dyn Records>| {
        let c = click(records);
        let lines = resolved(&view, Some(&c));
        lines.iter().find(|m| m.id == MAKE).expect("line").state
    };
    assert_eq!(state_of(may(true)), MenuState::Enabled);
    assert_eq!(state_of(may(false)), MenuState::Coming, "no `may`");
    assert_eq!(
        state_of(Arc::new(NoRecords)),
        MenuState::Coming,
        "no module"
    );
    // the view line is the view this description draws: on whatever the rights are, it needs no command
    for records in [
        may(true),
        may(false),
        Arc::new(NoRecords) as Arc<dyn Records>,
    ] {
        let c = click(records);
        let month = resolved(&view, Some(&c));
        assert_eq!(
            month.iter().find(|m| m.id == "month").expect("line").state,
            MenuState::Enabled
        );
    }
}

#[test]
fn a_window_that_cannot_carry_a_click_out_opens_no_line() {
    let view = description("calendar/C-F1-monat.toml", "en");
    // a command line stays `Coming`; a view line needs no click
    assert!(
        resolved(&view, None)
            .iter()
            .all(|m| (m.command.is_none()) == (m.state == MenuState::Enabled))
    );
}

#[test]
fn a_line_of_a_selection_is_never_open_in_the_menu_of_the_program() {
    let mut item = MenuItem::new(MAKE, "Delete", MenuState::Coming);
    item.command = Some(MAKE.to_owned());
    item.needs_record = true;
    let c = click(may(true));
    assert_eq!(resolved(&only(item), Some(&c))[0].state, MenuState::Coming);
}

#[test]
fn a_hidden_line_is_not_shown_and_the_lines_of_one_title_stand_in_one_menu() {
    let l = Locale::english();
    let mut items = vec![
        MenuItem::new("a", "A", MenuState::Hidden),
        MenuItem::new("b", "B", MenuState::Coming),
    ];
    items[0].group = "G".to_owned();
    items[1].group = "G".to_owned();
    let view = View {
        menu: items,
        ..View::default()
    };
    let menus = program_menus(&words(&l), &view, None);
    assert_eq!(menus.len(), 1);
    assert_eq!(menus[0].label, "G");
    assert_eq!(menus[0].entries.len(), 1);
}

#[test]
fn a_line_without_a_title_goes_under_the_word_of_the_host() {
    let l = Locale::english();
    let view = View {
        menu: vec![MenuItem::new("a", "A", MenuState::Coming)],
        ..View::default()
    };
    assert_eq!(
        program_menus(&words(&l), &view, None)[0].label,
        words(&l).plain("host-title")
    );
}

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
    assert_eq!(titles, ["Event", "Edit", "View"], "one View, not two");
    let lines: Vec<&str> = menus[2].entries.iter().map(|e| e.id.as_str()).collect();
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
    let ticked: Vec<&str> = menus[2]
        .entries
        .iter()
        .filter(|e| e.checked)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ticked, ["layout.frontend.calendar-month"]);
    assert!(menus[2].entries[0].disabled);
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

/// A description of no pages with these lines only.
fn only(item: MenuItem) -> View {
    View {
        menu: vec![item],
        ..View::default()
    }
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
