//! "Empty" is never shown when the truth is "the source is not there": for every block with a source.
//!
//! Pattern: none (tests; the parts of a region over records with a missing, a failed and a healthy module).

use std::sync::Arc;

use fs_components_words::Locale;

use super::shown;
use crate::composite::{CompositeRecords, RecordsPart};
use crate::form_at::SourceId;
use crate::form_data::FormRecords;
use crate::parts::Part;
use crate::place_info::PlaceInfo;
use crate::records::{Records, Unavailable};
use crate::view::{ActionView, Coded};
use crate::write::fixture::{FakeWriter, data, records};

fn block(place: &str, name: &str, n: u32) -> Part {
    Part::Block {
        place: place.to_owned(),
        elem: place.to_owned(),
        block: name.to_owned(),
        source: SourceId::from_layout(n),
        title: None,
        text: None,
        info: PlaceInfo::default(),
    }
}

/// Source 1 is a module that could not be connected.
fn missing() -> CompositeRecords {
    CompositeRecords::new(vec![RecordsPart::failed(
        [SourceId::from_layout(1)],
        Coded::new("host-notice-data-unreachable"),
    )])
    .expect("one part")
}

fn drawn(parts: &[Part], records: &dyn Records, locale: &Locale) -> Vec<Part> {
    shown(parts, records, (&[], &[], locale))
}

