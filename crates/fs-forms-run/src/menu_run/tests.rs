//! The program menu from the real descriptions: the titles and words are the description's (German and English), a line is open only
//! when the page may run its command AND a click has something to do, a line of a selection never is, `Hidden` is not shown.
//!
//! Pattern: none (tests). Mutants (by hand, red): `resolved` that opens a view line only with a click (a view line `Coming`), and `resolved` that never opens a line (everything `Coming` as before) fails
//! `a_command_the_page_may_run_is_open_and_one_it_may_not_stays_coming`.

use std::sync::Arc;

use fs_components_words::Locale;

use super::{Click, resolved};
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

pub(super) const MAKE: &str = "event.create";

pub(super) fn description(file: &str, lang: &str) -> View {
    let path = format!("{}/../../forms/{file}", env!("CARGO_MANIFEST_DIR"));
    FileLink::new(path, lang)
        .resolve("", "")
        .expect("the description reads")
}

pub(crate) fn click(records: Arc<dyn Records>) -> Click {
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
pub(super) fn may(yes: bool) -> Arc<dyn Records> {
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
    for (lang, menu, new, view_menu, calendar) in [
        ("en", "Event", "New", "View", "Calendar"),
        ("de", "Termin", "Neu", "Ansicht", "Kalender"),
    ] {
        let view = description("calendar/C-F1-monat.toml", lang);
        let (program, help) = if lang == "de" {
            ("Programm", "Hilfe")
        } else {
            ("Program", "Help")
        };
        let want = [program, menu, view_menu, calendar, help];
        assert_eq!(titles(&view, lang), want, "{lang}");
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
            .all(|m| (m.is_view() || m.id == "app.quit") == (m.state == MenuState::Enabled))
    );
}

#[test]
fn a_line_of_a_selection_without_a_context_parameter_stays_coming() {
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
/// A description of no pages with these lines only.
pub(super) fn only(item: MenuItem) -> View {
    View {
        menu: vec![item],
        ..View::default()
    }
}
