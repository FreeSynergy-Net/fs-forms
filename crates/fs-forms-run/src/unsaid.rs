//! What the window says when a question cannot be answered because nobody said which source: a form served by several sources is
//! locked for such an asker ([`FormData::at`]), and ONE notice per form names it and the sources, so a locked control is never a
//! riddle.
//!
//! Pattern: Specification (pure rules over the view and the forms offered) whose result is a list of codes.

use crate::form_at::SourceId;
use crate::form_data::FormData;
use crate::records::Records;
use crate::view::{Coded, View};

/// The code of the notice, with `form` and `sources`.
pub(crate) const AMBIGUOUS: &str = "host-notice-source-ambiguous";

/// Whether something of the view asks about the form `form` without saying the source: a placement that draws it, or a command (action,
/// menu line) that may run on any form. A view made from a description always says the source.
fn asked_unsaid(view: &View, form: &str) -> bool {
    let placed = view.pages.iter().flat_map(|p| &p.places).any(|p| {
        p.source == SourceId::UNSAID
            && crate::blocks::forms_of(&p.block)
                .iter()
                .any(|f| f.name() == form)
    });
    placed
        || view
            .actions
            .iter()
            .any(|a| a.open.is_none() && a.source == SourceId::UNSAID)
        || view
            .menu
            .iter()
            .any(|m| m.command.is_some() && m.source == SourceId::UNSAID)
}

/// One notice per form name that several sources serve and that is asked about without a source.
pub(crate) fn notices(view: &View, records: &dyn Records) -> Vec<Coded> {
    let offered = records.forms();
    let mut names: Vec<&str> = offered
        .iter()
        .map(|d| d.declared.form.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .filter_map(|name| {
            let sources = FormData::sources_of(&offered, name);
            (sources.len() > 1 && asked_unsaid(view, name)).then(|| {
                let list: Vec<String> = sources.iter().map(u32::to_string).collect();
                Coded::new(AMBIGUOUS)
                    .with("form", name)
                    .with("sources", list.join(", "))
            })
        })
        .collect()
}

/// Puts the notices into the window, each once.
pub(crate) fn show_notices(view: &mut View, records: &dyn Records) {
    for notice in notices(view, records) {
        if !view.notices.contains(&notice) {
            view.notices.push(notice);
        }
    }
}
