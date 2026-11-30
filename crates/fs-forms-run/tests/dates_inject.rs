//! K-W3: the date data of the host arrive in the window. `Sources::dates` is the port (Dependency Injection, like the records;
//! default `NoDates`); the month of the calendar then shows the weekdays and the month of the language of the package, not the
//! neutral forms. The package here is the German test table of `fs-components` (`tests/fixtures/dates/de/names.blob`).
//!
//! Pattern: Characterization test of a Port (the default and the injected source), plus a picture of the real window.
//! Mutant: a fixed `NoDates` in the window makes the PICTURE test red (pictures equal); the port test stays green (it does not
//! reach the window), `window/dates_tests.rs` is red only for a fixed `NoDates` in `ctx_of`. Set `FS_PICTURE_OUT=<dir>` to keep pictures.
//! NOTE: the picture test starts `examples/sample_host`; `cargo test --test dates_inject` alone does NOT rebuild it. Run
//! `cargo build -p fs-forms-run --examples` first (a plain `cargo test -p fs-forms-run` builds it).
//! The fixture `tests/fixtures/dates/de/names.blob` must equal the one of the pinned fs-components (see its README).

mod sample_source;
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fs_components_mf2::{DateData, DateDir, date_names};
use fs_components_words::{Locale, Weekday, Width};
use fs_forms_run::{NoSources, Sources};
use support::{draw_sample_env, out_dir};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn german() -> Locale {
    Locale::parse("de").expect("a locale")
}

/// A host that injects its date data and connects nothing else.
struct Host(Arc<dyn DateData>);
impl Sources for Host {
    fn dates(&self) -> Arc<dyn DateData> {
        Arc::clone(&self.0)
    }
    fn connect(
        &self,
        r: &str,
        s: Option<&Path>,
        p: &Path,
    ) -> Result<Arc<dyn fs_forms_run::Records>, fs_forms_run::Coded> {
        NoSources.connect(r, s, p)
    }
}

#[test]
fn the_port_gives_neutral_names_by_default_and_german_ones_when_a_host_injects_a_package() {
    let none = date_names(&*NoSources.dates(), &german());
    assert_ne!(none.weekday(Weekday::Monday, Width::Long), "Montag");
    assert_ne!(none.month(11, Width::Long), "November");

    let host = Host(Arc::new(DateDir::new(root())));
    let names = date_names(&*host.dates(), &german());
    assert_eq!(names.weekday(Weekday::Monday, Width::Long), "Montag");
    assert_eq!(names.weekday(Weekday::Sunday, Width::Short), "So");
    assert_eq!(names.month(11, Width::Long), "November");
    assert_eq!(names.month(3, Width::Long), "März");
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_month_of_the_calendar_is_drawn_with_the_injected_names_not_the_neutral_ones() {
    let (_keep, dir) = out_dir();
    let month = format!(
        "{}/../../forms/calendar/C-F1-monat.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let args = [
        "--description",
        &month,
        "--sample-data",
        "--sample-now",
        "2026-11-25T09:00:00Z",
    ];
    let de = [("LANG", "de_DE.UTF-8")];
    let fixtures = root();
    let with_names = [
        ("LANG", "de_DE.UTF-8"),
        ("FS_SAMPLE_DATES", fixtures.to_str().expect("utf-8 path")),
    ];
    let Some(neutral) = draw_sample_env(&args, "light", &dir.join("month-de-neutral.png"), &de)
    else {
        return;
    };
    let Some(named) = draw_sample_env(&args, "light", &dir.join("month-de-names.png"), &with_names)
    else {
        return;
    };
    assert_ne!(
        neutral.rgb, named.rgb,
        "the injected names change the month head"
    );
}
