//! The heads of a table are the words of the description, not of the host: `channel-label` of the description beats the default of the host
//! ("Person"), `field-<name>` names a column, and a head nobody says stays the name.
//!
//! Pattern: Characterization test of `kanban_words` (the chain of the words of a window).

use fs_components_words::Locale;

use super::kanban_words;
use crate::words::words;

fn heads(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[test]
fn the_host_default_of_the_first_head_is_there_without_a_description_word() {
    let locale = Locale::english();
    let said = kanban_words(&words(&locale), &locale, &[]);
    assert_eq!(
        said.get("channel.label").map(String::as_str),
        Some("Person")
    );
    assert_eq!(said.get("field.columns"), None);
}

#[test]
fn a_word_of_the_description_beats_the_host_default_and_adds_the_columns() {
    let locale = Locale::english();
    let given = heads(&[
        ("channel.label", "Name"),
        ("field.columns", "Created"),
        ("field.state", "State"),
    ]);
    let said = kanban_words(&words(&locale), &locale, &given);
    assert_eq!(said.get("channel.label").map(String::as_str), Some("Name"));
    assert_eq!(
        said.get("field.columns").map(String::as_str),
        Some("Created")
    );
    assert_eq!(said.get("field.state").map(String::as_str), Some("State"));
    // the host's other defaults stay
    assert_eq!(said.get("channel.role").map(String::as_str), Some("Role"));
}

#[test]
fn the_window_answers_the_heads_of_its_view_through_the_context() {
    use std::sync::Arc;

    use crate::after_write::AfterWrite;
    use crate::clock::SystemClock;
    use crate::records::NoRecords;
    use crate::view::View;

    let locale = Locale::english();
    let ctx = |view: &View| {
        super::ctx_of(
            &words(&locale),
            &locale,
            view,
            Arc::new(NoRecords),
            Arc::new(crate::style::StyleCell::default()),
            (
                AfterWrite::default(),
                Arc::new(SystemClock),
                Arc::new(fs_components_mf2::NoDates),
            ),
        )
    };
    let view = View {
        heads: heads(&[("channel.label", "Name"), ("field.columns", "Created")]),
        ..View::default()
    };
    let said = ctx(&view).say;
    assert_eq!(said.say("channel.label"), "Name");
    assert_eq!(said.say("field.columns"), "Created");
    // without the words of the view the host default and the bare key
    let bare = ctx(&View::default()).say;
    assert_eq!(bare.say("channel.label"), "Person");
    assert_eq!(bare.say("field.columns"), "field.columns");
}
