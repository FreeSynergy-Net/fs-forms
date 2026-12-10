//! The fake module of the expectation tests: a CAS store behind the port `Writer`, the records over it, a port that never learned
//! `invoke_command_expecting`, and the helpers the tests share.
//!
//! Pattern: Fake + Spy (tests).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture, WriteValue};
use fs_interfaces::module::RevisionToken;
use fs_module::Expect;

use super::WriteGate;
use super::fire_tests::{PLACE, action, text};
use crate::command_params::{Access, DeclaredCommand, declared, param};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRecords};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::write::fixture::{data, first};
use crate::write::{Invocation, Writer};

pub(super) const UPDATE: &str = "x.update";
pub(super) const TOUCH: &str = "x.touch";
pub(super) const DELETE: &str = "x.delete";

/// The state of the module: the title and the revision of the one record, whether it is gone, and how many writes the store took.
#[derive(Debug)]
pub(super) struct Store {
    pub(super) title: String,
    pub(super) rev: Option<u64>,
    pub(super) gone: bool,
    pub(super) writes: usize,
}

/// A module with a CAS store: a write that carries an `expect` other than the current revision is `form-source-conflict` and writes
/// nothing.
#[derive(Debug)]
pub(super) struct Cas {
    pub(super) store: Mutex<Store>,
    pub(super) calls: Mutex<Vec<Invocation>>,
    pub(super) reloads: Mutex<usize>,
}

impl Cas {
    pub(super) fn new(rev: Option<u64>) -> Arc<Self> {
        Arc::new(Self {
            store: Mutex::new(Store {
                title: "Old".to_owned(),
                rev,
                gone: false,
                writes: 0,
            }),
            calls: Mutex::new(Vec::new()),
            reloads: Mutex::new(0),
        })
    }

    /// Another writer changes the record behind the host's back.
    pub(super) fn other_writer(&self, title: &str) {
        let mut s = self.store.lock().unwrap();
        s.title = title.to_owned();
        s.rev = s.rev.map(|r| r + 1);
        s.writes += 1;
    }

    pub(super) fn rev(&self) -> Option<u64> {
        self.store.lock().unwrap().rev
    }

    /// The form as the module serves it: the title as a value, the revision beside the values (never a value).
    pub(super) fn data(&self) -> FormData {
        let s = self.store.lock().unwrap();
        let mut d = data();
        d.declared
            .map
            .push(("caption".to_owned(), vec!["title".to_owned()]));
        d.commands
            .extend([UPDATE, TOUCH, DELETE].map(str::to_owned));
        let key = first();
        let row = d.rows.iter_mut().find(|r| r.key == key).expect("a row");
        row.may.extend([UPDATE, TOUCH, DELETE].map(str::to_owned));
        *row = row.clone().with_values("caption", &[("title", &s.title)]);
        if let Some(rev) = s.rev {
            d.revisions = vec![(key, RevisionToken::from_wire(rev.to_string()))];
        }
        d
    }
}

impl Writer for Cas {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.calls.lock().unwrap().push(call.clone());
        let mut s = self.store.lock().unwrap();
        if let (Some(sent), Some(now)) = (&call.expect, s.rev)
            && sent.wire() != now.to_string()
        {
            return Err(Coded::new("form-source-conflict"));
        }
        if call.command == DELETE {
            s.gone = true;
        }
        if let Some((_, t)) = call.args.iter().find(|(n, _)| n == "title") {
            s.title.clone_from(t);
        }
        s.rev = s.rev.map(|r| r + 1);
        s.writes += 1;
        Ok(())
    }

    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        *self.reloads.lock().unwrap() += 1;
        Ok(vec![self.data()])
    }
}

/// `x.update` and `x.delete` declare `expect: required`, `x.touch` declares none.
pub(super) fn commands() -> Vec<DeclaredCommand> {
    let one_of = vec![vec!["id".to_owned(), "record".to_owned()]];
    let mut update = declared(UPDATE, vec![param("id", false), param("title", true)]);
    update.one_of.clone_from(&one_of);
    update.expect = Expect::Required;
    let mut touch = declared(TOUCH, vec![param("id", false), param("title", true)]);
    touch.one_of.clone_from(&one_of);
    let mut delete = declared(DELETE, vec![param("id", false)]);
    delete.one_of = one_of;
    delete.access = Some(Access::Delete);
    delete.expect = Expect::Required;
    vec![update, touch, delete]
}

pub(super) fn records_of(cas: &Arc<Cas>) -> Arc<FormRecords> {
    Arc::new(FormRecords {
        provider: "tasks".into(),
        forms: vec![cas.data()],
        writer: Some(cas.clone()),
        declared: commands(),
        ..FormRecords::default()
    })
}

pub(super) fn gate_over(records: Arc<dyn Records>) -> WriteGate {
    WriteGate {
        source: SourceId::UNSAID,
        records,
        actions: Arc::new(vec![
            action(Some(PLACE), "menu", UPDATE),
            action(Some(PLACE), "menu", TOUCH),
            action(Some(PLACE), "menu", DELETE),
        ]),
        form: "cards-in-columns".into(),
        block: "task-row".into(),
        place: PLACE.into(),
        after: crate::after_write::AfterWrite::default(),
        say: crate::write_gate::identity_say(),
    }
}

pub(super) fn gate(cas: &Arc<Cas>) -> WriteGate {
    gate_over(records_of(cas))
}

/// Records of a port that never learned `invoke_command_expecting` (it forwards the old call only).
#[derive(Debug)]
pub(super) struct OldPort(pub(super) Arc<FormRecords>);

impl Records for OldPort {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        self.0.forms()
    }
    fn command_decl(&self, source: SourceId, command: &str) -> Option<DeclaredCommand> {
        self.0.command_decl(source, command)
    }
    fn dialogs(&self, at: FormAt<'_>) -> Option<crate::OpenDialogs> {
        self.0.dialogs(at)
    }
    fn revision(&self, at: FormAt<'_>, record: &str) -> Option<RevisionToken> {
        self.0.revision(at, record)
    }
    fn prefill(&self, at: FormAt<'_>, record: &str, field: &str) -> Vec<String> {
        self.0.prefill(at, record, field)
    }
    fn can_command(&self, at: FormAt<'_>, command: &str, record: Option<&str>) -> bool {
        self.0.can_command(at, command, record)
    }
    fn invoke_command_made(
        &self,
        at: FormAt<'_>,
        command: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> (fs_components_kanban::Answer, Option<String>) {
        self.0.invoke_command_made(at, command, record, args)
    }
}

pub(super) fn save(g: &WriteGate, command: &str, title: &str) -> Result<(), String> {
    g.fire(
        Gesture::menu_entry(command).answered(),
        Some(&first()),
        &[text("title", title)],
    )
    .map(|_| ())
    .map_err(|why| why.code)
}

pub(super) fn expects(cas: &Cas) -> Vec<Option<String>> {
    cas.calls
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.expect.as_ref().map(|t| t.wire().to_owned()))
        .collect()
}

pub(super) fn shown_title(g: &WriteGate, command: &str) -> Vec<WriteValue> {
    let ask = g
        .ask_of(Gesture::menu_entry(command), Some(&first()))
        .unwrap()
        .expect("the dialog asks");
    ask.fields()
        .iter()
        .find(|f| f.name == "title")
        .expect("the title is asked")
        .values
        .clone()
}

pub(super) fn now_at(g: &WriteGate) -> Option<String> {
    g.records
        .revision(g.at(), &first())
        .map(|t| t.wire().to_owned())
}
