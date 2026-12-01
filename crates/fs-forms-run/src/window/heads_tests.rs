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
