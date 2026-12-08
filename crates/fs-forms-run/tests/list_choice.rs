//! `selected-list` and the menu lines of a selection follow a list that reports its choice, as they follow a `select`
//! (`fixtures/choice/list-detail.toml`: a list, the chosen record beside it, change and delete in the Edit menu).
//!
//! Pattern: Specification (small pure checks over the read description).

use std::path::Path;

use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Layout, Limits, OpenCatalog};
use fs_forms_run::{view_of, wants_of};

const TEXT: &str = include_str!("fixtures/choice/list-detail.toml");
const LIST: &str = "block = \"grid\"";

fn layout(text: &str) -> Layout {
    read_layout(&mut text.as_bytes(), Path::new("list.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks")
}

fn with_list(list: &str) -> Layout {
    layout(&TEXT.replace(LIST, &format!("block = \"{list}\"")))
}

#[test]
fn the_detail_reads_the_record_chosen_in_the_list() {
    for list in ["grid", "table", "tree", "tile-grid", "lightbox"] {
        let detail = wants_of(&with_list(list)).remove(1);
        assert_eq!(detail.follows.as_deref(), Some("all"), "{list}");
        let page = MemoryScope::default();
        assert!(detail.scoped(&page).reads_nothing(), "nothing chosen yet");
        page.choose("all", Some("urn:x"));
        assert_eq!(detail.scoped(&page).scope, "urn:x", "{list}");
    }
}

#[test]
fn change_and_delete_work_on_the_record_chosen_in_the_list() {
    for list in ["grid", "table", "tree", "tile-grid", "lightbox"] {
        let view = view_of(&with_list(list), "en");
        let of_selection: Vec<Option<&str>> = view
            .menu
            .iter()
            .filter(|i| i.needs_record)
            .map(|i| i.source_scope.as_deref())
            .collect();
        assert_eq!(of_selection, [Some("all"), Some("all")], "{list}");
    }
}

#[test]
fn a_list_with_a_scope_of_its_own_is_followed_under_that_name() {
    let named = TEXT.replace(LIST, &format!("{LIST}\nset = {{ scope = \"people\" }}"));
    let layout = layout(&named);
    assert_eq!(wants_of(&layout)[1].follows.as_deref(), Some("people"));
}

#[test]
fn a_select_is_asked_before_a_list_that_stands_earlier() {
    let both = format!(
        "{TEXT}\n[[page.place]]\nelem = \"block:records/pick\"\nat = \"pick\"\nblock = \"select\"\nsource = 1\nset = {{ scope = \"boards\" }}\n"
    );
    assert_eq!(
        wants_of(&layout(&both))[1].follows.as_deref(),
        Some("boards")
    );
}

#[test]
fn a_source_never_follows_the_list_that_shows_it() {
    let own = TEXT
        .replace("source = 2\n", "source = 1\n")
        .replace("scope = \"all\"", "scope = \"selected-list\"");
    assert_eq!(wants_of(&layout(&own))[0].follows, None);
}
