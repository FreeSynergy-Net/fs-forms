//! The overlays of a window (`fs_components_core::overlays::Overlays`, the Blinc one of `fs-components-app`): the context menu of a row, the
//! dialog of a command with fields or a confirmation, the toast with "Undo". One per window, shared by every place (at most one overlay is
//! open). The host gives it its words (`menu.refused.<code>` and `reason.<code>` = the host's `host-reason-<code>`, `menu.done.<entry>` =
//! the word of the action and "done", `toast.undo`), the look of the dialog (the style of the window), "Undo" (the standard command
//! `app.undo` through the records) and, with every drawing, the time for the toasts.
//!
//! Pattern: Factory (the window's `BlincOverlays` made once from what the window knows); the words are a Strategy over keys.

use std::sync::Arc;

use fs_components_app::{AskEnv, AskWords, BlincOverlays};
use fs_components_fields::Look;
use fs_components_mf2::Mf2Texts;
use fs_components_styles::StyleId;
use fs_components_words::{Locale, Localized};

use crate::after_write::AfterWrite;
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
    "form-write-unsupported-value",
    "conflict",
];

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

/// The overlays of one window. `style` is the style of the window now; `after` fires after an "Undo" that was taken.
pub(crate) fn overlays(
    locale: &Locale,
    actions: &[ActionView],
    style: StyleId,
    dark: bool,
    (records, after): (Arc<dyn Records>, AfterWrite),
) -> Arc<BlincOverlays> {
    let (texts, actions) = (crate::words::words(locale), actions.to_vec());
    let say =
        Arc::new(move |key: &str| said(&texts, &actions, key).unwrap_or_else(|| key.to_owned()));
    let undo = Arc::new(move || {
        // the standard command `app.undo` through the records, like the menu "Edit" and its shortcut
        let _ = crate::history::answer(&*records, fs_components_commands::standard::UNDO);
        after.fire();
    });
    Arc::new(
        BlincOverlays::new(say)
            .with_dialogs(AskEnv::new(Look::new(style, dark)).words(AskWords::for_locale(locale)))
            .with_undo(undo),
    )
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
}
