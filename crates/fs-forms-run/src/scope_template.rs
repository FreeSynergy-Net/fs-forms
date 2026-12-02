//! The scope template of a `[[source]]`: a scope text may carry the host word `{selected-list}` (`lanes:column:{selected-list}`); the
//! host puts the IRI the reader chose in the `select` of the page in its place ([`crate::Want::scoped`]). Any other `{word}` is a slip of
//! the description and is said as `host-notice-scope-word-unknown`, never ignored.
//!
//! Pattern: Adapter – over `fs_module::ParamSource` (Interpreter of the template, RFC 6570 level 1, the one reader of the grammar `{name}`);
//! this file only says which word the host knows and which text is a slip.

use fs_forms_layout::Layout;
use fs_module::ParamSource;

use crate::view::Coded;

/// The one word of the host a scope template may carry (written `{selected-list}` in the text).
const WORD: &str = "selected-list";

/// The text has a `{` or `}` at all (so it is a template or a slip, no plain word of the module).
pub(crate) fn has_braces(text: &str) -> bool {
    text.contains('{') || text.contains('}')
}

/// The template as the one reader of the grammar takes it (the form is of no use here).
fn parsed(text: &str) -> ParamSource {
    ParamSource::new("scope", text)
}

/// The first `{word}` that is not the host word, or the whole text when the template is broken (an open `{`, a lone `}`); `None` = the
/// text is a good template of the host word (or has no braces).
fn slip(text: &str) -> Option<String> {
    if !has_braces(text) {
        return None;
    }
    let p = parsed(text);
    if !p.is_valid() {
        return Some(text.to_owned());
    }
    p.vars()
        .into_iter()
        .find(|v| *v != WORD)
        .map(|v| format!("{{{v}}}"))
}

/// A template with the host word and nothing unknown.
pub(crate) fn is_valid(text: &str) -> bool {
    has_braces(text) && slip(text).is_none()
}

/// The template with the chosen IRI in place of the host word (`""` for an empty IRI: nothing chosen, nothing read).
pub(crate) fn fill(template: &str, iri: &str) -> String {
    parsed(template)
        .expand(|n| (n == WORD).then_some(iri))
        .unwrap_or_default()
}

/// One notice per source whose scope has an unknown word in braces.
pub(crate) fn notices(layout: &Layout) -> Vec<Coded> {
    layout
        .doc()
        .sources
        .iter()
        .zip(1u32..)
        .filter_map(|(s, n)| {
            let word = slip(s.v.scope.as_ref()?.text())?;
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
