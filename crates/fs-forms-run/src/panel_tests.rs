//! The click path in the MAIN window, drawn without a window (offscreen, no session): Ctrl+, opens the settings as a panel, the
//! close button, Escape and Ctrl+, again close it, closing drops the records of the child, a narrow window is all panel.
//! `FS_PICTURE_OUT=<dir>` keeps the pictures.
//!
//! Pattern: Specification over Test Doubles (`Host` answers `SettingsPort`, `Spy` decorates the place and watches the records).

use std::sync::{Arc, Mutex, Weak};

use blinc_recorder::{CapturedFrame, Headless, ScreenshotExporter};
use fs_components::blinc::cn::cn_bundle;
use fs_components::blinc::theme::{ColorScheme, ThemeState};
use fs_components_app::{AppWidget, Status};
use fs_components_mf2::NoDates;
use fs_components_words::Locale;
use fs_settings::{CatalogFile, ProgramName, SettingsAnswer};

use crate::form_place::{FormPlace, OpenedForm};
use crate::panel_place::PanelPlace;
use crate::records::{NoRecords, Records};
use crate::settings_list::SettingsAsk;
use crate::settings_open::{SettingsOpener, SettingsParts, SettingsPort};
use crate::settings_reach::SettingsReach;
use crate::style::StyleCell;
use crate::view::Coded;
use crate::window_owner::WindowId;

const FORMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forms");
const CALENDARS: &str = "net.freesynergy.Calendars";
const CLOSE: &str = "#fs-forms-panel-close-0";
const FRAME: &str = ".fs-forms-embed";
const COMMA: u32 = 188;
const ESCAPE: u32 = 27;

/// `Ok`: the program `tasks` (it has settings); `Err`: the host cannot say.
struct Host(Result<(), &'static str>);

impl SettingsPort for Host {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        self.0.map_err(Coded::new)?;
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
            SettingsReach::program(ProgramName::new("tasks").expect("a name"), []),
            format!("{FORMS}/settings/S-F1-liste.toml"),
            ask,
        ))
    }
}

struct Spy {
    place: PanelPlace,
    records: Mutex<Vec<Weak<dyn Records>>>,
}

impl FormPlace for Spy {
    fn show(
        &self,
        key: &WindowId,
        head: &str,
        opened: OpenedForm,
        on_closed: Box<dyn FnOnce() + Send>,
    ) -> Result<(), Coded> {
        let seen = Arc::downgrade(&opened.records);
        self.records.lock().expect("lock").push(seen);
        self.place.show(key, head, opened, on_closed)
    }

    fn close(&self, key: &WindowId) -> bool {
        self.place.close(key)
    }
}

/// The settings form as an opened form without data.
pub(crate) fn opened() -> OpenedForm {
    let view = crate::file::FileLink::new(format!("{FORMS}/settings/S-F1-liste.toml"), "en")
        .load("net.freesynergy.Settings", "settings")
        .expect("loads")
        .view;
    let composition = crate::compose::compose(&view, &crate::blocks::Blocks);
    OpenedForm {
        view,
        composition,
        records: Arc::new(NoRecords),
    }
}

/// The window of the calendar, as `run` wires it.
fn window(answer: Result<(), &'static str>) -> (AppWidget, Arc<Spy>) {
    let locale = Locale::english();
    let view = crate::file::FileLink::new(format!("{FORMS}/calendar"), "en")
        .load(CALENDARS, "calendar-month")
        .expect("month")
        .view;
    let composition = crate::compose::compose(&view, &crate::blocks::Blocks);
    let style = Arc::new(StyleCell::default());
    let place = PanelPlace::of_window(&locale, style.clone());
    let slot = place.slot.clone();
    let spy = Arc::new(Spy {
        place,
        records: Mutex::default(),
    });
    let opener = SettingsOpener::new(
        CALENDARS,
        locale.clone(),
        Arc::new(Host(answer)),
        spy.clone(),
    );
    let (app, ..) = crate::window::window_hosted(
        &crate::words::words(&locale),
        &locale,
        &view,
        &composition,
        Arc::new(NoRecords),
        style,
        (
            Arc::new(crate::clock::SystemClock),
            Arc::new(NoDates),
            Some(Arc::new(opener)),
            slot,
        ),
    )
    .expect("window");
    (app, spy)
}

