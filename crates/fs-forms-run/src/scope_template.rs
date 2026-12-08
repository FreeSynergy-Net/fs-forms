//! The scope template of a `[[source]]`: a scope text may carry ONE of the host words, `{selected-list}` (`lanes:column:{selected-list}`:
//! the IRI the reader chose in the `select` of the page, [`crate::Want::scoped`]) or `{opened}` (the id the window was opened with,
//! [`crate::Want::opened_with`]). Any other `{word}`, and both host words in one text, is a slip of
//! the description and is said as `host-notice-scope-word-unknown`, never ignored.
//!
//! Pattern: Adapter – over `fs_module::ParamSource` (Interpreter of the template, RFC 6570 level 1, the one reader of the grammar `{name}`);
//! this file only says which words the host knows and which text is a slip.

use fs_forms_layout::Layout;
use fs_module::ParamSource;

use crate::feed::{OPENED, SELECTED_LIST};
use crate::view::Coded;

/// The words of the host a scope template may carry (written in braces in the text).
const WORDS: [&str; 2] = [SELECTED_LIST, OPENED];

/// The text has a `{` or `}` at all (so it is a template or a slip, no plain word of the module).
pub(crate) fn has_braces(text: &str) -> bool {
    text.contains('{') || text.contains('}')
}

/// The template as the one reader of the grammar takes it (the form is of no use here).
fn parsed(text: &str) -> ParamSource {
    ParamSource::new("scope", text)
}

/// The first `{word}` that is not a host word (or is a second, different one), or the whole text when the template is broken (an open
/// `{`, a lone `}`); `None` = the text is a good template of one host word (or has no braces).
fn slip(text: &str) -> Option<String> {
    if !has_braces(text) {
        return None;
    }
    let p = parsed(text);
    if !p.is_valid() {
        return Some(text.to_owned());
    }
    let vars = p.vars();
    let first = vars.first().copied();
    vars.into_iter()
        .find(|v| !WORDS.contains(v) || Some(*v) != first)
        .map(|v| format!("{{{v}}}"))
}

/// A good template of the host word `word`: nothing unknown, nothing broken.
pub(crate) fn is_of(text: &str, word: &str) -> bool {
    has_braces(text) && slip(text).is_none() && parsed(text).vars().contains(&word)
}

/// The template with `value` in place of the host word `word` (`""` for another word or a broken text: nothing is read).
pub(crate) fn fill(template: &str, word: &str, value: &str) -> String {
    parsed(template)
        .expand(|n| (n == word).then_some(value))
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
