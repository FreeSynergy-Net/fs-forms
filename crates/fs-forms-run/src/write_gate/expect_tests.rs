//! The expectation end to end over a fake module with a compare-and-set store: the revision of a record is read with it
//! (`RecordView.revision`), pinned when the dialog opens, never asked and never an argument, sent as the `expect` of the write, and a
//! save over a record that moved meanwhile is refused as a conflict (the host reads again, the old dialog is spent, the next opening
//! shows and pins the new record).
//!
//! Tests: (a) open + save; (b) a second writer moves the record, the first dialog is refused and the host reloaded (a and b are the proof
//! of the same pin); (c) a command that declares none sends none, a required one without a pin is refused before sending, a port without
//! `invoke_command_expecting` refuses instead of sending; (d) after the conflict the dialog shows the NEW values and the next save carries
//! the new pin; a delete confirm uses the revision seen when it was chosen; a background reload does not change the sent expect.
//!
//! Pattern: Fake (a module with a CAS store behind the port `Writer`), Spy (the calls it was sent).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture, WriteValue};
use fs_interfaces::module::RevisionToken;
use fs_module::Expect;

use super::fire_tests::{PLACE, action, text};
use super::{DialogKey, Expectation, WriteGate};
use crate::command_params::{Access, DeclaredCommand, declared, param};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRecords};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::write::fixture::{data, first};
use crate::write::{Invocation, Writer};

const UPDATE: &str = "x.update";
const TOUCH: &str = "x.touch";
const DELETE: &str = "x.delete";

/// The state of the module: the title and the revision of the one record, whether it is gone, and how many writes the store took.
#[derive(Debug)]
struct Store {
    title: String,
    rev: Option<u64>,
    gone: bool,
    writes: usize,
}

/// A module with a CAS store: a write that carries an `expect` other than the current revision is `form-source-conflict` and writes
/// nothing.
#[derive(Debug)]
struct Cas {
    store: Mutex<Store>,
    calls: Mutex<Vec<Invocation>>,
    reloads: Mutex<usize>,
}

impl Cas {
    fn new(rev: Option<u64>) -> Arc<Self> {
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
    fn other_writer(&self, title: &str) {
        let mut s = self.store.lock().unwrap();
        s.title = title.to_owned();
        s.rev = s.rev.map(|r| r + 1);
        s.writes += 1;
    }

    fn rev(&self) -> Option<u64> {
        self.store.lock().unwrap().rev
    }

    /// The form as the module serves it: the title as a value, the revision beside the values (never a value).
    fn data(&self) -> FormData {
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
fn commands() -> Vec<DeclaredCommand> {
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

fn records_of(cas: &Arc<Cas>) -> Arc<FormRecords> {
    Arc::new(FormRecords {
        provider: "tasks".into(),
        forms: vec![cas.data()],
        writer: Some(cas.clone()),
        declared: commands(),
        ..FormRecords::default()
    })
}

fn gate_over(records: Arc<dyn Records>) -> WriteGate {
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

fn gate(cas: &Arc<Cas>) -> WriteGate {
    gate_over(records_of(cas))
}

/// Records of a port that never learned `invoke_command_expecting` (it forwards the old call only).
#[derive(Debug)]
struct OldPort(Arc<FormRecords>);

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

fn save(g: &WriteGate, command: &str, title: &str) -> Result<(), String> {
    g.fire(
        Gesture::menu_entry(command).answered(),
        Some(&first()),
        &[text("title", title)],
    )
    .map(|_| ())
    .map_err(|why| why.code)
}

fn expects(cas: &Cas) -> Vec<Option<String>> {
    cas.calls
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.expect.as_ref().map(|t| t.wire().to_owned()))
        .collect()
}

fn shown_title(g: &WriteGate, command: &str) -> Vec<WriteValue> {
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

fn now_at(g: &WriteGate) -> Option<String> {
    g.records
        .revision(g.at(), &first())
        .map(|t| t.wire().to_owned())
}

#[test]
fn a_open_and_save_sends_the_pinned_revision_as_expect_asks_none_and_the_store_moves_on() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    let ask = g
        .ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap()
        .expect("the edit asks");
    let names: Vec<String> = ask.fields().iter().map(|f| f.name.clone()).collect();
    assert_eq!(
        names,
        ["title"],
        "neither the id nor the revision is a field"
    );
    assert_eq!(save(&g, UPDATE, "New"), Ok(()));
    let calls = cas.calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].expect,
        Some(RevisionToken::from_wire("7".to_owned()))
    );
    assert!(
        calls[0].args.iter().all(|(n, _)| n != "rev"),
        "the revision is no argument: {:?}",
        calls[0].args
    );
    assert_eq!(cas.rev(), Some(8), "the store is at N+1");
    assert_eq!(
        now_at(&g).as_deref(),
        Some("8"),
        "the host read again after the save"
    );
}

#[test]
fn b_a_record_that_moved_meanwhile_refuses_the_save_writes_nothing_and_the_host_reads_again() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    let writes = cas.store.lock().unwrap().writes;
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    let s = cas.store.lock().unwrap();
    assert_eq!(
        (s.title.as_str(), s.writes),
        ("Other", writes),
        "nothing was written"
    );
    drop(s);
    assert_eq!(expects(&cas), [Some("7".to_owned())], "the pin was sent");
    assert_eq!(*cas.reloads.lock().unwrap(), 1, "the host reloaded");
    assert_eq!(now_at(&g).as_deref(), Some("8"));
    let key = DialogKey::new("cards-in-columns", UPDATE, &first());
    assert_eq!(g.records.dialogs(g.at()).unwrap().pinned(&key), None);
}

#[test]
fn c_a_command_declaring_none_sends_none_and_a_required_one_without_a_pin_is_refused_before_sending()
 {
    let cas = Cas::new(None);
    let g = gate(&cas);
    // declares none (`x.touch`): no expect, the call goes
    g.ask_of(Gesture::menu_entry(TOUCH), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
    // required (`x.update`) and the record said no revision: refused here, the module is never asked
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    assert_eq!(
        save(&g, UPDATE, "U"),
        Err(super::MISSING_EXPECTATION.to_owned())
    );
    assert_eq!(expects(&cas).len(), 1, "no second call reached the module");
}

#[test]
fn c_a_command_that_declares_none_never_sends_the_revision_the_record_has() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(TOUCH), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
}

#[test]
fn c_a_port_without_invoke_command_expecting_refuses_a_required_command_instead_of_sending_it() {
    let cas = Cas::new(Some(7));
    let g = gate_over(Arc::new(OldPort(records_of(&cas))));
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    assert!(save(&g, UPDATE, "Mine").is_err(), "refused, never sent");
    assert!(
        cas.calls.lock().unwrap().is_empty(),
        "the module saw no call: the expectation was not dropped silently"
    );
    assert_eq!(cas.store.lock().unwrap().title, "Old");
    // the command that wants none still goes through the old way
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert_eq!(expects(&cas), [None]);
}

#[test]
fn d_after_the_conflict_the_dialog_shows_the_new_record_and_the_next_save_carries_the_new_pin() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    assert!(save(&g, UPDATE, "Mine").is_err());
    // the old dialog is spent: its input belongs to the old record and is never sent with the new revision
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    assert_eq!(
        expects(&cas).len(),
        1,
        "the second try never reached the module"
    );
    // the dialog opened again shows the NEW record, not the old input
    assert_eq!(
        shown_title(&g, UPDATE),
        [WriteValue::Text("Other".to_owned())]
    );
    assert_eq!(save(&g, UPDATE, "Mine"), Ok(()));
    assert_eq!(expects(&cas), [Some("7".to_owned()), Some("8".to_owned())]);
    assert_eq!(
        (cas.rev(), cas.store.lock().unwrap().title.clone()),
        (Some(9), "Mine".to_owned())
    );
}

