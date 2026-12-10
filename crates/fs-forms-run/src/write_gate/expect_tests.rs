//! The carried value end to end over a fake module with a compare-and-set store: the revision of a record is read with it, pinned when the
//! dialog opens, never asked, sent back unchanged, and a save over a record that moved meanwhile is refused as a conflict (the host reads
//! again, the old dialog is spent, the next opening shows and pins the new record).
//!
//! Tests: (a) open + save; (b) a second writer moves the record, the first dialog is refused and the host reloaded; (c) a record without
//! the value (optional sends nothing, required is refused before sending); (d) after the conflict the dialog shows the NEW values and the
//! next save carries the new pin; a delete confirm uses the revision seen when it was chosen; plus rows on `CarriedValues`.
//!
//! Pattern: Fake (a module with a CAS store behind the port `Writer`), Spy (the calls it was sent).

use std::sync::{Arc, Mutex};

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteValue};

use super::fire_tests::{PLACE, action, text};
use super::{CarriedValues, DialogKey, WriteGate};
use crate::command_params::{Access, DeclaredCommand, declared, param};
use crate::form_data::{FormData, FormRecords};
use crate::view::Coded;
use crate::write::fixture::{data, first};
use crate::write::{Invocation, Writer};
use fs_module::Param;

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

/// A module with a CAS store: a write that carries a revision other than the current one is `form-source-conflict` and writes nothing.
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

    fn data(&self) -> FormData {
        let s = self.store.lock().unwrap();
        let mut d = data();
        d.declared
            .map
            .push(("version".to_owned(), vec!["rev".to_owned()]));
        d.declared
            .map
            .push(("caption".to_owned(), vec!["title".to_owned()]));
        d.commands
            .extend([UPDATE, TOUCH, DELETE].map(str::to_owned));
        let key = first();
        let row = d.rows.iter_mut().find(|r| r.key == key).expect("a row");
        row.may.extend([UPDATE, TOUCH, DELETE].map(str::to_owned));
        let mut with = row.clone().with_values("caption", &[("title", &s.title)]);
        if let Some(rev) = s.rev {
            with = with.with_values("version", &[("rev", &rev.to_string())]);
        }
        *row = with;
        d
    }
}

impl Writer for Cas {
    fn invoke(&self, call: &Invocation) -> Result<(), Coded> {
        self.calls.lock().unwrap().push(call.clone());
        let mut s = self.store.lock().unwrap();
        let sent = call.args.iter().find(|(n, _)| n == "rev");
        if let (Some((_, sent)), Some(now)) = (sent, s.rev)
            && *sent != now.to_string()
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

fn commands(rev_required: bool) -> Vec<DeclaredCommand> {
    let one_of = vec![vec!["id".to_owned(), "record".to_owned()]];
    let mut rev = Param::new("rev").carried();
    rev.required = rev_required;
    let mut update = declared(
        UPDATE,
        vec![param("id", false), param("title", true), rev.clone()],
    );
    update.one_of.clone_from(&one_of);
    let mut touch = declared(
        TOUCH,
        vec![
            param("id", false),
            param("title", true),
            Param::new("rev").carried(),
        ],
    );
    touch.one_of.clone_from(&one_of);
    let mut delete = declared(DELETE, vec![param("id", false), rev]);
    delete.one_of = one_of;
    delete.access = Some(Access::Delete);
    vec![update, touch, delete]
}

fn gate(cas: &Arc<Cas>, rev_required: bool) -> WriteGate {
    let records = FormRecords {
        provider: "tasks".into(),
        forms: vec![cas.data()],
        writer: Some(cas.clone()),
        declared: commands(rev_required),
        ..FormRecords::default()
    };
    WriteGate {
        source: crate::SourceId::UNSAID,
        records: Arc::new(records),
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

fn save(g: &WriteGate, command: &str, title: &str) -> Result<(), String> {
    g.fire(
        Gesture::menu_entry(command).answered(),
        Some(&first()),
        &[text("title", title)],
    )
    .map(|_| ())
    .map_err(|why| why.code)
}

fn sent(cas: &Cas) -> Vec<Vec<(String, String)>> {
    cas.calls
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.args.clone())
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

#[test]
fn a_open_and_save_sends_the_pinned_revision_asks_none_and_the_store_moves_on() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas, true);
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
    let args = sent(&cas);
    assert_eq!(args.len(), 1);
    assert!(
        args[0].contains(&("rev".to_owned(), "7".to_owned())),
        "{args:?}"
    );
    assert_eq!(cas.rev(), Some(8), "the store is at N+1");
    assert_eq!(
        g.records.prefill(g.at(), &first(), "rev"),
        ["8"],
        "the host read again after the save"
    );
}

#[test]
fn b_a_record_that_moved_meanwhile_refuses_the_save_writes_nothing_and_the_host_reads_again() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas, true);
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
    assert_eq!(*cas.reloads.lock().unwrap(), 1, "the host reloaded");
    assert_eq!(g.records.prefill(g.at(), &first(), "rev"), ["8"]);
    let key = DialogKey::new("cards-in-columns", UPDATE, &first());
    assert_eq!(g.records.dialogs(g.at()).unwrap().pinned(&key), None);
}

