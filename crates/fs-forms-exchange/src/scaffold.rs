//! The one fact the host needs from a blueprint (`scaffold.toml`): where the forms description of the frontend lies
//! (`[frontend] layout = "forms/board.toml"`, or a list `[[frontend]]` with `standard` and `layout` per frontend). Nothing else of
//! the blueprint is read here.
//!
//! Pattern: Adapter (file to one value).

use fs_forms_layout::{Coded, LayoutCode};
use toml_edit::Item;

use crate::tree::line_at;

/// The relative path the blueprint names for the frontend, if it names one. A table `[frontend]` names ONE layout; a list
/// `[[frontend]]` names one per `standard` (the id of the frontend): `frontend` picks the entry, an empty `frontend` takes the first
/// entry that names a layout (the standard of the program).
///
/// # Errors
/// `import-invalid{file=scaffold.toml, line, cause=toml}` when the text is not TOML; `cause=type` when `layout` is not a text.
pub fn scaffold_layout(text: &str, frontend: &str) -> Result<Option<String>, Coded<LayoutCode>> {
    let bad = |line: u32, cause: &str| {
        Coded::new(LayoutCode::ImportInvalid)
            .with("file", "scaffold.toml")
            .with("line", line)
            .with("cause", cause)
    };
    let doc = toml_edit::ImDocument::parse(text)
        .map_err(|e| bad(e.span().map_or(0, |s| line_at(text, s.start)), "toml"))?;
    // every entry: its `standard` (a table has none) and its `layout`
    let entries: Vec<(Option<&str>, Option<&Item>)> = match doc.get("frontend") {
        None => Vec::new(),
        Some(item) => match item.as_array_of_tables() {
            Some(list) => list
                .iter()
                .map(|t| (t.get("standard").and_then(Item::as_str), t.get("layout")))
                .collect(),
            None => vec![(None, item.get("layout"))],
        },
    };
    let picked = entries
        .into_iter()
        .filter(|(standard, _)| frontend.is_empty() || standard.is_none_or(|s| s == frontend))
        .find_map(|(_, layout)| layout);
    picked
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| bad(0, "type"))
        })
        .transpose()
}
