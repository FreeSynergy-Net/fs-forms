//! A window of a real description on `blinc_recorder::Headless`: it builds, merges and disposes as a window does (Blinc 3.4), takes
//! input, resizes and switches the scheme. Offscreen only: no window is opened, no session is touched.
//!
//! Pattern: Facade over `Headless` (surface), the host's composition and the sample module.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use blinc_recorder::{CapturedFrame, Headless, ScreenshotExporter};
use fs_components::blinc::theme::{ColorScheme, ThemeState};
use fs_components_words::Locale;
use fs_forms_run::{Blocks, FileLink, LayoutLink, app_with, compose, words};
use fs_forms_testdata::SourceSpec;

use crate::sample_source::records_may;

/// One surface at a time: Blinc keeps theme and reactive state in process-wide singletons.
static ONE: Mutex<()> = Mutex::new(());

pub struct Drawn {
    pub ui: Headless,
    _one: MutexGuard<'static, ()>,
}

impl Drawn {
    /// The window of `forms/<name>.toml`, whose module may run `may`; `None` without a graphics adapter.
    pub fn open(name: &str, may: &[&str]) -> Option<Self> {
        let one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        if !Headless::available() {
            eprintln!("skipped: no graphics adapter");
            return None;
        }
        let path = format!("{}/../../forms/{name}.toml", env!("CARGO_MANIFEST_DIR"));
        let mut text = std::fs::read_to_string(&path).expect("the description");
        if name == "people/P-F4-kontakte" {
            text = crate::unmarked::contacts(&text);
        }
        let source = SourceSpec::from_wish_text(&text).expect("the wish reads");
        let loc = Locale::from_posix("en").expect("a locale");
        let view = FileLink::new(&path, "en").resolve("", "").expect("reads");
        let comp = compose(&view, &Blocks);
        let records = records_may(source, may);
        let app = app_with(&words(&loc), &loc, &view, &comp, records).expect("a window");
        let mut ui = Headless::new(1000, 760).expect("a surface");
        let bundle = fs_components::blinc::cn::cn_bundle().with_css(app.styles());
        ui.theme(bundle, ColorScheme::Light);
        ThemeState::get().set_scheme(ColorScheme::Light);
        ui.mount(move |c| app.build(c.width, c.height));
        ui.settle();
        Some(Self { ui, _one: one })
    }

    pub fn click_at(&mut self, x: f32, y: f32) {
        self.ui.move_to(x, y);
        self.ui.mouse_down();
        self.ui.mouse_up();
        self.ui.settle();
    }

    pub fn type_text(&mut self, text: &str) {
        self.ui.type_text(text);
        self.ui.settle();
    }

    /// A live drag of the window edge: several sizes, back to the first one.
    pub fn drag_resize(&mut self) {
        for (w, h) in [(1040, 780), (1180, 820), (920, 720), (1000, 760)] {
            self.ui.resize(w, h);
            self.ui.advance(32);
        }
        self.ui.settle();
    }

    /// The scheme of the reader changes: the window draws again with it.
    pub fn go_dark(&mut self) {
        ThemeState::get().set_scheme(ColorScheme::Dark);
        self.ui.css("");
        self.ui.advance(600);
        self.ui.settle();
    }

    /// The picture, kept as `drawn-<name>.png` when `FS_PICTURE_OUT` is set.
    pub fn shot(&mut self, name: &str) -> CapturedFrame {
        let frame = self.ui.snapshot().expect("a picture");
        if let Ok(dir) = std::env::var("FS_PICTURE_OUT") {
            let file = format!("{dir}/drawn-{name}.png");
            ScreenshotExporter::save_png(&frame, Path::new(&file)).expect("written");
        }
        frame
    }
}

/// How many pixels of the box `(left, top, width, height)` differ between two pictures of one size.
pub fn differing(
    one: &CapturedFrame,
    other: &CapturedFrame,
    (left, top, width, height): (u32, u32, u32, u32),
) -> usize {
    assert_eq!((one.width, one.height), (other.width, other.height));
    (top..top + height)
        .flat_map(|row| (left..left + width).map(move |col| ((row * one.width + col) * 4) as usize))
        .filter(|&at| one.data[at..at + 3] != other.data[at..at + 3])
        .count()
}
