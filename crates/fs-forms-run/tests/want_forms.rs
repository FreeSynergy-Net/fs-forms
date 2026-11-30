//! What each source of the people frontends is read in: a module offers several forms of the type `Profile` (`rows`, `tiles`,
//! `single-record`) with different scopes (a list takes `all`, one record takes the id of a profile), so a source is read only in the
//! forms the blocks it feeds draw. Reading it in every form gave `form-source-unknown-scope` 404 (the record asked without an id, the
//! list asked with one).
//!
//! Pattern: example-based tests on the real descriptions of `forms/people`; the want of each source is checked, not only the view.
//! Mutant: `forms` left empty (no restriction) makes every frontend read every form.

use std::path::PathBuf;

use fs_forms_run::{FileLink, wants_of};

fn wants(frontend: &str) -> Vec<fs_forms_run::Want> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../forms/people");
    let layout = FileLink::new(dir, "en")
        .load("", frontend)
        .unwrap_or_else(|e| panic!("{frontend}: {e}"))
        .layout;
    wants_of(&layout)
}

#[test]
fn the_list_and_the_cards_read_the_set_the_record_reads_one_profile() {
    let list = wants("people-list");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].forms, ["rows"]);
    assert_eq!(list[0].scope, "", "`all` is no scope for the module");
    let cards = wants("people-cards");
    assert_eq!(cards[0].forms, ["tiles"]);
    assert_eq!(cards[0].scope, "");
    let one = wants("people-detail");
    assert_eq!(one[0].forms, ["single-record"]);
    assert!(
        one[0].scope.starts_with("urn:uuid:"),
        "one record is one profile: {}",
        one[0].scope
    );
}

#[test]
fn no_frontend_reads_the_one_record_without_an_id_or_the_set_with_one() {
    for id in [
        "people-list",
        "people-cards",
        "people-detail",
        "people-contacts",
    ] {
        for w in wants(id) {
            let one = w.forms.iter().any(|f| f == "single-record");
            assert_eq!(one, !w.scope.is_empty(), "{id}: {w:?}");
        }
    }
}
