//! The settings window names the calling program, however the window was started (`--description` alone, or with `--extends`).
//!
//! Pattern: Specification over Test Doubles (`Host` answers the port `SettingsPort`, `Nowhere` opens nothing).

use std::sync::Arc;

use fs_components_app::AppWidget;
use fs_components_words::Locale;
use fs_settings::{CatalogFile, ProgramName, SettingsAnswer};

use crate::args::{Command, parse};
use crate::form_place::WindowPlace;
use crate::run::fetch;
use crate::settings_list::SettingsAsk;
use crate::settings_open::{SettingsOpener, SettingsParts, SettingsPort};
use crate::settings_reach::SettingsReach;
use crate::view::Coded;
use crate::window_owner::host::Surfaces;

const FORMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forms");

struct Host;

impl SettingsPort for Host {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        let ask: Arc<dyn SettingsAsk> = Arc::new(|| {
            let file = CatalogFile::parse(
                include_str!("../tests/fixtures/settings/catalog-programs.toml"),
                "mixed",
            )
            .expect("parses");
            SettingsAnswer::from_files(&[&file])
                .expect("gathers")
                .answer(None)
        });
        Ok(SettingsParts::new(
            SettingsReach::program(ProgramName::new("calendars").expect("a name"), []),
            format!("{FORMS}/settings/S-F1-liste.toml"),
            ask,
        ))
    }
}

struct Nowhere;

impl Surfaces for Nowhere {
    fn show(&self, _: AppWidget, _: Box<dyn FnOnce() + Send>) -> Result<(), Coded> {
        Ok(())
    }
}

fn title_after(words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let Ok(Command::Window(c)) = parse(&words) else {
        panic!("a window command");
    };
    let got = fetch(&c, &[]).expect("fetched");
    let opener = SettingsOpener::new(
        got.program,
        Locale::english(),
        Arc::new(Host),
        Arc::new(WindowPlace::new(Locale::english(), Arc::new(Nowhere))),
    );
    opener.page().expect("page").0.title
}

#[test]
fn both_start_ways_name_the_calling_program() {
    let folder = format!("{FORMS}/calendar");
    let alone = ["--description", &folder, "--frontend", "calendar-month"];
    assert_eq!(title_after(&alone), "Settings \u{2013} Calendars");
    let named = [&alone[..], &["--extends", "net.freesynergy.Calendars"]].concat();
    assert_eq!(title_after(&named), "Settings \u{2013} Calendars");
}
