//! Which source feeds a block: the one rule, asked by every reader of a description (the host, the test data).
//!
//! Pattern: Information expert (the description knows its numbered sources, so it answers; no reader repeats the rule).

use crate::doc::{ActionTarget, BindFrom, BlockDoc, LayoutDoc, MenuDoc, MenuKind, SourceDoc};

impl LayoutDoc {
    /// The source number `n` (counts from 1), or `None` for a number the description does not have.
    pub(crate) fn source(&self, n: u32) -> Option<&SourceDoc> {
        let i = usize::try_from(n).ok()?.checked_sub(1)?;
        self.sources.get(i).map(|s| &s.v)
    }

    /// Does the description ask before what the menu line `line` calls: an action that asks says it once, and it holds for that
    /// command of the same contract wherever else the description calls it. A line that calls no command asks nothing.
    #[must_use]
    pub fn asks_before(&self, line: &MenuDoc) -> bool {
        let (MenuKind::Command, Some((source, command))) = (&line.kind, &line.command) else {
            return false;
        };
        let contract = |n: u32| self.source(n).map(|s| s.range.as_str());
        self.actions.iter().any(|a| match &a.v.target {
            ActionTarget::Command {
                source: of,
                command: called,
            } => a.v.asks() && called == command && contract(*of) == contract(*source),
            ActionTarget::Workflow(_) | ActionTarget::Open { .. } => false,
        })
    }

    /// The source `block` reads: the one it names, else the first source (`0` = the description has no source at all).
    #[must_use]
    pub fn source_of(&self, block: &BlockDoc) -> u32 {
        block.source.unwrap_or(u32::from(!self.sources.is_empty()))
    }

    /// The data type of source `n` (counts from 1), or `None` for a number the description does not have.
    #[must_use]
    pub fn source_type(&self, n: u32) -> Option<&str> {
        self.source(n).map(|s| s.data_type.as_str())
    }

    /// The first grouping of `block` in the slot `slot` with a source of its own: (the source of the heads, the channel it groups by).
    /// A grouping of another slot says nothing about this one (`columns` and `lanes` both take heads).
    #[must_use]
    pub fn heads_of<'a>(&self, block: &'a BlockDoc, slot: &str) -> Option<(u32, &'a str)> {
        block
            .bindings
            .iter()
            .filter(|x| x.v.slot == slot)
            .find_map(|x| match (&x.v.from, x.v.source) {
                (BindFrom::Grouping(g), Some(h)) => Some((h, g.as_str())),
                _ => None,
            })
    }
}
