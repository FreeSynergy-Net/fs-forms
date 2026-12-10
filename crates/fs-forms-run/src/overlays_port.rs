//! The overlays of a window (`fs_components_core::overlays::Overlays`, the Blinc one of `fs-components-app`): the context menu of a row, the
//! dialog of a command with fields or a confirmation, the toast with "Undo". One per window, shared by every place (at most one overlay is
//! open). The host gives it its words (`menu.refused.<code>` and `reason.<code>` = the host's `host-reason-<code>`, `menu.done.<entry>` =
//! the word of the action and "done", `toast.undo`), the look of the dialog (the style of the window), "Undo" (the standard command
//! `app.undo` through the records) and, with every drawing, the time for the toasts.
//!
//! Pattern: Factory (the window's `BlincOverlays` made once from what the window knows); the words are a Strategy over keys.

use std::sync::Arc;

use fs_components_app::{AskEnv, AskWords, BlincOverlays};
use fs_components_core::overlays::Overlays as _;
use fs_components_fields::Look;
use fs_components_mf2::Mf2Texts;
use fs_components_styles::StyleId;
use fs_components_words::{DateNames, Locale, Localized};

use crate::after_write::AfterWrite;
use crate::choice_records::RecordChoices;
use crate::records::Records;
use crate::view::ActionView;

/// The refusal codes the host has a sentence for (`host-reason-<code>`); any other code is shown as itself.
const REASONS: &[&str] = &[
    "locked",
    "gesture-unbound",
    "gesture-ambiguous",
    "confirm-needed",
    "open-unsupported",
    "form-write-missing",
    "form-write-unknown",
    "form-write-undeclared",
    "form-write-unsupported-value",
    "context-unbound",
    "conflict",
    "form-source-conflict",
    "missing-expectation",
];

/// The sentences of the host's refusal codes as `reason.<code>`, for the words of a window: a component asks for its own
/// `<component>.refused.<code>`, and a code it has no word for is answered from these (`place_words`).
pub(crate) fn reasons(texts: &Mf2Texts) -> impl Iterator<Item = (String, String)> + '_ {
    REASONS.iter().map(|code| {
        let said = texts.plain(&format!("host-reason-{code}"));
        (format!("reason.{code}"), said)
    })
}

/// The sentence of an overlay key, `None` = no word of the host (the caller shows the key or the code).
fn said(texts: &Mf2Texts, actions: &[ActionView], key: &str) -> Option<String> {
    if key == "toast.undo" {
        return Some(texts.plain("host-toast-undo"));
    }
    if let Some(code) = key
        .strip_prefix("menu.refused.")
        .or_else(|| key.strip_prefix("reason."))
    {
        return REASONS
            .contains(&code)
            .then(|| texts.plain(&format!("host-reason-{code}")));
    }
    // `menu.done.<entry>`: the word of the action (its message) and "done"
    let entry = key.strip_prefix("menu.done.")?;
    let word = actions
        .iter()
        .find(|a| a.command == entry && !a.label.is_empty())
        .map_or(entry, |a| a.label.as_str());
    Some(format!("{word}: {}", texts.plain("host-menu-done")))
}

/// The look of a dialog right now: the style of the window and its scheme, both asked again at each opening (never fixed at the making).
pub(crate) fn look_now(style: &Arc<dyn Fn() -> StyleId + Send + Sync>, dark: fn() -> bool) -> Look {
    Look::new(style(), dark())
}

/// The overlays of one window. `style` is asked at each opening; `after` fires after an "Undo" that was taken.
pub(crate) fn overlays(
    locale: &Locale,
    actions: &[ActionView],
    style: Arc<dyn Fn() -> StyleId + Send + Sync>,
    (records, after): (Arc<dyn Records>, AfterWrite),
    dates: Arc<dyn DateNames>,
) -> Arc<BlincOverlays> {
    let (texts, actions) = (crate::words::words(locale), actions.to_vec());
    let say =
        Arc::new(move |key: &str| said(&texts, &actions, key).unwrap_or_else(|| key.to_owned()));
    let locale = locale.clone();
    // the overlays say the result of an "Undo" through their own toast: the closure holds them weakly (no cycle overlays - undo - overlays)
    Arc::new_cyclic(|me: &std::sync::Weak<BlincOverlays>| {
        let me = me.clone();
        let show: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |text: String| {
            if let Some(overlays) = me.upgrade() {
                overlays.toast(&text, false);
            }
        });
        let first = look_now(&style, crate::draw::dark);
        BlincOverlays::new(say)
            .with_dialogs(
                AskEnv::new(first)
                    .words(AskWords::for_locale(&locale))
                    .dates(dates)
                    .choices(Arc::new(RecordChoices(records.clone()))),
            )
            .with_style(Arc::new(move || look_now(&style, crate::draw::dark)))
            .with_undo(undo_with(records, locale, after, show))
    })
}

