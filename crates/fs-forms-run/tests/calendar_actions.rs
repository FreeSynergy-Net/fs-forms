//! The calendar descriptions bind the commands of the module `event` to the gestures of the grid: menu (Edit, Delete asking first),
//! `activate` (= Edit) and `quick-add` (New). Only `event.create`, `event.update`, `event.delete` and (the move of a bar, C-F2) `event.update`
//! by `drop` are named; C-F4 (`timeline` has no command slot yet) names none. Whether a running `event` module serves them is not tested here.
//!
//! Pattern: none (tests). Mutants (by hand, red): `confirm` taken from the delete; activate bound to delete; a command outside the three;
//! the quick-add left out of C-F1..C-F3; an action on C-F4 (the layout check says `slot-unknown`).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{ActionTarget, Confirm, Limits};
use fs_forms_run::Blocks;

fn doc(name: &str) -> fs_forms_layout::LayoutDoc {
    let path = format!("{}/../../forms/calendar/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    read_layout(&mut text.as_bytes(), Path::new(name), Format::Toml).unwrap()
}

/// (trigger, command, confirm) of every action of a description.
fn actions(name: &str) -> Vec<(String, String, bool)> {
    doc(name)
        .actions
        .iter()
        .map(|a| match &a.v.target {
            ActionTarget::Command { command, .. } => (
                format!("{:?}", a.v.trigger),
                command.clone(),
                a.v.confirm == Some(Confirm::Confirm),
            ),
            other => panic!("{name}: not a command: {other:?}"),
        })
        .collect()
}

#[test]
fn the_grid_descriptions_bind_menu_activate_and_quick_add_to_the_event_commands() {
    for name in ["C-F1-monat.toml", "C-F2-woche.toml", "C-F3-agenda.toml"] {
        let got = actions(name);
        let has = |t: &str, c: &str, confirm: bool| {
            got.iter()
                .any(|(tr, cm, cf)| tr.contains(t) && cm == c && *cf == confirm)
        };
        assert!(has("QuickAdd", "event.create", false), "{name}: {got:?}");
        assert!(has("Menu", "event.update", false), "{name}: {got:?}");
        assert!(
            has("Menu", "event.delete", true),
            "{name}: delete asks first"
        );
        assert!(has("Activate", "event.update", false), "{name}: {got:?}");
        assert!(
            got.iter().all(|(_, c, _)| matches!(
                c.as_str(),
                "event.create" | "event.update" | "event.delete"
            )),
            "{name}: {got:?}"
        );
        // nothing else deletes: activate never deletes
        assert!(!has("Activate", "event.delete", true), "{name}");
        assert!(!has("Activate", "event.delete", false), "{name}");
    }
}

#[test]
fn the_timeline_names_no_action_because_its_block_has_no_command_slot() {
    assert_eq!(actions("C-F4-zeitleiste.toml"), []);
}

#[test]
fn the_new_actions_pass_the_layout_check_of_the_real_catalog() {
    for name in [
        "C-F1-monat.toml",
        "C-F2-woche.toml",
        "C-F3-agenda.toml",
        "C-F4-zeitleiste.toml",
    ] {
        if let Err(p) = doc(name).check(&Blocks::rules(), &Limits::declared()) {
            panic!("{name}: {p:?}");
        }
    }
}

#[test]
fn every_menu_entry_of_the_grid_descriptions_has_its_word_in_german_and_in_english() {
    for name in ["C-F1-monat.toml", "C-F2-woche.toml", "C-F3-agenda.toml"] {
        let d = doc(name);
        let has = |key: &str, lang: &str| {
            d.messages
                .iter()
                .any(|m| m.v.key == key && m.v.lang == lang && !m.v.message.trim().is_empty())
        };
        // the word of a menu action is its command with a dash (`event.update` -> `event-update`, from_layout.rs)
        for command in ["event.update", "event.delete"] {
            let key = command.replace('.', "-");
            for lang in ["de", "en"] {
                assert!(has(&key, lang), "{name}: no word `{key}` in {lang}");
            }
        }
    }
}

#[test]
fn the_grid_of_each_description_gets_all_three_gestures_at_the_same_place() {
    for name in ["C-F1-monat.toml", "C-F2-woche.toml", "C-F3-agenda.toml"] {
        let d = doc(name);
        for trigger in ["QuickAdd", "Menu", "Activate"] {
            let ats: Vec<_> = d
                .actions
                .iter()
                .filter(|a| format!("{:?}", a.v.trigger).contains(trigger))
                .map(|a| a.v.at.clone())
                .collect();
            assert!(!ats.is_empty(), "{name}: no {trigger}");
            assert!(
                ats.iter().all(Option::is_some),
                "{name}: {trigger} without a place (`at`)"
            );
            // one grid place: every action of this trigger names the same place
            assert!(ats.windows(2).all(|w| w[0] == w[1]), "{name}: {ats:?}");
        }
    }
}
