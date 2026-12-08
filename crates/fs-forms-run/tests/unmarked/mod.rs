//! The contacts description with the sample in the form the module `person` answers today (`rows@1.0.0`, no `mark`). Its block
//! `contact-row` draws no mark, so a source that fills the channel is refused there (`mark-not-drawn`, tested in `source_state`);
//! the tests of typing and of the dialog need the list drawn.
//!
//! Pattern: none (test fixture).

/// The text of `description` with its sample pinned to the form without a mark.
pub fn contacts(description: &str) -> String {
    description.replace("rows@^1.0.0", "rows@=1.0.0")
}
