//! The one lookup and its rule: an unsaid source is answered only while ONE source serves the form (never "the first wins"), the
//! window then says which form and which sources; and which descriptions of `forms/` have such a form.
//!
//! Pattern: none (tests). Mutant (by hand, red): `at_typed` takes the first match for an unsaid source.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::Limits;

use super::{FormAt, SourceId};
use crate::form_data::{FormData, FormRecords};
use crate::records::Records;
use crate::view::{Coded, MenuItem, MenuState, View};
use crate::write::fixture::{FakeWriter, data, records};

const MAKE: &str = "x.make";
const FORM: &str = "cards-in-columns";

/// The fixture form read for the source `n`; `may` = the page of this source may make a record.
fn of_source(n: u32, may: bool) -> FormData {
    let mut d = data();
    d.source = n;
    d.commands.push(MAKE.to_owned());
    if may {
        d.may.push(MAKE.to_owned());
    }
    d
}

fn two(w: &Arc<FakeWriter>) -> FormRecords {
    let mut r = records(w, of_source(1, false));
    r.forms.push(of_source(2, true));
    r
}

fn said(n: u32) -> FormAt<'static> {
    FormAt::new(SourceId::from_layout(n), FORM)
}

#[test]
fn an_unsaid_source_is_answered_only_while_one_source_serves_the_form() {
    let one = [of_source(1, true)];
    assert!(FormData::at(&one, FormAt::unsaid(FORM)).is_some());
    let both = [of_source(1, true), of_source(2, true)];
    assert!(FormData::at(&both, FormAt::unsaid(FORM)).is_none());
    assert_eq!(FormData::at(&both, said(2)).map(|d| d.source), Some(2));
    assert!(
        FormData::at(&both, said(3)).is_none(),
        "a source nobody serves"
    );
    let unnumbered = [of_source(0, true)];
    assert!(
        FormData::at(&unnumbered, said(3)).is_some(),
        "data that say no source"
    );
}

#[test]
fn several_sources_and_no_word_which_lock_and_a_said_source_reaches_its_own_rows() {
    let w = Arc::new(FakeWriter::default());
    let r = two(&w);
    assert!(!r.can_command(FormAt::unsaid(FORM), MAKE, None));
    assert_eq!(r.naming_field(FormAt::unsaid(FORM)), None);
    assert_eq!(
        r.invoke_command(FormAt::unsaid(FORM), MAKE, None, &[]),
        crate::records::refused("locked")
    );
    assert!(
        w.calls.lock().unwrap().is_empty(),
        "the module is not asked"
    );
    assert!(!r.can_command(said(1), MAKE, None), "source 1 may not");
    assert!(r.can_command(said(2), MAKE, None));
    assert_eq!(
        r.invoke_command(said(2), MAKE, None, &[]),
        fs_components_kanban::Answer::Accepted
    );
    assert_eq!(w.calls.lock().unwrap()[0].source, SourceId::from_layout(2));
}

/// A view made by hand: one menu command that says no source.
fn unsaid_view() -> View {
    let mut line = MenuItem::new(MAKE, "New", MenuState::Coming);
    line.command = Some(MAKE.to_owned());
    View {
        menu: vec![line],
        ..View::default()
    }
}

#[test]
fn the_window_says_once_which_form_and_which_sources() {
    let w = Arc::new(FakeWriter::default());
    assert_eq!(
        crate::unsaid::notices(&unsaid_view(), &two(&w)),
        vec![
            Coded::new(crate::unsaid::AMBIGUOUS)
                .with("form", FORM)
                .with("sources", "1, 2")
        ]
    );
    assert_eq!(
        crate::unsaid::notices(&unsaid_view(), &records(&w, of_source(1, true))),
        []
    );
    assert_eq!(crate::unsaid::notices(&View::default(), &two(&w)), []);
}

/// The forms several sources of a description serve: what its blocks draw per source, and the heads a binding takes from one.
fn shared_forms(text: &str, name: &str) -> Vec<(String, Vec<u32>)> {
    let layout = read_layout(&mut text.as_bytes(), Path::new(name), Format::Toml)
        .expect("a description")
        .check(&fs_forms_layout::OpenCatalog, &Limits::declared())
        .expect("a checked description");
    let mut served: BTreeMap<String, Vec<u32>> = BTreeMap::default();
    for want in crate::feed::wants_of(&layout) {
        for form in want.forms {
            served.entry(form).or_default().push(want.n);
        }
    }
    for feed in crate::feed::feeds_of(&layout) {
        for h in feed.heads {
            let form = crate::lanes::heads_form(&feed.block, &h.slot).expect("a heads form");
            served.entry(form).or_default().push(h.source);
        }
    }
    served
        .into_iter()
        .filter_map(|(form, mut n)| {
            n.sort_unstable();
            n.dedup();
            (n.len() > 1).then_some((form, n))
        })
        .collect()
}

#[test]
fn which_descriptions_have_a_form_that_several_sources_serve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forms");
    let mut found = Vec::new();
    let mut dirs: Vec<_> = std::fs::read_dir(root)
        .expect("forms")
        .map(|d| d.expect("a directory").path())
        .collect();
    dirs.sort();
    for dir in dirs {
        for file in std::fs::read_dir(&dir).expect("a program") {
            let path = file.expect("a file").path();
            if path.extension().is_none_or(|x| x != "toml") {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).expect("text");
            for (form, sources) in shared_forms(&text, &name) {
                found.push(format!("{name} {form} {sources:?}"));
            }
        }
    }
    found.sort();
    assert_eq!(
        found,
        [
            "board-plain.toml rows [2, 3]",
            "board-swimlanes.toml rows [2, 3, 4]",
            "board-wip.toml rows [1, 2, 3]",
            "board.toml rows [2, 3]",
            "list.toml rows [1, 2]",
        ]
    );
}
