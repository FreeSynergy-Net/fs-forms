//! The standard entries of every program (`kind = "standard-program"` / `"standard-help"`): the menu has `app.settings`, and choosing it
//! asks for a window of the settings description with the CALLING program as owner. Read only.
//!
//! Pattern: Specification over Test Doubles (`FakeHost` answers the port `SettingsPort`, `Shown` is the `Surfaces` that opens nothing).

use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Menu, MenuEntry};
use fs_components_words::Locale;
use fs_forms_run::{
    Blocks, Coded, FileLink, PlaceText, SettingsAsk, SettingsOpener, SettingsParts, SettingsPort,
    SettingsReach, Surfaces, View, WindowPlace, app_hosted, compose, words,
};
use fs_settings::{
    CatalogFile, Owner, OwnerKind, ProgramName, SettingsAnswer, SettingsView, WriteScope,
};

const FORMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forms");
const CATALOG: &str = include_str!("fixtures/settings/catalog-programs.toml");
const CALENDARS: &str = "net.freesynergy.Calendars";

fn all() -> SettingsView {
    let file = CatalogFile::parse(CATALOG, "mixed").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

/// A host whose page has this reach; it answers with EVERY setting, so the page itself has to keep to its owners.
fn name(program: &str) -> ProgramName {
    ProgramName::new(program).expect("a program name")
}

/// The reach inside `program` without modules.
fn inside(program: &str) -> SettingsReach {
    SettingsReach::program(name(program), [])
}

struct FakeHost(SettingsReach);

impl SettingsPort for FakeHost {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        let ask: Arc<dyn SettingsAsk> = Arc::new(all);
        Ok(SettingsParts::new(
            self.0.clone(),
            format!("{FORMS}/settings/S-F1-liste.toml"),
            ask,
        ))
    }
}

#[derive(Default)]
struct Shown(Mutex<Vec<(AppWidget, OnClosed)>>);

type OnClosed = Box<dyn FnOnce() + Send>;

impl Surfaces for Shown {
    fn show(&self, app: AppWidget, on_closed: Box<dyn FnOnce() + Send>) -> Result<(), Coded> {
        self.0.lock().expect("lock").push((app, on_closed));
        Ok(())
    }
}

fn month(lang: &str) -> View {
    FileLink::new(format!("{FORMS}/calendar"), lang.to_owned())
        .load(CALENDARS, "calendar-month")
        .expect("month")
        .view
}

fn opener(program: &'static str, shown: &Arc<Shown>) -> Arc<SettingsOpener> {
    Arc::new(SettingsOpener::new(
        CALENDARS,
        Locale::english(),
        Arc::new(FakeHost(inside(program))),
        Arc::new(WindowPlace::new(Locale::english(), shown.clone())),
    ))
}

fn window(settings: Option<Arc<SettingsOpener>>) -> AppWidget {
    let (locale, view) = (Locale::english(), month("en"));
    let comp = compose(&view, &Blocks);
    app_hosted(&words(&locale), &locale, &view, &comp, settings).expect("window")
}

fn line(app: &AppWidget, id: &str) -> Option<MenuEntry> {
    app.with_shell(|s| {
        s.menus()
            .iter()
            .flat_map(|m: &Menu| m.entries.iter())
            .find(|e| e.id == id)
            .cloned()
    })
}

