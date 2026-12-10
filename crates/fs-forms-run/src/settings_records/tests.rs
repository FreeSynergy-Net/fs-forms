//! The settings page against a module with the real field names: what a row offers, what its state says, what is asked and sent.
//!
//! Pattern: Specification over Test Doubles (the settings module of `tests/settings_module`).

use std::sync::Arc;

use fs_components_app::{AskEnv, CommandDialog};
use fs_components_core::ask::{AskItem, AskKind};
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};
use fs_components_words::Locale;
use fs_settings::{Owner, OwnerKind, ProgramName};

use crate::form_at::SourceId;
use crate::settings_module::{Host, Port};
use crate::settings_open::SettingsOpener;
use crate::settings_reach::SettingsReach;
use crate::view::View;
use crate::window_owner::host::Surfaces;
use crate::write_gate::{WriteGate, identity_say};
use crate::{FormRow, Records, WindowPlace};

const PLACE: &str = "block:settings/main";
const STYLE: &str = "fs.look.style";

struct NoWindow;

impl Surfaces for NoWindow {
    fn show(
        &self,
        _: fs_components_app::AppWidget,
        _: Box<dyn FnOnce() + Send>,
    ) -> Result<(), crate::Coded> {
        Ok(())
    }
}

fn page(reach: SettingsReach, host: &Host) -> (View, Arc<dyn Records>) {
    let locale = Locale::english();
    let place = Arc::new(WindowPlace::new(locale.clone(), Arc::new(NoWindow)));
    let port = Arc::new(Port(reach, host.clone()));
    SettingsOpener::new("net.freesynergy.Settings", locale, port, place)
        .page()
        .expect("page")
}

fn gate(view: &View, records: &Arc<dyn Records>) -> WriteGate {
    WriteGate {
        records: records.clone(),
        actions: Arc::new(view.actions.clone()),
        form: "rows".to_owned(),
        source: SourceId::UNSAID,
        block: "table".to_owned(),
        place: PLACE.to_owned(),
        after: crate::after_write::AfterWrite::default(),
        say: identity_say(),
    }
}

fn rows(records: &Arc<dyn Records>) -> Vec<FormRow> {
    records.forms()[0].rows.clone()
}

fn state(records: &Arc<dyn Records>, key: &str) -> Option<String> {
    let row = rows(records).into_iter().find(|r| r.key == key)?;
    row.get("state").map(str::to_owned)
}

fn text(name: &str, value: &str) -> WriteArg {
    WriteArg {
        name: name.to_owned(),
        value: WriteValue::Text(value.to_owned()),
    }
}

#[test]
fn a_row_offers_exactly_its_may_and_says_why_not() {
    let host = Host::default();
    let (view, records) = page(SettingsReach::everything(), &host);
    let gate = gate(&view, &records);
    let may = |key: &str| gate.may_fire(Gesture::new("activate"), Some(key)).is_ok();
    assert!(may(STYLE));
    assert!(!may("module.vault.lock-after"));
    assert!(!may("program.tasks.week-start"));
    assert_eq!(state(&records, STYLE), None);
    assert_eq!(
        state(&records, "module.vault.lock-after").as_deref(),
        Some("locked"),
        "the module's map does not carry the lock reason"
    );
    assert!(
        state(&records, "program.tasks.week-start")
            .expect("said")
            .contains("open it in FreeSynergy Settings")
    );
}

#[test]
fn the_lock_reason_is_the_one_of_the_row() {
    let host = Host {
        with_lock: true,
        ..Host::default()
    };
    let (_, records) = page(SettingsReach::everything(), &host);
    assert_eq!(
        state(&records, "module.vault.lock-after").as_deref(),
        Some("locked: set by the house")
    );
}

#[test]
fn the_editor_is_a_closed_choice_and_only_the_value_is_sent() {
    let host = Host::default();
    let (view, records) = page(SettingsReach::everything(), &host);
    let gate = gate(&view, &records);
    let ask = gate
        .ask_of(Gesture::new("activate"), Some(STYLE))
        .expect("asked")
        .expect("a dialog");
    let [AskItem::Field(field)] = &ask.items[..] else {
        panic!("one field, no field for the key: {:?}", ask.items);
    };
    assert_eq!(field.name, "value");
    let AskKind::Choice { options } = &field.kind else {
        panic!("no free text: {:?}", field.kind);
    };
    let keys: Vec<&str> = options.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["admin", "calm"]);
    let mut answered = Gesture::new("activate");
    answered.answered = true;
    gate.fire(answered, Some(STYLE), &[text("value", "calm")])
        .expect("sent");
    let sent = host.sent.0.lock().expect("lock");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].command, "value.set");
    assert_eq!(sent[0].record.as_deref(), Some(STYLE));
    assert_eq!(sent[0].args, [("value".to_owned(), "calm".to_owned())]);
}

#[test]
fn a_setting_without_choices_gets_no_free_text() {
    let (view, records) = page(SettingsReach::everything(), &Host::default());
    let refused = gate(&view, &records)
        .ask_of(
            Gesture::new("activate"),
            Some("program.tasks.confirm-delete"),
        )
        .expect_err("no editor");
    assert_eq!(refused.code, "settings-not-changeable-yet");
}