/// The lines of the notice in `place`, joined; panics without one.
fn said(parts: &[Part], place: &str) -> String {
    parts
        .iter()
        .find_map(|p| match p {
            Part::Locked { name, lines } if name == place => Some(lines.join("\n")),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no notice for {place}: {parts:?}"))
}

#[test]
fn every_block_of_a_missing_module_says_so_instead_of_standing_empty_in_both_languages() {
    for (lang, lead) in [("en", "not available"), ("de", "nicht verfügbar")] {
        let locale = Locale::from_posix(lang).expect("a locale");
        for name in ["table", "select", "board"] {
            let out = drawn(&[block("main", name, 1)], &missing(), &locale);
            assert_eq!(
                out.len(),
                1,
                "{name}: the empty block is not drawn: {out:?}"
            );
            let text = said(&out, "main");
            assert!(text.contains(lead), "{lang} {name}: {text}");
            assert!(text.contains("host-notice-data-unreachable"), "{text}");
        }
    }
}

#[test]
fn a_block_the_contract_keeps_when_empty_stays_under_the_notice() {
    let part = block("main", "calendar-grid", 1);
    let out = drawn(std::slice::from_ref(&part), &missing(), &Locale::english());
    assert_eq!(out.len(), 2, "{out:?}");
    assert!(said(&out, "main").contains("not available"));
    assert_eq!(out[1], part);
}

#[test]
fn a_window_whose_one_source_is_down_says_the_sentence_in_the_place() {
    let down = Unavailable("the planning module does not answer".to_owned());
    let out = drawn(&[block("main", "table", 1)], &down, &Locale::english());
    assert!(said(&out, "main").contains("the planning module does not answer"));
    assert_eq!(out.len(), 1);
}

#[test]
fn the_empty_state_does_not_claim_there_is_nothing() {
    let parts = [block("main", "table", 1), block("none", "empty-state", 0)];
    let make = ActionView {
        trigger: "activate".to_owned(),
        at: Some("none".to_owned()),
        source: SourceId::from_layout(1),
        command: "create".to_owned(),
        open: None,
        confirm: false,
        label: String::new(),
        hint: String::new(),
    };
    for actions in [vec![], vec![make]] {
        let out = shown(&parts, &missing(), (&actions, &[], &Locale::english()));
        assert_eq!(out.len(), 1, "{out:?}");
        said(&out, "main");
    }
}

#[test]
fn rows_that_are_still_there_stay_under_the_notice_and_a_healthy_source_says_nothing() {
    let mut all = data();
    all.declared.form.name = "rows".to_owned();
    all.source = 1;
    let writer = Arc::new(FakeWriter::default());
    let healthy = records(&writer, all);
    let part = block("main", "select", 1);
    let parts = std::slice::from_ref(&part);
    assert_eq!(drawn(parts, &healthy, &Locale::english()), parts);

    let mut old = healthy;
    old.problems = vec![(1, Coded::new("host-notice-data-unreachable"))];
    let out = drawn(parts, &old, &Locale::english());
    assert_eq!(out.len(), 2, "{out:?}");
    assert!(said(&out, "main").contains("may be old or incomplete"));
    assert_eq!(out[1], part);
}

#[test]
fn a_problem_of_another_source_changes_nothing() {
    let parts = [block("side", "table", 2)];
    assert_eq!(drawn(&parts, &missing(), &Locale::english()), parts);
}

#[test]
fn the_page_never_mounts_a_component_for_a_source_that_is_not_there() {
    // drawn unguarded, the select would be mounted (and this headless test could not even build it)
    assert_eq!(
        mounted_by(vec![block("main", "select", 1)], Arc::new(missing())),
        0
    );
}

/// How many block components a page mounts when it draws `parts` over `records`.
fn mounted_by(parts: Vec<Part>, records: Arc<dyn Records>) -> usize {
    use crate::after_write::AfterWrite;
    use crate::page::Page;
    use fs_components_words::Localized as _;

    fs_components::blinc::theme::ThemeState::init_default();
    crate::draw::mounts::tabs_tests::toolkit();
    let locale = Locale::english();
    let texts = crate::words::words(&locale);
    let ctx = crate::window::ctx_of(
        &texts,
        &locale,
        &crate::view::View::default(),
        records,
        Arc::new(crate::style::StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    );
    let page = Page {
        ctx,
        empty: String::new(),
        frame: String::new(),
        parts,
        labels: fs_components_widgets::states::Labels::for_locale(&locale),
    };
    let _ = page.column(&page.parts, 600.0, 400.0);
    page.ctx.mounts.lock().expect("mounts").len()
}

/// The child at `names`: a `select` that starts with its first record chosen, so a tab is shown.
fn first_chosen(source: u32) -> Part {
    let mut part = block("names", "select", source);
    if let Part::Block { info, .. } = &mut part {
        *info = crate::place_info::from_set([("scope", "boards"), ("at-start", "first")]);
    }
    part
}

/// A tabs frame: the names come from source `names`, the shown tab reads source 1.
fn tabs(names: u32) -> Part {
    Part::Frame {
        place: "main".to_owned(),
        elem: "frame:tabs".to_owned(),
        frame: "tabs".to_owned(),
        info: crate::place_info::from_set([("from", "records")]),
        children: vec![first_chosen(names), block("tab", "board", 1)],
    }
}

#[test]
fn a_tab_of_a_missing_module_says_so_inside_the_frame() {
    let mut names = data();
    names.declared.form.name = "rows".to_owned();
    names.source = 2;
    let mut healthy = records(&Arc::new(FakeWriter::default()), names);
    healthy.problems = vec![(1, Coded::new("host-notice-data-unreachable"))];
    assert_eq!(mounted_by(vec![tabs(2)], Arc::new(healthy)), 0);
}

#[test]
fn the_names_of_a_frame_whose_module_is_missing_say_so_too() {
    assert_eq!(mounted_by(vec![tabs(1)], Arc::new(missing())), 0);
}

/// A module for the hub whose read side is the missing one.
struct Gone;

impl crate::record_hub::Module for Gone {
    fn records(&self, _: Option<&str>) -> Arc<dyn Records> {
        Arc::new(missing())
    }
    fn connect(
        &self,
        _: Arc<dyn crate::record_hub::ChangeSink>,
    ) -> Result<Arc<dyn crate::record_hub::Link>, Coded> {
        Ok(Arc::new(Gone))
    }
}

impl crate::record_hub::Link for Gone {
    fn watch(&self, _: Option<&str>) {}
    fn rev(&self, _: Option<&str>) -> u64 {
        0
    }
    fn writer(&self, _: Option<&str>, _: u64) -> Arc<dyn Records> {
        Arc::new(crate::records::NoRecords)
    }
    fn write(
        &self,
        _: Option<&str>,
        _: u64,
        _: &mut dyn FnMut(&dyn Records) -> fs_components_kanban::Answer,
    ) -> (fs_components_kanban::Answer, Option<u64>) {
        (crate::records_refusal::refused("gone"), None)
    }
}

#[test]
fn the_problem_of_a_source_reaches_a_window_through_the_hub() {
    let key = crate::record_hub::RecordKey {
        range: "planning".to_owned(),
        scope: None,
    };
    let module: Arc<dyn crate::record_hub::Module> = Arc::new(Gone);
    let grip = crate::record_hub::RecordHub::new()
        .attach(&key, &module)
        .expect("attached");
    for records in [grip.records(), grip.cache()] {
        let out = drawn(&[block("main", "table", 1)], &*records, &Locale::english());
        assert!(said(&out, "main").contains("host-notice-data-unreachable"));
    }
}

/// A source that fills `mark` (who is an AI) is not bound to a block that would drop it: the block is locked and says why, a block
/// that draws the mark is drawn.
#[test]
fn a_block_that_does_not_draw_the_mark_never_gets_a_source_that_fills_it() {
    let mut marked = data();
    marked
        .declared
        .map
        .push(("mark".to_owned(), vec!["mod_mark".to_owned()]));
    let records = FormRecords {
        forms: vec![marked],
        ..FormRecords::default()
    };
    let locale = Locale::english();
    let out = drawn(&[block("main", "board", 1)], &records, &locale);
    assert_eq!(out.len(), 1, "the board is not drawn: {out:?}");
    assert!(said(&out, "main").contains("who is an AI"), "{out:?}");
    let codes = crate::form_check::problems("board", &records);
    assert!(
        codes.iter().any(|c| c.code == "mark-not-drawn"),
        "{codes:?}"
    );
    let bar = drawn(&[block("main", "toolbar", 1)], &records, &locale);
    assert!(matches!(bar.as_slice(), [Part::Block { .. }]), "{bar:?}");
}
