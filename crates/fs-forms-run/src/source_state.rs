//! "Empty" is never shown when the truth is "the source is not there". A block with a source whose module is missing, failed or not
//! readable ([`Records::source_problems`], [`Records::unavailable`]) is not drawn with nothing in it: a `partial-notice` stands in its
//! place and says why. Rows that are still there stay drawn UNDER the notice, and so does a block the contract keeps when it is empty
//! (`empty = "keep"`: a time grid). A source that cannot be read is also never "empty" for the place `empty-state`. Asked at every
//! drawing, so a module that connects again is drawn again, in the component that was kept.
//!
//! A source that fills `mark` is bound only to a block that draws it ([`crate::form_check::unmarked`]), asked at every drawing too,
//! since a module may connect after the window opened.
//!
//! This is the ONE place for every block: no block is named here, only "does the contract give it a form" (it draws records).
//!
//! Pattern: Specification ([`why`]: what is wrong with a source) with a Decorator over one part (the notice in front of, or instead
//! of, the block). A region asks for all its parts ([`shown`]), a frame asks for each child it draws ([`told`]).

use fs_components_words::Locale;

use crate::empty_page;
use crate::feed::Feed;
use crate::form_at::SourceId;
use crate::parts::{Part, line};
use crate::records::Records;
use crate::unfinished;
use crate::view::{ActionView, Coded};

/// The first line of the notice: nothing of the block is there.
const UNAVAILABLE: &str = "host-notice-part-unavailable";
/// The first line of the notice: the rows under it may not be all, or not the current ones.
const INCOMPLETE: &str = "host-notice-part-incomplete";

/// What is wrong with a source.
enum Why {
    /// The codes the records report for it.
    Codes(Vec<Coded>),
    /// The sentence of records that are not there as a whole.
    Sentence(String),
}

/// What is wrong with `source`; `None` = nothing. An unsaid source takes every problem (a notice too many, never one too few).
fn why(records: &dyn Records, source: SourceId) -> Option<Why> {
    let codes: Vec<Coded> = records
        .source_problems()
        .into_iter()
        .filter(|(n, _)| source == SourceId::UNSAID || *n == source.number())
        .map(|(_, code)| code)
        .collect();
    if codes.is_empty() {
        records.unavailable().map(Why::Sentence)
    } else {
        Some(Why::Codes(codes))
    }
}

/// The part itself, or what stands there for a block whose source has a problem.
pub(crate) fn told(
    part: Part,
    records: &dyn Records,
    (feeds, locale): (&[Feed], &Locale),
) -> Vec<Part> {
    let Part::Block {
        place,
        block,
        source,
        ..
    } = &part
    else {
        return vec![part];
    };
    if crate::blocks::forms_shown(block).is_empty() {
        return vec![part];
    }
    let fed = crate::lanes::fed(records, (block, *source), feeds);
    if let Some(code) = fed.and_then(|data| crate::form_check::unmarked(block, &data)) {
        return vec![Part::Locked {
            name: place.clone(),
            lines: vec![line(&crate::words::words(locale), &code)],
        }];
    }
    let read_from = crate::lanes::feed_of(feeds, block, *source)
        .map_or(*source, |f| SourceId::from_layout(f.source));
    let Some(why) = why(records, read_from) else {
        return vec![part];
    };
    let rows = !crate::lanes::placed_at(records, (block, *source), feeds)
        .input
        .rows
        .is_empty();
    let texts = crate::words::words(locale);
    let lead = Coded::new(if rows { INCOMPLETE } else { UNAVAILABLE });
    let mut said = vec![line(&texts, &lead)];
    match why {
        Why::Codes(codes) => said.extend(codes.iter().map(|c| line(&texts, c))),
        Why::Sentence(sentence) => said.push(sentence),
    }
    // one line: the notice counts its lines as parts, and this is ONE part
    let notice = Part::Locked {
        name: place.clone(),
        lines: vec![said.join(". ")],
    };
    if rows || crate::blocks::keeps_when_empty(block) {
        vec![notice, part]
    } else {
        vec![notice]
    }
}

/// The parts of a region as they are drawn now: the state of the data (`empty-state`), then the state of the sources.
pub(crate) fn shown(
    parts: &[Part],
    records: &dyn Records,
    (actions, feeds, locale): (&[ActionView], &[Feed], &Locale),
) -> Vec<Part> {
    // a source that cannot be read is not known to be empty
    empty_page::shown(parts, actions, &|source| {
        unfinished::has_rows(records, source) || why(records, source).is_some()
    })
    .into_iter()
    .flat_map(|part| told(part, records, (feeds, locale)))
    .collect()
}

#[cfg(test)]
mod tests;