/// What the line "Undo" of the toast runs: the standard command `app.undo` through the records, like the menu "Edit" and its shortcut,
/// and what came of it said through `show` (the status line of the history: undone, nothing to undo, or the refusal with its code),
/// never dropped. `after` fires so the menus follow the new depth of the history.
///
/// Pattern: Command (the answer of `history::answer` is the result, `show` the sink).
pub(crate) fn undo_with(
    records: Arc<dyn Records>,
    locale: Locale,
    after: AfterWrite,
    show: Arc<dyn Fn(String) + Send + Sync>,
) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || {
        let said = crate::history::answer(&*records, fs_components_commands::standard::UNDO);
        if let Some(status) = crate::history::status_of(&said, &locale) {
            // `Status` is non-exhaustive: a kind this host does not know is shown as its text if it has one, never dropped
            let text = match status {
                fs_components_app::Status::Info(t) | fs_components_app::Status::Problem(t) => t,
                other => format!("{other:?}"),
            };
            show(text);
        }
        after.fire();
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lang: &str) -> Mf2Texts {
        crate::words::words(&Locale::from_posix(lang).expect("a locale"))
    }

    #[test]
    fn every_reason_and_the_toast_have_a_sentence_in_both_languages_never_the_raw_key() {
        for lang in ["en", "de"] {
            let t = texts(lang);
            let toast = said(&t, &[], "toast.undo").unwrap();
            assert!(
                !toast.is_empty() && !toast.starts_with("host-"),
                "{lang}: {toast}"
            );
            for code in REASONS {
                for key in [format!("menu.refused.{code}"), format!("reason.{code}")] {
                    let s = said(&t, &[], &key).unwrap();
                    assert!(
                        !s.is_empty() && !s.starts_with("host-"),
                        "{lang}: {key} -> {s}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_code_without_a_word_is_left_to_the_caller_and_done_names_the_action() {
        let t = texts("en");
        assert_eq!(said(&t, &[], "reason.some-module-code"), None);
        assert_eq!(said(&t, &[], "unrelated"), None);
        let a = ActionView {
            source: crate::SourceId::UNSAID,
            trigger: "menu".into(),
            at: None,
            command: "person.delete".into(),
            open: None,
            confirm: true,
            label: "Delete".into(),
            hint: String::new(),
        };
        assert_eq!(
            said(&t, &[a], "menu.done.person.delete").as_deref(),
            Some("Delete: done")
        );
    }

    /// Records with a history of `steps` that take the step back as `answer` says.
    struct Steps {
        steps: usize,
        answer: fs_components_kanban::Answer,
    }

    impl Records for Steps {
        fn side(&self) -> Vec<crate::records::SideItem> {
            Vec::new()
        }
        fn history(&self) -> fs_objects::UndoState {
            fs_objects::UndoState {
                undoable: self.steps,
                redoable: 0,
            }
        }
        fn step_back(&self, _redo: bool) -> fs_components_kanban::Answer {
            self.answer.clone()
        }
    }

    /// What "Undo" said for these records, and whether the menus were told.
    fn said_by(steps: usize, answer: fs_components_kanban::Answer) -> (Vec<String>, bool) {
        let said = Arc::new(std::sync::Mutex::new(Vec::new()));
        let (sink, told) = (
            said.clone(),
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
        let after = AfterWrite::default();
        let flag = told.clone();
        after.set(move || flag.store(true, std::sync::atomic::Ordering::SeqCst));
        let undo = undo_with(
            Arc::new(Steps { steps, answer }),
            Locale::english(),
            after,
            Arc::new(move |t| sink.lock().unwrap().push(t)),
        );
        undo();
        let said = said.lock().unwrap().clone();
        (said, told.load(std::sync::atomic::Ordering::SeqCst))
    }

    #[test]
    fn undo_says_what_came_of_it_done_nothing_to_undo_or_the_refusal_with_its_code_and_never_nothing()
     {
        let (done, told) = said_by(1, fs_components_kanban::Answer::Accepted);
        assert_eq!(done.len(), 1, "{done:?}");
        assert!(told, "the menus follow");
        let (nothing, _) = said_by(0, fs_components_kanban::Answer::Accepted);
        assert_eq!(
            nothing.len(),
            1,
            "an undo with no step says so: {nothing:?}"
        );
        let (refused, _) = said_by(
            1,
            fs_components_kanban::Answer::Refused(fs_components_kanban::Reason::new(
                "conflict", "",
            )),
        );
        assert_eq!(refused.len(), 1);
        assert!(
            refused[0].contains("conflict"),
            "the refusal shows its code: {refused:?}"
        );
    }
}

#[cfg(test)]
mod look_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    static DARK: AtomicBool = AtomicBool::new(false);
    fn dark_now() -> bool {
        DARK.load(Ordering::SeqCst)
    }

    #[test]
    fn the_look_of_a_dialog_follows_the_style_and_the_scheme_at_each_opening() {
        let cell = Arc::new(std::sync::Mutex::new(StyleId::Admin));
        let c = cell.clone();
        let style: Arc<dyn Fn() -> StyleId + Send + Sync> = Arc::new(move || *c.lock().unwrap());
        DARK.store(false, Ordering::SeqCst);
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Admin, false).style) && !l.dark);
        DARK.store(true, Ordering::SeqCst);
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Admin, true).style) && l.dark);
        *cell.lock().unwrap() = StyleId::Craft;
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Craft, true).style) && l.dark);
    }
}
