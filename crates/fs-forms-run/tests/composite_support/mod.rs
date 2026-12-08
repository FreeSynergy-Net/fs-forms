//! A part for the tests of the composite: a module with a history of its own that writes down what it was asked.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_forms_bind::{FormRef, ModuleForm};
use fs_forms_run::{
    Answer, Coded, CompositeRecords, DeclaredCommand, FormAt, FormData, FormRow, Records,
    RecordsPart, SideItem, SourceId, UndoState, declared, refused,
};

pub type Log = Arc<Mutex<Vec<String>>>;

#[derive(Default)]
pub struct Spy {
    pub name: &'static str,
    pub log: Log,
    /// The source the rows say (0 = none).
    pub source: u32,
    /// Held plain: writes are accepted and make no step.
    pub plain: bool,
    pub refuse_undo: AtomicBool,
    pub unavailable: bool,
    pub done: AtomicUsize,
    pub undone: AtomicUsize,
    pub counter: AtomicU64,
    pub reads: AtomicUsize,
    /// Run once while the rows are asked for (between the routing of a call and its sending).
    pub on_forms: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Spy {
    pub fn new(name: &'static str, source: u32, log: &Log) -> Self {
        Self {
            name,
            source,
            log: log.clone(),
            ..Self::default()
        }
    }

    fn say(&self, what: &str) {
        self.log
            .lock()
            .unwrap()
            .push(format!("{} {what}", self.name));
    }

    fn written(&self) -> Answer {
        self.say("write");
        if !self.plain {
            self.done.fetch_add(1, Ordering::SeqCst);
            self.undone.store(0, Ordering::SeqCst);
        }
        Answer::Accepted
    }
}

pub fn rows(source: u32, key: &str) -> FormData {
    let mut data = FormData::read_only(
        ModuleForm {
            form: FormRef {
                name: "rows".into(),
                major: 1,
                minor: 0,
            },
            data_type: String::new(),
            map: Vec::new(),
            fields: Vec::new(),
        },
        vec![FormRow::of(key, &[])],
    );
    data.source = source;
    data
}

impl Records for Spy {
    fn side(&self) -> Vec<SideItem> {
        vec![SideItem {
            key: self.name.into(),
            label: self.name.into(),
        }]
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        let hook = self.on_forms.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        Arc::new(vec![rows(self.source, self.name)])
    }
    fn command_of(&self, _at: FormAt<'_>, _channel: &str) -> Option<String> {
        Some(self.name.into())
    }
    fn channel_of(&self, _at: FormAt<'_>, _command: &str) -> Option<String> {
        Some(self.name.into())
    }
    fn can_channel(&self, _at: FormAt<'_>, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn can_command(&self, _at: FormAt<'_>, _command: &str, _record: Option<&str>) -> bool {
        true
    }
    fn naming_field(&self, _at: FormAt<'_>) -> Option<String> {
        Some(self.name.into())
    }
    fn prefill(&self, _at: FormAt<'_>, _record: &str, _field: &str) -> Vec<String> {
        vec![self.name.into()]
    }
    fn page(&self, _at: FormAt<'_>, _scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        Ok(Some(vec![FormRow::of(self.name, &[])]))
    }
    fn command_decl(&self, _source: SourceId, command: &str) -> Option<DeclaredCommand> {
        (command == "task.edit" || command == self.name).then(|| {
            let mut c = declared(command, Vec::new());
            c.revert = Some(self.name.into());
            c
        })
    }
    fn invoke(
        &self,
        _at: FormAt<'_>,
        _c: &str,
        _r: Option<&str>,
        _v: &[(String, String)],
    ) -> Answer {
        self.written()
    }
    fn invoke_command(
        &self,
        _at: FormAt<'_>,
        _c: &str,
        _r: Option<&str>,
        _a: &[(String, String)],
    ) -> Answer {
        self.written()
    }
    fn invoke_made(
        &self,
        _at: FormAt<'_>,
        _c: &str,
        _r: Option<&str>,
        _v: &[(String, String)],
    ) -> (Answer, Option<String>) {
        (self.written(), Some(self.name.into()))
    }
    fn invoke_command_made(
        &self,
        _at: FormAt<'_>,
        _c: &str,
        _r: Option<&str>,
        _a: &[(String, String)],
    ) -> (Answer, Option<String>) {
        (self.written(), Some(self.name.into()))
    }
    fn history(&self) -> UndoState {
        UndoState {
            undoable: self.done.load(Ordering::SeqCst),
            redoable: self.undone.load(Ordering::SeqCst),
        }
    }
    fn step_back(&self, redo: bool) -> Answer {
        if self.refuse_undo.load(Ordering::SeqCst) {
            return refused("host-notice-undo-conflict");
        }
        self.say(if redo { "redo" } else { "undo" });
        let (from, to) = if redo {
            (&self.undone, &self.done)
        } else {
            (&self.done, &self.undone)
        };
        from.fetch_sub(1, Ordering::SeqCst);
        to.fetch_add(1, Ordering::SeqCst);
        Answer::Accepted
    }
    fn changed(&self) -> u64 {
        self.counter.load(Ordering::SeqCst)
    }
    fn reread(&self) -> Result<(), Coded> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn rescope(&self, scope: &str, chosen: Option<&str>) -> bool {
        self.say(&format!("scope {scope} {}", chosen.unwrap_or("-")));
        true
    }
    fn unavailable(&self) -> Option<String> {
        self.unavailable.then(|| format!("{} is gone", self.name))
    }
    fn is_sample(&self) -> bool {
        self.name == "board"
    }
    fn stale(&self) -> Option<String> {
        self.unavailable.then(|| self.name.into())
    }
}

pub fn s(n: u32) -> SourceId {
    SourceId::from_layout(n)
}

pub fn at(n: u32) -> FormAt<'static> {
    FormAt::new(s(n), "rows")
}

/// Source 1 is the module `planning`, source 2 the module `board`; both offer `rows`.
pub fn window(planning: &Arc<Spy>, board: &Arc<Spy>) -> CompositeRecords {
    CompositeRecords::new(vec![
        RecordsPart::new([s(1)], planning.clone()),
        RecordsPart::new([s(2)], board.clone()),
    ])
    .unwrap()
}

pub fn pair() -> (Log, Arc<Spy>, Arc<Spy>) {
    let log = Log::default();
    let planning = Arc::new(Spy::new("planning", 1, &log));
    let board = Arc::new(Spy::new("board", 2, &log));
    (log, planning, board)
}

pub fn taken(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.lock().unwrap())
}
