//! The wiring in the single window: choosing the open line of the program menu opens the dialog (the program's style is asked when a
//! dialog opens, `Spy`), choosing a locked line does not. Runs in a child process of its own like `window_style_tests` (an open dialog
//! leaves global state of the toolkit behind).
//!
//! Pattern: Spy (a `StyleSource` that counts its questions). Mutant (red): `inner` of the window is a no-op again.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_components_styles::StyleId;
use fs_components_words::Locale;

use crate::catalog::TestCatalog;
use crate::compose::compose;
use crate::records::Records;
use crate::style::StyleSource;
use crate::view::{MenuItem, MenuState, View};
use crate::window::app_styled;
use crate::words::words;
use crate::write::fixture::{FakeWriter, data, records};

struct Spy(Arc<AtomicUsize>);

impl StyleSource for Spy {
    fn current(&self) -> fs_components_styles::ChosenStyle {
        self.0.fetch_add(1, Ordering::SeqCst);
        StyleId::Admin.into()
    }
}

fn dialogs_after_choosing(may: bool, id: &str) -> usize {
    let mut d = data();
    d.commands.push("x.make".to_owned());
    if may {
        d.may.push("x.make".to_owned());
    }
    let records: Arc<dyn Records> = Arc::new(records(&Arc::new(FakeWriter::default()), d));
    let mut line = MenuItem::new("x.make", "New", MenuState::Coming);
    line.command = Some("x.make".to_owned());
    let view = View {
        menu: vec![line],
        ..View::default()
    };
    let loc = Locale::english();
    let asked = Arc::new(AtomicUsize::new(0));
    let w = app_styled(
        &words(&loc),
        &loc,
        &view,
        &compose(&view, &TestCatalog::default()),
        records,
        Arc::new(Spy(Arc::clone(&asked))),
    )
    .expect("a window");
    let before = asked.load(Ordering::SeqCst);
    w.choose(id);
    asked.load(Ordering::SeqCst) - before
}

fn child(name: &str, flag: &str, body: fn()) {
    if std::env::var_os(flag).is_some() {
        return body();
    }
    let me = std::env::current_exe().expect("the test binary");
    let out = std::process::Command::new(me)
        .args(["--exact", name, "--nocapture"])
        .env(flag, "1")
        .output()
        .expect("the child");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn choosing_the_open_line_in_the_window_opens_the_dialog() {
    child(
        "menu_run::window_tests::choosing_the_open_line_in_the_window_opens_the_dialog",
        "FS_FORMS_MENU_CHILD_A",
        || {
            assert!(
                dialogs_after_choosing(true, "x.make") > 0,
                "the click did something"
            );
        },
    );
}

#[test]
fn choosing_a_locked_line_in_the_window_opens_nothing() {
    child(
        "menu_run::window_tests::choosing_a_locked_line_in_the_window_opens_nothing",
        "FS_FORMS_MENU_CHILD_B",
        || assert_eq!(dialogs_after_choosing(false, "x.make"), 0),
    );
}
