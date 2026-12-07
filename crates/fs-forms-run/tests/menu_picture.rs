//! The window of a description with its program menu: the titles in the bar are the description's words, a line is open when the
//! page may run its command, else it stays locked with its tooltip. The test lists every menu (title, line, open or locked, tooltip) and
//! draws the window to `FS_PICTURE_OUT` (`menu-<name>.png`); `FS_MENU_FORMS` may name another description to draw (`name=path`, for the
//! tasks board that this repo does not hold). Without a graphics adapter the picture is skipped; the lists are asserted either way.
//!
//! Pattern: none (tests).

mod sample_source;

use std::path::PathBuf;

use fs_components_words::Locale;
use fs_forms_run::{FileLink, LayoutLink, TestCatalog, app_with, compose, words};
use fs_forms_testdata::SourceSpec;
use sample_source::records_may;

/// A menu: its title and its lines (the words, locked).
type Menu = (String, Vec<(String, bool)>);

fn menus_of(name: &str, path: &str, (text, may): (&str, &[&str]), lang: &str) -> Vec<Menu> {
    let loc = Locale::from_posix(lang).expect("a locale");
    let view = FileLink::new(path, lang).resolve("", "").expect("reads");
    let comp = compose(&view, &TestCatalog::default());
    let source = SourceSpec::from_wish_text(text).expect("the wish reads");
    let records = records_may(source, may);
    let app = app_with(&words(&loc), &loc, &view, &comp, records).expect("a window");
    if let Some(dir) = std::env::var_os("FS_PICTURE_OUT") {
        let file = PathBuf::from(dir).join(format!("menu-{name}-{lang}.png"));
        if let Err(e) = app.picture(900, 560, &file) {
            let m = e.to_string().to_lowercase();
            assert!(m.contains("graphics") || m.contains("adapter"), "{m}");
            eprintln!("skipped picture: {m}");
        }
    }
    app.with_shell(|s| {
        s.menus()
            .iter()
            .map(|m| {
                let lines = m
                    .entries
                    .iter()
                    .map(|e| {
                        eprintln!(
                            "{name}/{lang}  [{}] {} | locked={} | tip={:?}",
                            m.label, e.label, e.disabled, e.reason
                        );
                        (e.label.clone(), e.disabled)
                    })
                    .collect();
                (m.label.clone(), lines)
            })
            .collect()
    })
}

#[test]
fn the_calendar_window_has_the_menus_of_its_description_in_both_languages() {
    let path = format!(
        "{}/../../forms/calendar/C-F1-monat.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = include_str!("../../../forms/calendar/C-F1-monat.toml");
    for (lang, program, new, view) in [
        ("en", "Event", "New", "View"),
        ("de", "Termin", "Neu", "Ansicht"),
    ] {
        let menus = menus_of("calendar", &path, (text, &["event.create"]), lang);
        let titles: Vec<&str> = menus.iter().map(|m| m.0.as_str()).collect();
        assert_eq!(
            titles[1], program,
            "{lang}: after the standard menu: {titles:?}"
        );
        assert!(titles.contains(&view), "{lang}: {titles:?}");
        assert!(
            !titles.contains(&"Forms") && !titles.contains(&"Formulare"),
            "{lang}: {titles:?}"
        );
        let (_, lines) = &menus[1];
        assert_eq!(lines[0].0, new, "{lang}: the word of the description");
        assert!(!lines[0].1, "{lang}: the page may create, the line is open");
        assert!(
            lines.iter().all(|l| !l.0.contains("event.")),
            "{lang}: {lines:?}"
        );
    }
}

#[test]
fn another_description_named_by_the_environment_draws_too() {
    let Ok(spec) = std::env::var("FS_MENU_FORMS") else {
        return;
    };
    let (name, path) = spec.split_once('=').expect("name=path");
    // the description has no `[sample]` here: the data are the board of the fixtures
    let text = include_str!("fixtures/sample/board-parity.toml");
    for lang in ["en", "de"] {
        let menus = menus_of(name, path, (text, &["task.create", "task.delete"]), lang);
        assert!(!menus.is_empty(), "{lang}");
    }
}