#[test]
fn a_delete_confirm_sends_the_revision_of_the_record_seen_when_it_was_chosen() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas);
    let ask = g
        .ask_of(Gesture::menu_entry(DELETE), Some(&first()))
        .unwrap()
        .expect("a delete asks");
    assert!(
        ask.fields().is_empty(),
        "no field, the revision is not asked"
    );
    cas.other_writer("Other");
    let refused = g
        .fire(Gesture::menu_entry(DELETE).answered(), Some(&first()), &[])
        .unwrap_err();
    assert_eq!(refused.code, "form-source-conflict");
    assert_eq!(expects(&cas), [Some("7".to_owned())]);
    assert!(
        !cas.store.lock().unwrap().gone,
        "the changed record was not deleted"
    );
    // chosen again on the new record: accepted with the new revision
    g.ask_of(Gesture::menu_entry(DELETE), Some(&first()))
        .unwrap();
    g.fire(Gesture::menu_entry(DELETE).answered(), Some(&first()), &[])
        .expect("accepted");
    assert!(cas.store.lock().unwrap().gone);
    assert_eq!(expects(&cas)[1].as_deref(), Some("8"));
}

#[test]
fn a_background_reload_between_open_and_save_does_not_change_the_sent_expect() {
    let cas = Cas::new(Some(7));
    let records = records_of(&cas);
    let g = gate_over(records.clone());
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    cas.other_writer("Other");
    // the host reads the module again behind the dialog: it now sees revision 8
    *records.fresh.write().unwrap() = Some(Arc::new(vec![cas.data()]));
    assert_eq!(now_at(&g).as_deref(), Some("8"));
    assert_eq!(
        save(&g, UPDATE, "Mine"),
        Err("form-source-conflict".to_owned())
    );
    assert_eq!(
        expects(&cas),
        [Some("7".to_owned())],
        "the pin of the opening was sent, not what the reload saw"
    );
}

#[test]
fn the_expectation_is_what_the_declaration_says_and_an_unknown_word_counts_as_required() {
    let all = commands();
    assert!(Expectation::of(Some(&all[0])).is_required());
    assert!(!Expectation::of(Some(&all[1])).is_required());
    assert!(!Expectation::of(None).is_required());
    let mut other = declared("y.update", Vec::new());
    other.expect = Expect::from_word("maybe");
    assert!(
        Expectation::of(Some(&other)).is_required(),
        "fail closed: a word this host does not know is read as required"
    );
    assert!(
        Expectation::of(Some(&other)).expect_of(None).is_err(),
        "and without a pin it is refused"
    );
}