#[test]
fn c_a_record_without_the_value_sends_nothing_for_an_optional_param_and_refuses_a_required_one_before_sending()
 {
    let cas = Cas::new(None);
    let g = gate(&cas, true);
    // optional carried (`x.touch`): nothing attached, the call goes
    g.ask_of(Gesture::menu_entry(TOUCH), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, TOUCH, "T"), Ok(()));
    assert!(
        sent(&cas)[0].iter().all(|(n, _)| n != "rev"),
        "{:?}",
        sent(&cas)
    );
    // required carried (`x.update`): refused here, the module is never asked
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    assert_eq!(save(&g, UPDATE, "U"), Err("form-write-missing".to_owned()));
    assert_eq!(sent(&cas).len(), 1, "no second call reached the module");
}

#[test]
fn d_after_the_conflict_the_dialog_shows_the_new_record_and_the_next_save_carries_the_new_pin() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas, true);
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
        sent(&cas).len(),
        1,
        "the second try never reached the module"
    );
    // the dialog opened again shows the NEW record, not the old input
    assert_eq!(
        shown_title(&g, UPDATE),
        [WriteValue::Text("Other".to_owned())]
    );
    assert_eq!(save(&g, UPDATE, "Mine"), Ok(()));
    let args = sent(&cas);
    assert!(
        args[1].contains(&("rev".to_owned(), "8".to_owned())),
        "{args:?}"
    );
    assert_eq!(
        (cas.rev(), cas.store.lock().unwrap().title.clone()),
        (Some(9), "Mine".to_owned())
    );
}

#[test]
fn a_delete_confirm_carries_the_revision_of_the_record_seen_when_it_was_chosen() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas, true);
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
}

#[test]
fn the_carried_names_are_those_the_declaration_marks_and_an_undeclared_param_is_asked() {
    let all = commands(true);
    let carried = CarriedValues::of(Some(&all[0]));
    assert_eq!(
        carried
            .names()
            .map(super::ParamName::as_str)
            .collect::<Vec<_>>(),
        ["rev"]
    );
    assert!(carried.hides("rev") && !carried.hides("title"));
    let none = CarriedValues::of(Some(&declared("y.update", vec![param("rev", true)])));
    assert!(
        none.is_empty(),
        "an undeclared `rev` is an ordinary parameter"
    );
    assert!(CarriedValues::of(None).is_empty());
}

#[test]
fn an_argument_a_caller_gives_under_the_name_of_a_carried_value_is_replaced_by_the_pin() {
    let cas = Cas::new(Some(7));
    let g = gate(&cas, true);
    g.ask_of(Gesture::menu_entry(UPDATE), Some(&first()))
        .unwrap();
    let forged = WriteArg {
        name: "rev".into(),
        value: WriteValue::Text("99".into()),
    };
    g.fire(
        Gesture::menu_entry(UPDATE).answered(),
        Some(&first()),
        &[text("title", "T"), forged],
    )
    .expect("accepted with the pin");
    let args = sent(&cas);
    assert_eq!(args[0].iter().filter(|(n, _)| n == "rev").count(), 1);
    assert!(args[0].contains(&("rev".to_owned(), "7".to_owned())));
}
