//! The standard entries of every program (`kind = "standard-program"` / `"standard-help"`): the menu has `app.settings`, and choosing it
//! asks for a window of the settings description with the CALLING program as owner. Read only.
//!
//! Pattern: Specification over Test Doubles (`FakeHost` answers the port `SettingsPort`, `Shown` is the `Surfaces` that opens nothing).

use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Menu, MenuEntry};
use fs_components_words::Locale;
use fs_forms_run::{
    Blocks, Coded, FileLink, SettingsAsk, SettingsOpener, SettingsParts, SettingsPort, Surfaces,
    View, WindowPlace, app_hosted, compose, words,
};
use fs_settings::{CatalogFile, SettingsAnswer, SettingsView};

const FORMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forms");
const CATALOG: &str = include_str!("fixtures/settings/catalog-programs.toml");
const CALENDARS: &str = "net.freesynergy.Calendars";

fn all() -> SettingsView {
    let file = CatalogFile::parse(CATALOG, "mixed").expect("parses");
    SettingsAnswer::from_files(&[&file])
        .expect("gathers")
        .answer(None)
}

/// A host of the program `program`; it answers with EVERY setting, so the window itself has to keep to its owner.
struct FakeHost(&'static str);

impl SettingsPort for FakeHost {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        let ask: Arc<dyn SettingsAsk> = Arc::new(all);
        Ok(SettingsParts::new(
            self.0,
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
        Arc::new(FakeHost(program)),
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

#[test]
fn only_the_rows_of_the_owner_and_the_sentence_when_there_are_none() {
    let rows = |program| {
        let (_, records) = opener(program, &Arc::default()).page().expect("page");
        records.forms()[0].rows.len()
    };
    assert_eq!(rows("tasks"), 2, "the host answered 7");
    assert_eq!(rows("calendars"), 0);
    assert_eq!(rows("Not A Name"), 0, "no owner, nothing");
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
        let locale = Locale::parse(lang).expect("tag");
        let shown = Arc::new(Shown::default());
        let place = Arc::new(WindowPlace::new(locale.clone(), shown));
        let o = SettingsOpener::new(CALENDARS, locale, Arc::new(FakeHost("calendars")), place);
        let (view, _) = o.page().expect("page");
        let empty = view.pages[0]
            .places
            .iter()
            .find(|p| p.block == "empty-state")
            .expect("empty state");
        assert_eq!(empty.title.as_deref(), Some(sentence), "{lang}");
    }
}
