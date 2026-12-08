//! The wiring of the dialog style in the drawing context of a window: the overlays ask the program's style at EACH opening.
//!
//! Pattern: Spy (a `StyleSource` that counts how often it is asked) over the Strategy `StyleSource`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_core::ask::{AskItem, CommandAsk};
use fs_components_core::overlays::{AskRequest, Overlays};
use fs_components_styles::{ChosenStyle, StyleId};
use fs_components_words::Locale;

use crate::after_write::AfterWrite;
use crate::clock::SystemClock;
use crate::records::NoRecords;
use crate::style::StyleSource;
use crate::view::View;
use crate::window::ctx_of;
use crate::words::words;

/// A style source that counts its questions.
struct Spy(Arc<AtomicUsize>);

impl StyleSource for Spy {
    fn current(&self) -> ChosenStyle {
        self.0.fetch_add(1, Ordering::SeqCst);
        StyleId::Admin.into()
    }
}

#[test]
fn opening_a_dialog_asks_the_style_of_the_program_again() {
    // in a child process of its own: an open dialog leaves global state of the toolkit behind (the overlay stack) that the drag test of
    // `steps` would feel; the child runs this very test with the variable set
    const FLAG: &str = "FS_FORMS_STYLE_CHILD";
    if std::env::var_os(FLAG).is_some() {
        return opening();
    }
    let me = std::env::current_exe().expect("the test binary");
    let out = std::process::Command::new(me)
        .args([
            "--exact",
            "window_style_tests::opening_a_dialog_asks_the_style_of_the_program_again",
            "--nocapture",
        ])
        .env(FLAG, "1")
        .output()
        .expect("the child");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn opening() {
    let asked = Arc::new(AtomicUsize::new(0));
    let ctx = ctx_of(
        &words(&Locale::english()),
        &Locale::english(),
        &View::default(),
        Arc::new(NoRecords),
        Arc::new(Spy(Arc::clone(&asked))),
        (
            AfterWrite::default(),
            Arc::new(SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    );
    let before = asked.load(Ordering::SeqCst);
    ctx.overlays.ask(AskRequest {
        origin: "x".to_owned(),
        ask: CommandAsk {
            title: "T".to_owned(),
            items: Vec::<AskItem>::new(),
            confirm: None,
        },
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(|| {}),
    });
    let took = asked.load(Ordering::SeqCst) > before;
    ctx.overlays.close();
    assert!(
        took,
        "the dialog took a style fixed at the making of the window"
    );
}