#[test]
fn a_program_with_standard_program_has_the_standard_lines() {
    let app = window(Some(opener("calendars", &Arc::default())));
    let settings = line(&app, "app.settings").expect("the settings line");
    assert!(!settings.disabled);
    assert_eq!(settings.label, "Settings");
    assert!(settings.shortcut.is_some(), "Ctrl+, is shown");
    assert!(!line(&app, "app.quit").expect("quit").disabled);
    for id in ["app.help", "app.about"] {
        assert!(line(&app, id).expect(id).disabled, "{id} is not finished");
    }
    let titles = app.with_shell(|s| {
        s.menus()
            .iter()
            .map(|m| m.label.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(titles.last().map(String::as_str), Some("Help"));
}

#[test]
fn without_a_host_that_answers_the_line_is_locked_and_says_so() {
    let settings = line(&window(None), "app.settings").expect("the settings line");
    assert!(settings.disabled && settings.reason.is_some());
}

#[test]
fn choosing_it_asks_for_one_window_of_the_calling_program() {
    let shown = Arc::new(Shown::default());
    let app = window(Some(opener("calendars", &shown)));
    assert!(app.choose("app.settings"));
    assert!(app.choose("app.settings"));
    let mut open = shown.0.lock().expect("lock");
    assert_eq!(open.len(), 1, "one settings window, not two");
    let child = open[0].0.clone();
    assert_eq!(
        child.with_shell(|s| s.title().to_owned()),
        "Settings \u{2013} Calendars"
    );
    assert!(
        line(&child, "app.settings").is_none(),
        "no settings in settings"
    );
    // closed, it can be asked for again
    (open.remove(0).1)();
    drop(open);
    assert!(app.choose("app.settings"));
    assert_eq!(shown.0.lock().expect("lock").len(), 1);
}

/// The page of `reach` in `lang`: its title, the sentence of its empty state and the keys of its rows.
fn paged(reach: SettingsReach, lang: &str) -> (String, Option<PlaceText>, Vec<String>) {
    let locale = Locale::parse(lang).expect("tag");
    let place = Arc::new(WindowPlace::new(locale.clone(), Arc::new(Shown::default())));
    let opener = SettingsOpener::new(CALENDARS, locale, Arc::new(FakeHost(reach)), place);
    let (view, records) = opener.page().expect("page");
    let empty = view.pages[0]
        .places
        .iter()
        .find(|p| p.block == "empty-state")
        .expect("empty state")
        .text
        .clone();
    let mut keys: Vec<String> = records.forms()[0]
        .rows
        .iter()
        .map(|r| r.key.clone())
        .collect();
    keys.sort();
    (view.title, empty, keys)
}

fn said(sentence: &str) -> PlaceText {
    PlaceText::new(sentence)
}

#[test]
fn everything_shows_every_owner_with_the_general_words() {
    let reach = SettingsReach::everything();
    assert_eq!(reach.scope(), &WriteScope::Global);
    let (title, empty, keys) = paged(reach, "en");
    assert_eq!(title, "FreeSynergy Settings");
    assert_eq!(empty, Some(said("No package has declared settings.")));
    assert_eq!(keys.len(), 7);
}

#[test]
fn inside_a_program_its_keys_and_those_of_its_modules() {
    let vault = Owner::new(OwnerKind::Module, "vault").expect("a word");
    let reach = SettingsReach::program(name("tasks"), [vault]);
    assert_eq!(reach.scope(), &WriteScope::Program(name("tasks")));
    let (title, _, keys) = paged(reach, "en");
    assert_eq!(title, "Settings \u{2013} Calendars", "the calling program");
    assert_eq!(
        keys,
        [
            "module.vault.lock-after",
            "program.tasks.confirm-delete",
            "program.tasks.week-start",
        ]
    );
}

#[test]
fn a_program_without_keys_says_so_honestly() {
    for (lang, sentence) in [
        (
            "en",
            "This program has no settings of its own; general settings are in fs-settings.",
        ),
        (
            "de",
            "Dieses Programm hat keine eigenen Einstellungen; allgemeine stehen in fs-settings.",
        ),
    ] {
        let (_, empty, keys) = paged(inside("calendars"), lang);
        assert!(keys.is_empty(), "{keys:?}");
        assert_eq!(empty, Some(said(sentence)), "{lang}");
    }
}

#[test]
fn a_name_that_is_no_owner_never_shows_everything() {
    assert!(ProgramName::new("Not A Name").is_err(), "no reach from it");
    assert_eq!(paged(inside("nobody"), "en").2, Vec::<String>::new());
}
