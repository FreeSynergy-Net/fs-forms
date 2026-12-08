//! A settings module as the host connects it: the rows of `rows@1.0.0` with the field names and the map of `catalog/forms.json` of
//! fs-module-setting (`label`, `reason` as `state`, `group`, `key`, `value`), `may` per row, the two commands of `commands.json` and
//! the choices of a key as the page `setting-choices:{key}`.
//!
//! Pattern: Fake Object behind the ports `Sources` and `Writer`.
#![allow(dead_code)] // each test takes its part

use std::path::Path;
use std::sync::{Arc, Mutex};

use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_forms_run::write::{Invocation, Writer};
use fs_forms_run::{
    Coded, FormData, FormRecords, FormRow, Param, Records, SettingsParts, SettingsPort,
    SettingsReach, Sources, declared, param,
};
use fs_module::ParamSource;

const BOTH: [&str; 2] = ["value.set", "value.reset"];

/// What reached the module.
#[derive(Debug, Default)]
pub struct Sent(pub Mutex<Vec<Invocation>>);

#[derive(Debug)]
struct Module {
    sent: Arc<Sent>,
    unread: bool,
}

impl Writer for Module {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.sent.0.lock().expect("lock").push(call.clone());
        Ok(())
    }

    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        Ok(vec![form(map(false))])
    }

    fn page(&self, _form: &str, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        if self.unread {
            return Ok(None);
        }
        let words: &[&str] = match scope {
            "setting-choices:fs.look.style" => &["admin", "calm"],
            _ => &[],
        };
        Ok(Some(
            words
                .iter()
                .map(|w| FormRow::of(w, &[("label", w)]))
                .collect(),
        ))
    }
}

/// The map of `rows@1.0.0` as the module declares it. `with_lock` also carries `lock-reason` as one more column: `state` takes one
/// field only, and the page finds the lock reason in whatever channel a module maps it to.
fn map(with_lock: bool) -> Vec<(String, Vec<String>)> {
    let of = |c: &str, f: &[&str]| (c.to_owned(), f.iter().map(|f| (*f).to_owned()).collect());
    let columns: &[&str] = if with_lock {
        &["group", "key", "value", "lock-reason"]
    } else {
        &["group", "key", "value"]
    };
    vec![
        of("items", &["Setting"]),
        of("label", &["label"]),
        of("state", &["reason"]),
        of("columns", columns),
    ]
}

fn row(
    map: &[(String, Vec<String>)],
    key: &str,
    value: &str,
    refused: Option<(&str, &str)>,
) -> FormRow {
    let mut wire = vec![
        ("label", key),
        ("group", "look"),
        ("key", key),
        ("value", value),
    ];
    let mut may: Vec<String> = BOTH.iter().map(|c| (*c).to_owned()).collect();
    if let Some((reason, lock)) = refused {
        may.clear();
        wire.push(("reason", reason));
        if !lock.is_empty() {
            wire.push(("lock-reason", lock));
        }
    }
    FormRow::from_values(key, may, map, wire)
}

fn form(map: Vec<(String, Vec<String>)>) -> FormData {
    let rows = vec![
        row(&map, "fs.look.style", "admin", None),
        row(
            &map,
            "module.vault.lock-after",
            "5",
            Some(("settings.locked", "set by the house")),
        ),
        row(&map, "program.tasks.confirm-delete", "true", None),
        row(
            &map,
            "program.tasks.week-start",
            "monday",
            Some(("settings.global-only", "")),
        ),
    ];
    let declared = ModuleForm {
        form: FormRef {
            name: "rows".to_owned(),
            major: 1,
            minor: 0,
        },
        data_type: "Setting".to_owned(),
        map,
        fields: ["label", "group", "key", "value", "reason", "lock-reason"]
            .iter()
            .map(|f| ((*f).to_owned(), Basic::Text))
            .collect(),
    };
    let mut data = FormData::read_only(declared, rows);
    "Setting".clone_into(&mut data.data_type);
    data.commands = BOTH.iter().map(|c| (*c).to_owned()).collect();
    data
}

/// The `commands.json` of the module.
fn commands() -> Vec<fs_forms_run::DeclaredCommand> {
    let value: Param =
        param("value", true).with_source(ParamSource::new("rows@1.0.0", "setting-choices:{key}"));
    vec![
        declared("value.set", vec![param("key", false), value]),
        declared("value.reset", Vec::new()),
    ]
}

/// The host side of the contract `settings`.
#[derive(Clone, Default)]
pub struct Host {
    pub sent: Arc<Sent>,
    pub with_lock: bool,
    /// The list of choices is not read yet.
    pub unread: bool,
    /// The host says the running program is the settings program.
    pub grants: bool,
}

impl Sources for Host {
    fn window_settings_reach(&self) -> SettingsReach {
        if self.grants {
            SettingsReach::everything()
        } else {
            SettingsReach::read_only()
        }
    }

    fn connect(&self, _: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        Ok(Arc::new(FormRecords {
            provider: "settings".to_owned(),
            forms: vec![form(map(self.with_lock))],
            writer: Some(Arc::new(Module {
                sent: self.sent.clone(),
                unread: self.unread,
            })),
            declared: commands(),
            ..FormRecords::default()
        }))
    }
}

/// The port of a window whose settings page has `reach`.
pub struct Port(pub SettingsReach, pub Host);

impl SettingsPort for Port {
    fn settings(&self) -> Result<SettingsParts, Coded> {
        Ok(SettingsParts::new(
            self.0.clone(),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../forms/settings/S-F1-liste.toml"
            ),
            Arc::new(self.1.clone()),
        ))
    }
}
