//! The commands that work on a selection, and the place of a page that offers one without a record of its own (a `toolbar`): the
//! description says "of a selection" ONCE, at its menu line (`on = "selected"`); the menu bar and such a place read the same
//! [`Selection`]. [`SelectionWrite`] gives the chosen record to a record-less gesture of such a command; while nothing is chosen the
//! line is locked and nothing is sent. A gesture that names a record stays about that record.
//!
//! Pattern: Value Object ([`Selection`], [`Selections`]) with a Decorator (`SelectionWrite` over `FormWrite`).

use std::sync::Arc;

use fs_components_core::ask::CommandAsk;
use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_core::menu::MenuLine;
use fs_components_core::page_scope::PageScope;

use crate::SourceId;
use crate::records::Records;
use crate::view::MenuItem;

/// One command of a selection: where its record is chosen.
#[derive(Clone, Debug)]
pub(crate) struct Selection {
    command: String,
    source: SourceId,
    source_scope: Option<String>,
}

impl Selection {
    /// The selection of a menu line; `None` for a line that is no command of a selection.
    pub(crate) fn of(item: &MenuItem) -> Option<Self> {
        Some(Self {
            command: item.command.clone().filter(|_| item.needs_record)?,
            source: item.source,
            source_scope: item.source_scope.clone(),
        })
    }

    /// The record chosen now: in the scope the command binds (`context` of a parameter), else in the scope of the source of the line.
    pub(crate) fn chosen(&self, records: &dyn Records, scope: &dyn PageScope) -> Option<String> {
        let name = records
            .command_decl(self.source, &self.command)
            .and_then(|d| d.params.iter().find_map(crate::command_params::context_of))
            .or_else(|| self.source_scope.clone())?;
        scope.chosen(&name)
    }
}

/// The commands of a selection of one description.
#[derive(Clone, Debug, Default)]
pub(crate) struct Selections(Vec<Selection>);

impl Selections {
    pub(crate) fn of(menu: &[MenuItem]) -> Self {
        Self(menu.iter().filter_map(Selection::of).collect())
    }

    fn find(&self, command: &str) -> Option<&Selection> {
        self.0.iter().find(|s| s.command == command)
    }
}

/// The write port of a place, with the chosen record for the commands of a selection.
pub(crate) struct SelectionWrite {
    pub inner: Arc<dyn FormWrite>,
    pub selections: Arc<Selections>,
    pub records: Arc<dyn Records>,
    pub scope: Arc<dyn PageScope>,
}

impl SelectionWrite {
    /// The record the gesture is about: the one it names; for a command of a selection else the chosen one, and a refusal while
    /// there is none; any other command has no record.
    fn about(
        &self,
        entry: Option<&str>,
        record: Option<&str>,
    ) -> Result<Option<String>, WriteRefused> {
        if let Some(record) = record {
            return Ok(Some(record.to_owned()));
        }
        match entry.and_then(|e| self.selections.find(e)) {
            Some(selection) => selection
                .chosen(&*self.records, &*self.scope)
                .map(Some)
                .ok_or_else(|| WriteRefused::new("context-unbound")),
            None => Ok(None),
        }
    }
}

impl FormWrite for SelectionWrite {
    fn can(&self, channel: &str, record: Option<&str>) -> bool {
        self.inner.can(channel, record)
    }

    fn send(
        &self,
        channel: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.inner.send(channel, record, args)
    }

    fn may_fire(&self, gesture: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        let about = self.about(gesture.entry, record)?;
        self.inner.may_fire(gesture, about.as_deref())
    }

    fn menu_entries(&self, record: Option<&str>) -> Vec<String> {
        self.inner.menu_entries(record)
    }

    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        let lines = self.inner.menu_lines(record);
        if record.is_some() {
            return lines;
        }
        lines
            .into_iter()
            .map(|line| match self.about(Some(&line.entry), None) {
                // the line as the chosen record has it (its lock, what it asks)
                Ok(Some(chosen)) => self
                    .inner
                    .menu_lines(Some(&chosen))
                    .into_iter()
                    .find(|l| l.entry == line.entry)
                    .unwrap_or(line),
                Ok(None) => line,
                Err(why) => line.locked(why),
            })
            .collect()
    }

    fn ask_of(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        let about = self.about(gesture.entry, record)?;
        self.inner.ask_of(gesture, about.as_deref())
    }

    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let about = self.about(gesture.entry, record)?;
        self.inner.fire(gesture, about.as_deref(), args)
    }
}
