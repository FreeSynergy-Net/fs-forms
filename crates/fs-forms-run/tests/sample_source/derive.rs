//! The host of the picture tests: `--sample-data` is answered the way the starter answers it (package 4b): the data is derived from
//! the description (its layout and its section `[sample]`) with the real catalog adapter, and served by `SampleModule`.
//! One module per source of the description; a description with several sources is a code, not a guess (card: the host of
//! these tests reads only descriptions of one source).
//!
//! Pattern: Strategy (the port `Sources`, here with the sample module behind it) over the Adapter of `records_of`.

use fs_forms_run::{FormAt, SourceId};
use std::path::Path;
use std::sync::Arc;

use fs_components_kanban::Answer;
use fs_forms_run::{
    CatalogBlockForms, Clock, Coded, Described, FormData, Records, SideItem, Sources, UndoState,
    Want,
};
use fs_forms_testdata::SampleSpec;

use super::{columns, records_scoped};

/// The sources of the picture tests: nothing real is connected, the sample is derived from the description.
#[derive(Clone, Copy, Debug, Default)]
pub struct Derived;

fn failed(code: &str, why: impl std::fmt::Debug) -> Coded {
    Coded::new(code).with("why", format!("{why:?}"))
}

impl Sources for Derived {
    /// The date data of the picture host: the packages below `FS_SAMPLE_DATES` (the directory that holds `dates/`), else none (`NoDates`).
    fn dates(&self) -> Arc<dyn fs_components_mf2::DateData> {
        match std::env::var_os("FS_SAMPLE_DATES") {
            Some(root) => Arc::new(fs_components_mf2::DateDir::new(root)),
            None => Arc::new(fs_components_mf2::NoDates),
        }
    }

    fn connect(&self, range: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        Err(Coded::new("host-notice-source-unknown").with("contract", fs_forms_run::name_of(range)))
    }

    fn connect_sample(
        &self,
        wants: &[Want],
        described: &Described<'_>,
        _: Option<&Path>,
        _: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        let layout = described
            .layout()
            .ok_or_else(|| Coded::new("sample-no-description"))?;
        let mut specs =
            SampleSpec::from_description(layout, &CatalogBlockForms, described.sample())
                .map_err(|e| failed("sample-spec", e))?;
        // the records the package brings (`sample/<Type>.toml`) take the place of the generator for their type
        if let Some(dir) = described.package() {
            specs = specs.into_iter().map(|s| s.with_package(dir)).collect();
        }
        match (specs.pop(), specs.is_empty()) {
            (Some(one), true) => {
                let scope = wants.first().map_or("", |w| w.scope.as_str());
                let side = Arc::new(WithSide::of(records_scoped(one, scope)));
                // `FS_SAMPLE_EDIT=1`: the sample may be edited and deleted (the picture host of the row dialogs); nothing is written
                Ok(if std::env::var_os("FS_SAMPLE_EDIT").is_some() {
                    Arc::new(Editable::of(side))
                } else {
                    side
                })
            }
            (None, _) => Err(Coded::new("sample-no-source")),
            (Some(_), false) => Err(Coded::new("sample-many-sources")),
        }
    }
}

/// The records of the module and a side list. A module offers no side list (the list of a real window is the module's own form); the
/// host of these tests shows the values of the channel `column` there, so the place of the side list in the window can be drawn.
struct WithSide {
    inner: Arc<dyn Records>,
    side: Vec<SideItem>,
}

impl WithSide {
    fn of(inner: Arc<dyn Records>) -> Self {
        let side = columns(&*inner)
            .into_iter()
            .map(|key| SideItem {
                label: key.clone(),
                key,
            })
            .collect();
        Self { inner, side }
    }
}

impl Records for WithSide {
    fn side(&self) -> Vec<SideItem> {
        self.side.clone()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.inner.forms()
    }
    fs_forms_run::delegate_gestures!(me => me.inner);
    fn history(&self) -> UndoState {
        self.inner.history()
    }
    fn step_back(&self, redo: bool) -> Answer {
        self.inner.step_back(redo)
    }
    fn changed(&self) -> u64 {
        self.inner.changed()
    }
    fn reread(&self) -> Result<(), Coded> {
        self.inner.reread()
    }
    fn module_words(&self) -> Option<Arc<dyn fs_forms_run::ModuleWords>> {
        self.inner.module_words()
    }
    fn is_sample(&self) -> bool {
        self.inner.is_sample()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.inner.clock()
    }
    fn stale(&self) -> Option<String> {
        self.inner.stale()
    }
    fn source_problems(&self) -> Vec<(u32, Coded)> {
        self.inner.source_problems()
    }
    fn unavailable(&self) -> Option<String> {
        self.inner.unavailable()
    }
}

