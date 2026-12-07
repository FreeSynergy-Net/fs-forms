//! A write accepted by the gate sets the menu "Edit" again (S3-9 package C round 2, MUST 1), and the window draws again only after a
//! step that was taken (K4).
//!
//! Tests: A1 a card moved through the gate of the window unlocks "Undo" (real `AppWidget`, `choose`); A2 a refused write leaves it
//! locked; A3 `wake` comes after `Done` and not after `Refused` (a click on a locked line never reaches the handler, so `Nothing` has
//! no path through `choose`; it is covered by `history::answer` in `tests/history.rs`).
//!
//! Pattern: none (tests).

use crate::FormAt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_app::AppWidget;
use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_kanban::{Answer, Reason};
use fs_components_words::Locale;
use fs_objects::UndoState;

use super::window_parts;
use crate::after_write::AfterWrite;
use crate::compose::{Composition, HostState};
use crate::history::{Edit, edit_menu_for};
use crate::records::{Records, SideItem};
use crate::repaint::Repaint;
use crate::style::StyleCell;
use crate::view::{ActionView, View};
use crate::words::words;
use crate::write_gate::WriteGate;

/// Records whose history grows with every accepted move; `reply` is the answer of a move and of a step back.
struct Moving {
    undoable: Mutex<usize>,
    reply: Answer,
    /// What `Records::stale` says (the reading after an accepted write failed).
    stale: Mutex<Option<String>>,
}

impl Moving {
    fn new(undoable: usize, reply: Answer) -> Arc<Self> {
        Arc::new(Self {
            undoable: Mutex::new(undoable),
            reply,
            stale: Mutex::new(None),
        })
    }
}

impl Records for Moving {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn history(&self) -> UndoState {
        UndoState {
            undoable: *self.undoable.lock().unwrap(),
            redoable: 0,
        }
    }
    fn channel_of(&self, _: FormAt<'_>, command: &str) -> Option<String> {
        (command == "card.move").then(|| "move".to_owned())
    }
    fn can_channel(&self, _: FormAt<'_>, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn invoke(&self, _: FormAt<'_>, _: &str, _: Option<&str>, _: &[(String, String)]) -> Answer {
        if self.reply == Answer::Accepted {
            *self.undoable.lock().unwrap() += 1;
        }
        self.reply.clone()
    }
    fn step_back(&self, _redo: bool) -> Answer {
        self.reply.clone()
    }
    fn stale(&self) -> Option<String> {
        self.stale.lock().unwrap().clone()
    }
}

#[derive(Default)]
struct Wakes(AtomicUsize);

