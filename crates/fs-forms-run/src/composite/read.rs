//! What the composite merges from its parts: rows, problems of sources and words.
//!
//! Pattern: Composite (the aggregating operations), pure functions over the parts as they stand.

use std::sync::Arc;

use fs_components_words::{Args, Locale, Said, TextId, Words};

use super::Held;
use crate::form_data::FormData;
use crate::module_words::ModuleWords;
use crate::view::Coded;

/// The rows of all parts, in the order of the sources. Rows that say no source are the rows of every source of THEIR part (else they
/// would serve a source of another module); rows of a source the part does not serve are left out.
pub(super) fn forms(held: &[Held]) -> Vec<FormData> {
    let mut out = Vec::new();
    for h in held {
        for data in h.records.forms().iter() {
            for n in h.sources.iter().map(|s| s.number()) {
                if data.source == 0 || data.source == n {
                    let mut own = data.clone();
                    own.source = n;
                    out.push(own);
                }
            }
        }
    }
    out.sort_by_key(|d| d.source);
    out
}

/// The problems of all parts. A part never speaks about a source another part serves; a problem without a number is one of its first
/// source. A part that is unavailable as a whole, while others are not, makes each of its sources unreachable.
pub(super) fn problems(held: &[Held]) -> Vec<(u32, Coded)> {
    let served = |n: u32| {
        held.iter()
            .any(|h| h.sources.iter().any(|s| s.number() == n))
    };
    let mut out = Vec::new();
    for h in held {
        let own = |n: u32| h.sources.iter().any(|s| s.number() == n);
        let first = h.sources.first().map_or(0, |s| s.number());
        let said = h.records.source_problems();
        out.extend(
            said.into_iter()
                .map(|(n, c)| (if n == 0 { first } else { n }, c))
                .filter(|(n, _)| own(*n) || !served(*n)),
        );
        if h.records.unavailable().is_some() {
            for n in h.sources.iter().map(|s| s.number()) {
                if out.iter().all(|(m, _)| *m != n) {
                    out.push((n, Coded::new("host-notice-data-unreachable")));
                }
            }
        }
    }
    out.sort_by_key(|(n, _)| *n);
    out
}

/// The words of several modules: asked in the order of the parts, the first that has the id says it.
#[derive(Debug)]
struct Joined(Vec<Arc<dyn ModuleWords>>);

struct JoinedIn(Vec<Arc<dyn Words>>);

impl Words for JoinedIn {
    fn say(&self, id: &TextId, args: &Args) -> Said {
        self.0
            .iter()
            .map(|w| w.say(id, args))
            .find(Said::is_found)
            .unwrap_or_else(|| Said::missing(id))
    }
}

impl ModuleWords for Joined {
    fn in_locale(&self, locale: &Locale) -> Arc<dyn Words> {
        Arc::new(JoinedIn(
            self.0.iter().map(|m| m.in_locale(locale)).collect(),
        ))
    }
}

/// The words of the parts that bring any.
pub(super) fn words(held: &[Held]) -> Option<Arc<dyn ModuleWords>> {
    let brought: Vec<_> = held
        .iter()
        .filter_map(|h| h.records.module_words())
        .collect();
    (!brought.is_empty()).then(|| Arc::new(Joined(brought)) as Arc<dyn ModuleWords>)
}
