//! A host without sources, and a description without a source (moved out of `sources.rs`, unchanged).
//!
//! Pattern: none (tests).

use super::*;
use crate::words::words;

#[test]
fn a_host_without_sources_says_the_contract_is_unknown_and_shows_it_as_a_problem() {
    let texts = words(&fs_components_words::Locale::english());
    let view = View {
        sources: vec!["groups@>=0.1, <0.2".into()],
        ..View::default()
    };
    let c = crate::args::Config::default();
    let o = open(
        &c,
        &view,
        &Described::none(),
        &texts,
        Path::new("x"),
        &NoSources,
    );
    assert!(!o.connected);
    let code = o.notice.expect("a notice");
    assert_eq!(code.code, "host-notice-source-unknown");
    assert_eq!(
        code.params,
        vec![("contract".to_owned(), "groups".to_owned())]
    );
    assert!(o.records.unavailable().is_some());
}

#[test]
fn no_source_in_the_description_asks_for_nothing() {
    let texts = words(&fs_components_words::Locale::english());
    let c = crate::args::Config::default();
    let o = open(
        &c,
        &View::default(),
        &Described::none(),
        &texts,
        Path::new("x"),
        &NoSources,
    );
    assert!(o.notice.is_none() && !o.connected);
}