/// What the window does after a change (the wake-up of a real one is `BlincRepaint`).
fn again(ui: &mut Headless) {
    ui.css("");
    ui.advance(600);
    ui.settle();
}

fn settings_key(ui: &mut Headless) {
    // another key first: without a release the shell takes the same key twice for key repeat
    ui.key(120);
    let mac = cfg!(target_os = "macos");
    ui.key_with_modifiers(COMMA, false, !mac, false, mac);
    again(ui);
}

fn shot(ui: &mut Headless, name: &str) -> CapturedFrame {
    let frame = ui.snapshot().expect("a picture");
    if let Ok(dir) = std::env::var("FS_PICTURE_OUT") {
        let file = format!("{dir}/panel-{name}.png");
        ScreenshotExporter::save_png(&frame, std::path::Path::new(&file)).expect("written");
    }
    frame
}

fn alive(spy: &Spy) -> usize {
    let records = spy.records.lock().expect("lock");
    records.iter().filter(|r| r.upgrade().is_some()).count()
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_settings_open_as_a_panel_of_the_main_window_and_close_three_ways() {
    if !Headless::available() {
        eprintln!("skipped: no graphics adapter");
        return;
    }
    let (app, spy) = window(Ok(()));
    let mut ui = Headless::new(1000, 700).expect("a surface");
    ui.theme(cn_bundle().with_css(app.styles()), ColorScheme::Light);
    ThemeState::get().set_scheme(ColorScheme::Light);
    let drawn = app.clone();
    ui.mount(move |c| drawn.build(c.width, c.height));
    ui.settle();
    assert!(ui.find(CLOSE).is_none() && ui.find(FRAME).is_none());
    shot(&mut ui, "1-closed");

    settings_key(&mut ui);
    assert!(ui.find(CLOSE).is_some(), "Ctrl+, opens the panel");
    let (x, y) = ui.centre(FRAME);
    assert!(x > 480.0, "beside the page: {x}");
    let open = shot(&mut ui, "2-open");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let middle = ((y as u32 * open.width + x as u32) * 4) as usize;
    assert!(open.data[middle] > 200, "drawn with the colours, not black");
    assert_eq!(alive(&spy), 1);

    // the close button
    ui.click(CLOSE);
    again(&mut ui);
    again(&mut ui);
    assert!(ui.find(CLOSE).is_none(), "the button closes");
    assert_eq!(alive(&spy), 0, "the records of the child are dropped");

    // the command again: open, close, open - never two
    settings_key(&mut ui);
    assert!(ui.find(CLOSE).is_some(), "it opens again after the button");
    settings_key(&mut ui);
    again(&mut ui);
    assert!(ui.find(CLOSE).is_none(), "Ctrl+, again closes");
    assert_eq!(alive(&spy), 0);
    settings_key(&mut ui);
    assert!(ui.find(CLOSE).is_some());
    assert!(ui.find("#fs-forms-panel-close-1").is_none(), "one panel");

    ui.key(ESCAPE);
    again(&mut ui);
    again(&mut ui);
    assert!(ui.find(CLOSE).is_none(), "Escape closes");
    assert_eq!(alive(&spy), 0);

    // a narrow window: the panel takes the main area
    settings_key(&mut ui);
    ui.resize(600, 700);
    again(&mut ui);
    let (x, _) = ui.centre(FRAME);
    assert!((x - 300.0).abs() < 20.0, "the whole width: {x}");
    shot(&mut ui, "3-narrow");
}

#[test]
fn a_host_that_cannot_say_leaves_the_code_in_the_status_line_and_opens_nothing() {
    let (app, spy) = window(Err("host-notice-frontend-missing"));
    assert!(app.choose("app.settings"));
    assert!(spy.records.lock().expect("lock").is_empty());
    assert!(spy.place.slot.shown().is_empty());
    let said = app.with_shell(|s| s.status().cloned());
    assert!(
        matches!(&said, Some(Status::Problem(text)) if text.contains("host-notice-frontend-missing")),
        "{said:?}"
    );
}