impl Repaint for Wakes {
    fn wake(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn en() -> Locale {
    Locale::from_posix("en").expect("a locale")
}

fn gate(records: Arc<dyn Records>, after: AfterWrite) -> WriteGate {
    WriteGate {
        source: crate::SourceId::UNSAID,
        say: crate::write_gate::identity_say(),
        records,
        actions: Arc::new(vec![ActionView {
            source: crate::SourceId::UNSAID,
            trigger: "drop".into(),
            at: Some("block:board/main".into()),
            command: "card.move".into(),
            open: None,
            confirm: false,
            label: String::new(),
            hint: String::new(),
        }]),
        form: "cards-in-columns".into(),
        block: "board".into(),
        place: "block:board/main".into(),
        after,
    }
}

fn undo_locked(w: &AppWidget) -> bool {
    w.with_shell(|s| {
        s.menus()
            .iter()
            .flat_map(|m| m.entries.iter())
            .find(|e| e.id == "app.undo")
            .expect("the line Undo")
            .disabled
    })
}

fn window(records: &Arc<Moving>) -> (AppWidget, AfterWrite) {
    let loc = en();
    let comp = Composition {
        state: HostState::Ready,
        screens: Vec::new(),
        lacking: Vec::new(),
        notices: Vec::new(),
    };
    window_parts(
        &words(&loc),
        &loc,
        &View::default(),
        &comp,
        records.clone(),
        Arc::new(StyleCell::default()),
        (
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    )
    .map(|(w, after, _)| (w, after))
    .expect("a window")
}

#[test]
fn a1_a_card_moved_through_the_gate_unlocks_undo_in_the_real_window() {
    let records = Moving::new(0, Answer::Accepted);
    let (w, after) = window(&records);
    assert!(undo_locked(&w), "no step yet");
    assert!(!w.choose("app.undo"), "locked: a click does nothing");
    gate(records.clone(), after)
        .fire(Gesture::new("drop"), Some("FS-1"), &[])
        .expect("the move is accepted");
    assert!(!undo_locked(&w), "the move is a step: Undo is open");
    assert!(w.choose("app.undo"), "and the click reaches the records");
}

#[test]
fn a2_a_refused_write_leaves_undo_locked() {
    let records = Moving::new(0, Answer::Refused(Reason::new("conflict", "")));
    let (w, after) = window(&records);
    assert!(
        gate(records, after)
            .fire(Gesture::new("drop"), Some("FS-1"), &[])
            .is_err()
    );
    assert!(undo_locked(&w));
}

#[test]
fn a3_the_window_wakes_after_a_step_that_was_taken_not_after_a_refusal() {
    let wakes_after = |reply: Answer| {
        let records = Moving::new(1, reply);
        let (w, _) = window(&records);
        let wakes = Arc::new(Wakes::default());
        let for_menu = records.clone();
        let edit = Edit {
            records: records.clone(),
            locale: en(),
            repaint: wakes.clone(),
            menus: Arc::new(move || vec![edit_menu_for(&*for_menu, &en())]),
            inner: Arc::new(|_| {}),
            app: Arc::default(),
            after: AfterWrite::default(),
        };
        edit.install(&w).expect("installed");
        assert!(w.choose("app.undo"));
        wakes.0.load(Ordering::SeqCst)
    };
    assert_eq!(wakes_after(Answer::Accepted), 1, "a step taken wakes once");
    assert_eq!(
        wakes_after(Answer::Refused(Reason::new("conflict", ""))),
        0,
        "a refusal wakes nothing"
    );
}

#[test]
fn a4_an_accepted_write_wakes_the_window_so_the_sources_are_read_again() {
    // `a_deleted_record_is_no_longer_chosen_after_the_window_draws_again` (draw): the select settles on a build; here: the build comes
    let wakes_after = |reply: Answer| {
        let records = Moving::new(0, reply);
        let (w, _) = window(&records);
        let wakes = Arc::new(Wakes::default());
        let for_menu = records.clone();
        let edit = Edit {
            records: records.clone(),
            locale: en(),
            repaint: wakes.clone(),
            menus: Arc::new(move || vec![edit_menu_for(&*for_menu, &en())]),
            inner: Arc::new(|_| {}),
            app: Arc::default(),
            after: AfterWrite::default(),
        };
        edit.install(&w).expect("installed");
        let _ = gate(records, edit.after.clone()).fire(Gesture::new("drop"), Some("FS-1"), &[]);
        wakes.0.load(Ordering::SeqCst)
    };
    assert_eq!(wakes_after(Answer::Accepted), 1, "a write wakes once");
    assert_eq!(
        wakes_after(Answer::Refused(Reason::new("conflict", ""))),
        0,
        "a refusal wakes nothing"
    );
}

#[test]
fn a_failed_reading_after_an_accepted_write_shows_the_notice_in_the_status_line() {
    let records = Moving::new(0, Answer::Accepted);
    *records.stale.lock().unwrap() = Some("host-notice-data-reload".to_owned());
    let (w, after) = window(&records);
    let before = w.with_shell(|s| s.status().cloned());
    assert!(
        !matches!(before, Some(fs_components_app::Status::Problem(_))),
        "nothing stale shown before a write: {before:?}"
    );
    gate(records, after)
        .fire(Gesture::new("drop"), Some("FS-1"), &[])
        .expect("the move is accepted");
    let said = w.with_shell(|s| s.status().cloned());
    let want = words(&en()).plain("host-notice-data-reload");
    assert_ne!(want, "");
    assert_eq!(
        said,
        Some(fs_components_app::Status::Problem(want)),
        "the old state is said, not silent"
    );
}

#[test]
fn a_good_reading_takes_the_notice_back_but_not_a_foreign_status() {
    let records = Moving::new(0, Answer::Accepted);
    *records.stale.lock().unwrap() = Some("host-notice-data-reload".to_owned());
    let (w, after) = window(&records);
    let g = gate(records.clone(), after);
    g.fire(Gesture::new("drop"), Some("FS-1"), &[]).unwrap();
    assert!(matches!(
        w.with_shell(|s| s.status().cloned()),
        Some(fs_components_app::Status::Problem(_))
    ));
    *records.stale.lock().unwrap() = None;
    g.fire(Gesture::new("drop"), Some("FS-1"), &[]).unwrap();
    let now = w.with_shell(|s| s.status().cloned());
    assert!(
        !matches!(now, Some(fs_components_app::Status::Problem(_))),
        "taken back after a good reading: {now:?}"
    );
    w.set_status(Some(fs_components_app::Status::Info("Undo".to_owned())));
    g.fire(Gesture::new("drop"), Some("FS-1"), &[]).unwrap();
    assert_eq!(
        w.with_shell(|s| s.status().cloned()),
        Some(fs_components_app::Status::Info("Undo".to_owned())),
        "a foreign status stays"
    );
}