/// The commands of the module `person` as it declares them (`catalog/commands.json` of fs-modules-person 33d2a38a: word ids, groups,
/// order, access) -- the example data of the picture host only; nothing is written.
fn person_commands() -> Vec<fs_forms_run::DeclaredCommand> {
    use fs_forms_run::{Access, CommandKind, DeclaredCommand, Param, ParamKind};
    let p = |name: &str, required: bool, group: Option<&str>, order: f64| {
        let mut p = Param::new(name);
        p.required = required;
        p.kind = Some(ParamKind::from_word("text"));
        p.group = group.map(str::to_owned);
        p.hint = Some(format!("person.hint.{name}"));
        p.order = Some(order);
        p
    };
    let fields = |names: [&str; 6]| {
        let groups = [
            Some("person.group.contact"),
            Some("person.group.contact"),
            Some("person.group.contact"),
            Some("person.group.work"),
            Some("person.group.work"),
            Some("person.group.address"),
        ];
        names
            .iter()
            .zip(groups)
            .enumerate()
            .map(|(n, (name, group))| {
                p(
                    name,
                    *name == "name",
                    group,
                    f64::from(u8::try_from(n).unwrap_or(0)) + 1.0,
                )
            })
            .collect::<Vec<_>>()
    };
    let names = ["name", "email", "phone", "organization", "title", "address"];
    let command = |key: &str, label: &str, access: Access| {
        let mut c = DeclaredCommand::new(key, CommandKind::Record);
        c.label = Some(label.into());
        c.access = Some(access);
        c
    };
    let mut create = command(
        "person.profile.create",
        "person.cmd.profile-create",
        Access::Write,
    );
    create.kind = CommandKind::Set;
    create.params = fields(names);
    let mut update = command("person.update", "person.cmd.update", Access::Write);
    // a change names only the changed fields; update and delete take the record of the call, there is no `id` argument
    update.params = fields(names);
    update.params.iter_mut().for_each(|p| p.required = false);
    let delete = command("person.delete", "person.cmd.delete", Access::Delete);
    vec![create, update, delete]
}

/// The words of that module for the picture host (the ids of its `texts/`), English and German.
#[derive(Debug)]
struct PersonWords;

impl fs_forms_run::ModuleWords for PersonWords {
    fn in_locale(
        &self,
        locale: &fs_components_words::Locale,
    ) -> Arc<dyn fs_components_words::Words> {
        struct Said(bool);
        impl fs_components_words::Words for Said {
            fn say(
                &self,
                id: &fs_components_words::TextId,
                _args: &fs_components_words::Args,
            ) -> fs_components_words::Said {
                let (en, de) = match id.as_str() {
                    "person.cmd.profile-create" => ("New profile", "Neues Profil"),
                    "person.cmd.update" => ("Edit profile", "Profil bearbeiten"),
                    "person.cmd.delete" => ("Delete profile", "Profil löschen"),
                    "person.group.contact" => ("Contact", "Kontakt"),
                    "person.group.work" => ("Work", "Arbeit"),
                    "person.group.address" => ("Address", "Adresse"),
                    "person.hint.name" => ("The name of the person", "Der Name der Person"),
                    "person.hint.email" => ("E-mail address", "E-Mail-Adresse"),
                    "person.hint.phone" => ("Phone number", "Telefonnummer"),
                    "person.hint.organization" => ("Organization", "Organisation"),
                    "person.hint.title" => ("Title", "Titel"),
                    "person.hint.address" => ("Postal address", "Postanschrift"),
                    _ => return fs_components_words::Said::missing(id),
                };
                fs_components_words::Said::found(id, if self.0 { de } else { en })
            }
        }
        Arc::new(Said(locale.primary() == "de"))
    }
}

/// Records that offer the commands of the module `person` (declared as above) and take every call (the sample writes nothing). For the
/// pictures of the row dialogs only.
struct Editable {
    inner: Arc<dyn Records>,
    declared: Vec<fs_forms_run::DeclaredCommand>,
}

impl Editable {
    fn of(inner: Arc<dyn Records>) -> Self {
        Self {
            inner,
            declared: person_commands(),
        }
    }
}

impl Records for Editable {
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.inner.forms()
    }
    fn can_command(&self, _: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        // a set command (create) has no record, a record command (update, delete) has one
        match command {
            "person.profile.create" => record.is_none(),
            "person.update" | "person.delete" => record.is_some(),
            _ => false,
        }
    }
    fn command_decl(&self, _: SourceId, command: &str) -> Option<fs_forms_run::DeclaredCommand> {
        self.declared.iter().find(|c| c.key == command).cloned()
    }
    fn prefill(&self, form_at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.inner.prefill(form_at, record, field)
    }
    fn invoke_command(
        &self,
        _: FormAt<'_>,
        _command: &str,
        _record: Option<&str>,
        _args: &[(String, String)],
    ) -> Answer {
        Answer::Accepted
    }
    fn is_sample(&self) -> bool {
        self.inner.is_sample()
    }
    fn clock(&self) -> Arc<dyn Clock> {
        self.inner.clock()
    }
    fn module_words(&self) -> Option<Arc<dyn fs_forms_run::ModuleWords>> {
        Some(Arc::new(PersonWords))
    }
    fn channel_of(&self, form_at: FormAt<'_>, command: &str) -> Option<String> {
        self.inner.channel_of(form_at, command)
    }
    fn command_of(&self, form_at: FormAt<'_>, channel: &str) -> Option<String> {
        self.inner.command_of(form_at, channel)
    }
}