#[test]
fn reset_asks_first_and_says_what_it_does() {
    let host = Host::default();
    let (view, records) = page(SettingsReach::everything(), &host);
    let ask = gate(&view, &records)
        .ask_of(Gesture::menu_entry("value.reset"), Some(STYLE))
        .expect("asked")
        .expect("a question");
    let word = "Reset: back to the default for all programs";
    assert_eq!(ask.title, word);
    assert_eq!(ask.confirm.expect("confirm").message, word);
}

#[test]
fn inside_a_program_nothing_can_be_changed() {
    let host = Host::default();
    let vault = Owner::new(OwnerKind::Module, "vault").expect("a word");
    let tasks = ProgramName::new("tasks").expect("a name");
    let (view, records) = page(SettingsReach::program(tasks, [vault]), &host);
    assert!(view.actions.is_empty(), "no write action");
    let shown = rows(&records);
    let keys: Vec<&str> = shown.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "module.vault.lock-after",
            "program.tasks.confirm-delete",
            "program.tasks.week-start"
        ]
    );
    assert!(shown.iter().all(|r| r.may.is_empty()));
    assert_eq!(
        state(&records, "program.tasks.confirm-delete").as_deref(),
        Some("change it in FreeSynergy Settings")
    );
    let at = crate::FormAt::unsaid("rows");
    for command in ["value.set", "value.reset"] {
        assert!(!records.can_command(at, command, Some("program.tasks.confirm-delete")));
        records.invoke_command(at, command, Some("program.tasks.confirm-delete"), &[]);
    }
    assert!(host.sent.0.lock().expect("lock").is_empty());
}

/// A window of its own over the installed description, as `fs-forms-run` opens it.
fn own_window(host: &Host) -> (View, Arc<dyn Records>) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../forms/settings/S-F1-liste.toml"
    );
    let loaded = crate::FileLink::new(path, "en".to_owned())
        .load("net.freesynergy.Settings", "settings")
        .expect("description");
    let mut view = loaded.view;
    let texts = crate::words(&Locale::english());
    let opened = crate::open(
        &crate::Config::default(),
        &view,
        &crate::Described::of(Some(&loaded.layout)),
        &texts,
        std::path::Path::new("x"),
        host,
    );
    super::keep_actions(&mut view, &crate::Sources::window_settings_reach(host));
    (view, opened.records)
}

#[test]
fn a_description_alone_cannot_write() {
    let host = Host::default();
    let (view, records) = own_window(&host);
    assert!(view.actions.is_empty(), "no write action");
    assert!(rows(&records).iter().all(|r| r.may.is_empty()));
    let gate = gate(&view, &records);
    assert!(
        gate.may_fire(Gesture::new("activate"), Some(STYLE))
            .is_err()
    );
    let at = crate::FormAt::unsaid("rows");
    for command in ["value.set", "value.reset"] {
        assert!(!records.can_command(at, command, Some(STYLE)));
        records.invoke_command(at, command, Some(STYLE), &[]);
        records.invoke_command_made(at, command, Some(STYLE), &[]);
    }
    records.invoke(at, "value", Some(STYLE), &[]);
    records.step_back(false);
    assert!(host.sent.0.lock().expect("lock").is_empty());
}

#[test]
fn the_host_grants_the_settings_program_its_window() {
    let host = Host {
        grants: true,
        ..Host::default()
    };
    let (view, records) = own_window(&host);
    assert!(
        gate(&view, &records)
            .may_fire(Gesture::new("activate"), Some(STYLE))
            .is_ok()
    );
}

#[test]
fn ok_on_an_unchanged_choice_sends_nothing() {
    for unread in [false, true] {
        let host = Host {
            unread,
            ..Host::default()
        };
        let (view, records) = page(SettingsReach::everything(), &host);
        let gate = Arc::new(gate(&view, &records));
        let ask = gate
            .ask_of(Gesture::new("activate"), Some(STYLE))
            .expect("asked")
            .expect("a dialog");
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = calls.clone();
        let look = fs_components_fields::Look::new(fs_components_styles::StyleId::Admin, false);
        let dialog = CommandDialog::from_ask(&ask, AskEnv::new(look)).on_submit(move |args| {
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut answered = Gesture::new("activate");
            answered.answered = true;
            gate.fire(answered, Some(STYLE), &args)
                .map(drop)
                .map_err(|e| crate::ask_refused(&e))
        });
        assert!(
            dialog.submit(),
            "closes without a message (unread {unread})"
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(host.sent.0.lock().expect("lock").is_empty());
    }
}

#[test]
fn a_row_without_a_reason_says_where_its_value_comes_from() {
    let (here, ro) = (SettingsReach::everything(), SettingsReach::read_only());
    let layer = here.rule().silent_state(Some("named-person"));
    assert_eq!(layer.as_deref(), Some("setting-layer-named-person"));
    assert_eq!(here.rule().silent_state(None), None, "no layer, no state");
    let kept = ro.rule().silent_state(Some("default"));
    assert_eq!(kept.as_deref(), Some("setting-reason-in-settings"));
}
