//! The scope template of a `[[source]]`: a scope text may carry the host word `{selected-list}` (`lanes:column:{selected-list}`); the
//! host puts the IRI the reader chose in the `select` of the page in its place ([`crate::Want::scoped`]). Any other `{word}` is a slip of
//! the description and is said as `host-notice-scope-word-unknown`, never ignored.
//!
//! Pattern: Template Method (the fixed text, one substitution point filled at read time).

use fs_forms_layout::Layout;

use crate::view::Coded;

/// The one word of the host a scope template may carry.
const WORD: &str = "{selected-list}";

/// The text has a `{` or `}` at all (so it is a template or a slip, no plain word of the module).
pub(crate) fn has_braces(text: &str) -> bool {
    text.contains('{') || text.contains('}')
}

/// The first `{...}` that is not [`WORD`] (or a lone brace), as written.
fn unknown_word(text: &str) -> Option<String> {
    let rest = text.replace(WORD, "");
    let open = rest.find(['{', '}'])?;
    let end = rest[open..].find('}').map_or(rest.len(), |e| open + e + 1);
    Some(rest[open..end].to_owned())
}

/// A template with the host word and nothing unknown.
pub(crate) fn is_valid(text: &str) -> bool {
    text.contains(WORD) && unknown_word(text).is_none()
}

/// The template with the chosen IRI in place of the host word.
pub(crate) fn fill(template: &str, iri: &str) -> String {
    template.replace(WORD, iri)
}

/// One notice per source whose scope has an unknown word in braces.
pub(crate) fn notices(layout: &Layout) -> Vec<Coded> {
    layout
        .doc()
        .sources
        .iter()
        .zip(1u32..)
        .filter_map(|(s, n)| {
            let word = unknown_word(s.v.scope.as_ref()?.text())?;
            Some(
                Coded::new("host-notice-scope-word-unknown")
                    .with("source", n.to_string())
                    .with("word", word),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
