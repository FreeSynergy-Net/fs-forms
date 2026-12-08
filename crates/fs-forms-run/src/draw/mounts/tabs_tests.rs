//! The mounted frame `tabs` over records that change: nothing chosen, a record removed (also the last one), a record just made, and
//! when the page keeps the mount or makes a new one. What the frame draws is seen by the places of the children it asks for.
//!
//! Pattern: none (tests; the real frame, `select` choice and page scope over `FormRecords` with rows of the test).

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, Once, PoisonError};

use fs_components::blinc::core::reactive::global_graph;
use fs_components::blinc::core::{BlincContextState, HookState};
use fs_components::blinc::layout::div::div;
use fs_components_core::page_scope::PageScope;

use crate::SourceId;
use crate::draw::Ctx;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::form_data::{FormData, FormRecords};
use crate::frame_run::{DrawChild, FramePart, MountedFrame};
use crate::made::MadeScope;
use crate::page_scope::HostScope;
use crate::parts::Part;
use crate::place_info::{PlaceInfo, from_set};
use crate::write::fixture::{FakeWriter, data, records};

const ELEM: &str = "frame:board/tabs";
const SCOPE: &str = "boards";

fn block(place: &str, name: &str, info: PlaceInfo) -> Part {
    Part::Block {
        place: place.to_owned(),
        elem: format!("block:board/{place}"),
        block: name.to_owned(),
        source: SourceId::UNSAID,
        title: None,
        text: None,
        info,
    }
}

/// The state of the toolkit a window sets up: the tabs keep what they show in it.
pub(crate) fn toolkit() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if !BlincContextState::is_initialized() {
            BlincContextState::init(
                global_graph(),
                Arc::new(Mutex::new(HookState::new())),
                Arc::new(AtomicBool::new(false)),
            );
        }
    });
}

/// A page with one tabs frame over the records `keys`.
struct Tabs {
    records: Arc<FormRecords>,
    row: FormData,
    scope: Arc<HostScope>,
    ctx: Ctx,
    info: PlaceInfo,
    children: Vec<Part>,
}

impl Tabs {
    /// `names` are the settings of the child at `names` beside its scope.
    fn new(keys: &[&str], names: &[(&str, &str)]) -> Self {
        toolkit();
        let mut row = data();
        row.declared.form.name = "rows".to_owned();
        let records = Arc::new(records(&Arc::new(FakeWriter::default()), row.clone()));
        let scope = HostScope::new();
        let mut ctx = tests_ctx();
        ctx.records = records.clone();
        ctx.scope = scope.clone();
        let names = from_set([("scope", SCOPE)].into_iter().chain(names.iter().copied()));
        let tabs = Self {
            records,
            row,
            scope,
            ctx,
            info: from_set([("from", "records")]),
            children: vec![
                block("names", "select", names),
                block("tab", "board", from_set([])),
            ],
        };
        tabs.set(keys);
        tabs
    }

    /// The module now has exactly the records `keys`.
    fn set(&self, keys: &[&str]) {
        let mut after = self.row.clone();
        let one = after.rows[0].clone();
        after.rows = keys
            .iter()
            .map(|key| {
                let mut row = one.clone();
                (*key).clone_into(&mut row.key);
                row
            })
            .collect();
        *self
            .records
            .fresh
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(vec![after]));
    }

    fn part<'a>(&'a self, elem: &'a str, info: &'a PlaceInfo) -> FramePart<'a> {
        FramePart {
            elem,
            info,
            children: &self.children,
        }
    }

    fn mounted(&self, elem: &str, info: &PlaceInfo) -> Arc<dyn MountedFrame> {
        self.ctx
            .mounts
            .frame("tabs", &self.part(elem, info), &self.ctx)
            .expect("the frame is mounted")
    }

    /// Draws the frame; the places of the children it drew.
    fn draw(&self) -> Vec<String> {
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let seen = drawn.clone();
        let child: DrawChild = Arc::new(move |child, _, _| {
            seen.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(child.place().to_owned());
            div()
        });
        let _ = self.mounted(ELEM, &self.info).draw(
            &self.part(ELEM, &self.info),
            &self.ctx,
            (800.0, 600.0),
            &child,
        );
        let drawn = drawn.lock().unwrap_or_else(PoisonError::into_inner);
        drawn.clone()
    }

    fn chosen(&self) -> Option<String> {
        self.scope.chosen(SCOPE)
    }
}

#[test]
fn while_nothing_is_chosen_no_child_is_drawn() {
    let tabs = Tabs::new(&["urn:b:1", "urn:b:2"], &[]);
    assert_eq!(tabs.draw(), Vec::<String>::new());
    assert_eq!(tabs.chosen(), None);
    tabs.scope.choose(SCOPE, Some("urn:b:2"));
    assert_eq!(tabs.draw(), ["tab"]);
}

#[test]
fn a_removed_record_moves_the_choice_and_after_the_last_one_the_plain_select_stands() {
    let tabs = Tabs::new(&["urn:b:1", "urn:b:2"], &[("at-start", "first")]);
    assert_eq!(tabs.draw(), ["tab"]);
    assert_eq!(tabs.chosen().as_deref(), Some("urn:b:1"));

    tabs.set(&["urn:b:2"]);
    assert_eq!(tabs.draw(), ["tab"]);
    assert_eq!(tabs.chosen().as_deref(), Some("urn:b:2"));

    tabs.set(&[]);
    assert_eq!(tabs.draw(), ["names"]);
    assert_eq!(tabs.chosen(), None);
}

#[test]
fn a_record_just_made_is_chosen_by_the_tabs() {
    let tabs = Tabs::new(&["urn:b:1"], &[("at-start", "first")]);
    tabs.draw();
    tabs.scope.made("urn:b:new");
    tabs.set(&["urn:b:1", "urn:b:new"]);
    assert_eq!(tabs.draw(), ["tab"]);
    assert_eq!(tabs.chosen().as_deref(), Some("urn:b:new"));
}

#[test]
fn the_very_first_record_made_is_taken_by_the_frame() {
    // no `at-start`, and another record arrives in the same read: only the record just made can be the reason for the choice
    let tabs = Tabs::new(&[], &[]);
    assert_eq!(tabs.draw(), ["names"]);
    tabs.scope.made("urn:b:new");
    tabs.set(&["urn:b:other", "urn:b:new"]);
    assert_eq!(tabs.draw(), ["tab"]);
    assert_eq!(tabs.chosen().as_deref(), Some("urn:b:new"));
}

#[test]
fn the_page_keeps_the_mount_until_the_settings_of_the_frame_change() {
    let tabs = Tabs::new(&["urn:b:1"], &[]);
    let first = tabs.mounted(ELEM, &tabs.info);
    tabs.set(&["urn:b:1", "urn:b:2"]);
    assert!(Arc::ptr_eq(&first, &tabs.mounted(ELEM, &tabs.info)));

    // another frame of the page has its own mount and does not push this one out
    let other = tabs.mounted("frame:board/other", &tabs.info);
    assert!(!Arc::ptr_eq(&first, &other));
    assert!(Arc::ptr_eq(&first, &tabs.mounted(ELEM, &tabs.info)));

    let left = from_set([("from", "records"), ("position", "left")]);
    let replaced = tabs.mounted(ELEM, &left);
    assert!(!Arc::ptr_eq(&first, &replaced));
    assert!(Arc::ptr_eq(&replaced, &tabs.mounted(ELEM, &left)));
    // the old one is gone, not kept beside the new one
    assert!(!Arc::ptr_eq(&first, &tabs.mounted(ELEM, &tabs.info)));
}
