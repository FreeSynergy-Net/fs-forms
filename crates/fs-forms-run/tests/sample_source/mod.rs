//! The test data of the board tests: made from a wish (`[sample]`, `tests/fixtures/sample/board-parity.toml`) by `fs-forms-testdata`,
//! served by `SampleModule`, and given to the host as `Records` the way a connected module is (`FormRecords` + the port `Writer`).
//! A test names no card, column or text; it reads them from the data (`card`, `column`).
//!
//! The turn of a module into `Records` for the real host is the adapter of the starter (package 4b, fs-starter); this is the one the
//! tests of this crate use (the module lives on its own thread: `SampleModule` is not `Send`, the port `Writer` is).
//!
//! Pattern: Adapter (`SampleModule` -> `Writer` + `FormData`) behind the existing `FormRecords`; Fake Object inside.

#![allow(dead_code)] // each test file uses a part

mod clock;
mod derive;
mod person_types;
#[allow(unused_imports)] // each test file uses a part
pub use derive::Derived;
#[allow(unused_imports)] // each test file uses a part
pub use person_types::{PersonWords, person_type};
mod gestures;
mod groups;
mod scope;
mod served;
#[allow(unused_imports)] // each test file uses a part
pub use gestures::{add_card, move_card, move_nth};
#[allow(unused_imports)] // each test file uses a part
pub use groups::{groups, rows_of};
#[allow(unused_imports)] // each test file uses a part
pub use scope::{records_of_text, scope_of};

use clock::set_clock;
use served::{Ask, ModuleWriter, serve};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use fs_forms_run::{FormRecords, FormRow, Records};
use fs_forms_testdata::SourceSpec;

/// The form of the board (the name the gestures are on).
pub const FORM: &str = "cards-in-columns";
const WISH: &str = include_str!("../fixtures/sample/board-parity.toml");

/// The source of the wish file (`SourceSpec::from_wish_text`: the same defaults a description gets).
fn wish() -> SourceSpec {
    SourceSpec::from_wish_text(WISH).expect("the wish reads")
}

/// The records of a module made from `source`: its own module on its own thread, its own memory (a gesture changes nothing
/// else), every form of the source read the way a connected module is.
#[must_use]
pub fn records_of(source: SourceSpec) -> Arc<dyn Records> {
    records_scoped(source, "")
}

/// The same with the scope of the source the description gives (`[[source]] scope`; the host word `all` is no scope for the module):
/// a form that shows one record (`single-record`) is refused without the id of the record, as the real modules do.
#[must_use]
pub fn records_scoped(source: SourceSpec, scope: &str) -> Arc<dyn Records> {
    let scope = scope.to_owned();
    let clock = set_clock(&source);
    let (tx, rx) = channel();
    std::thread::spawn(move || serve(&source, &scope, rx));
    let writer = Arc::new(ModuleWriter(Mutex::new(tx)));
    let mut forms = writer.ask(Ask::Read);
    // what the starter hands over from the catalog of the module `person` (`types.bin`, `texts/`)
    for form in forms.iter_mut().filter(|f| f.data_type == "Profile") {
        form.type_description = Some(person_type());
    }
    Arc::new(FormRecords {
        provider: fs_forms_testdata::SAMPLE_PROVIDER.to_owned(),
        forms,
        writer: Some(writer),
        module_words: Some(Arc::new(PersonWords)),
        clock,
        ..FormRecords::default()
    })
}

/// The records of `source` whose module says the page MAY run `commands` (the `may` of its forms): what a connected module with rights says.
#[must_use]
pub fn records_may(source: SourceSpec, commands: &[&str]) -> Arc<dyn Records> {
    let clock = set_clock(&source);
    let (tx, rx) = channel();
    std::thread::spawn(move || serve(&source, "", rx));
    let writer = Arc::new(ModuleWriter(Mutex::new(tx)));
    let mut forms = writer.ask(Ask::Read);
    for form in &mut forms {
        for c in commands {
            form.commands.push((*c).to_owned());
            form.may.push((*c).to_owned());
        }
    }
    Arc::new(FormRecords {
        provider: fs_forms_testdata::SAMPLE_PROVIDER.to_owned(),
        forms,
        writer: Some(writer),
        clock,
        ..FormRecords::default()
    })
}

/// The records of a fresh board (the wish `board-parity.toml`).
#[must_use]
pub fn board() -> Arc<dyn Records> {
    records_of(wish())
}

/// The rows of the board now.
#[must_use]
pub fn rows(records: &dyn Records) -> Vec<FormRow> {
    let forms = records.forms();
    forms
        .iter()
        .find(|f| f.declared.form.name == FORM)
        .map(|f| f.rows.clone())
        .unwrap_or_default()
}

/// The key of the `n`-th card (the order of the data).
#[must_use]
pub fn card(n: usize) -> String {
    rows(&*board())[n].key.clone()
}

/// The columns in order of first appearance.
#[must_use]
pub fn columns(records: &dyn Records) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for row in rows(records) {
        if let Some(c) = row.get("column")
            && !out.iter().any(|o| o == c)
        {
            out.push(c.to_owned());
        }
    }
    out
}

/// The `n`-th column of a fresh board.
#[must_use]
pub fn column(n: usize) -> String {
    columns(&*board())[n].clone()
}

/// A column that is not the one `key` is in (on a fresh board).
#[must_use]
pub fn other_column(key: &str) -> String {
    let b = board();
    let own = rows(&*b)
        .iter()
        .find(|r| r.key == key)
        .and_then(|r| r.get("column").map(str::to_owned))
        .expect("the card is there");
    columns(&*b)
        .into_iter()
        .find(|c| *c != own)
        .expect("a second column")
}

/// The records of sample events (the wish `events-parity.toml`: `bars-in-time`, channels `label` and `lane`, fields `title` and
/// `freesynergy.net:lane`).
#[must_use]
pub fn events() -> Arc<dyn Records> {
    records_of(
        SourceSpec::from_wish_text(include_str!("../fixtures/sample/events-parity.toml"))
            .expect("the wish reads"),
    )
}
