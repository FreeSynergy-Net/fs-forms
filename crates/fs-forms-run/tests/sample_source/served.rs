//! The module of the test data on its own thread, as the port `Writer` and as the rows (`FormData`) the host reads.
//!
//! Pattern: Adapter (`SampleModule` -> `Writer` + `FormData`).

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};

use fs_forms_run::{Coded, FormData, FormRow, Invocation, Writer};
use fs_forms_testdata::{SampleModule, SourceSpec};
use fs_interfaces::module::{
    Actor, Caller, Claimed, Context, Invocation as Call, ModuleCore, ModuleRead, Page, PageQuery,
    Value,
};
use fs_interfaces::object::{Command, Stamped};
use fs_interfaces::owner::fake::person;
use fs_types::Utc;

const PERSON: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

pub(super) enum Ask {
    Call(Call, Sender<Result<(), Coded>>),
    Read(Sender<Vec<FormData>>),
}

/// The port `Writer` of the module on its thread.
#[derive(Debug)]
pub(super) struct ModuleWriter(pub(super) Mutex<Sender<Ask>>);

impl ModuleWriter {
    pub(super) fn ask<T>(&self, make: impl FnOnce(Sender<T>) -> Ask) -> T {
        let (tx, rx) = channel();
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(make(tx))
            .expect("the module thread is there");
        rx.recv().expect("the module thread answers")
    }
}

impl Writer for ModuleWriter {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        let mut c = Call::default();
        c.command.clone_from(&call.command);
        c.record.clone_from(&call.record);
        c.args = call.args.iter().map(|(p, t)| Value::new(p, t)).collect();
        self.ask(|tx| Ask::Call(c, tx))
    }
    fn reload(&self) -> Result<Vec<FormData>, Coded> {
        Ok(self.ask(Ask::Read))
    }
}

pub(super) fn context() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, Actor::Person, person(PERSON)).with_claimed(Claimed::new(
        "fs-forms-run",
        "i1",
        "d1",
    ))
}

/// The stamp the wrapper `Guarded` makes for a call of this connection: kind and activity from the declaration of the module (a key
/// that is not declared is stamped anyway, so the module itself refuses it). The instant is fixed: the same run, the same data.
fn stamped(module: &SampleModule, cx: Context, call: Call) -> Stamped {
    let (kind, activity) = module
        .declared()
        .get(&call.command)
        .map_or(("-", "Activity"), |c| (&c.kind, &c.activity));
    let mut command = Command::new(kind, activity, &call.command);
    command.what = call;
    command.stamped_by_connection(cx, Utc::from_millis(1_800_000_000_000))
}

/// The page of the module as the rows the host reads (the channels of the commands are bound by name: the module binds a command
/// as the channel it is on).
pub(super) fn data_of(page: &Page, declared: &fs_forms_bind::ModuleForm) -> FormData {
    let mut declared = declared.clone();
    let mut commands: Vec<String> = page.may.clone();
    let rows: Vec<FormRow> = page
        .records
        .iter()
        .map(|r| {
            for m in &r.may {
                if !commands.contains(m) {
                    commands.push(m.clone());
                }
            }
            // The path of a value is a FIELD; the one adapter of the components reads by channel, each channel the values of the
            // fields the map names for it, and keeps the path of every value (a value of no declared field is never seen).
            FormRow::from_values(
                &r.id,
                r.may.clone(),
                &declared.map,
                r.values.iter().map(|v| (v.path.as_str(), v.text.as_str())),
            )
        })
        .collect();
    for c in &commands {
        declared.map.push((c.clone(), vec![c.clone()]));
    }
    let mut columns: Vec<(String, String)> = Vec::new();
    for row in &rows {
        if let Some(key) = row.get("column")
            && !columns.iter().any(|(k, _)| k == key)
        {
            columns.push((key.to_owned(), key.to_owned()));
        }
    }
    FormData {
        source: 0,
        data_type: declared.data_type.clone(),
        declared,
        rows,
        may: page.may.clone(),
        commands,
        columns,
        type_description: None,
        refs: fs_forms_run::type_ref::RefFields::default(),
    }
}

pub(super) fn serve(source: &SourceSpec, scope: &str, rx: Receiver<Ask>) {
    let set = source.build().expect("the wish builds");
    let module = SampleModule::new(&set).expect("the module");
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");
    let cx = context();
    let read = || -> Vec<FormData> {
        set.slices
            .iter()
            .zip(&set.declared)
            .map(|(slice, declared)| {
                let mut q = PageQuery::default();
                q.form.clone_from(&slice.form);
                scope.clone_into(&mut q.scope);
                q.limit = 500;
                let page = rt.block_on(module.page(&cx, q)).expect("page");
                data_of(&page, declared)
            })
            .collect()
    };
    for ask in rx {
        match ask {
            Ask::Read(back) => {
                let _ = back.send(read());
            }
            Ask::Call(call, back) => {
                let done = rt
                    .block_on(module.apply(&stamped(&module, cx.clone(), call)))
                    .map(|_| ())
                    .map_err(|r| Coded::new(r.detail));
                let _ = back.send(done);
            }
        }
    }
}
