//! What a line of the program menu does: the lines come from the description (`View::menu`, all `Coming` as the description only names
//! them); this file makes them honest at the time the menu is made. A command line is `Enabled` only when the records say the person may
//! run it (the `may` of the page, [`Records::can_command`]) AND a click has something to do (the dialog of the command, or the one line
//! that names a record, the same as the button of the empty state); a line that works on a selection (`on = "selected"`) is open only while the
//! page in front has a choice in the scope its command binds (the board of `board.rename`), the click then runs with that record, and it
//! is locked again when the choice is cleared (the window sets the lines again at every change of a choice, `window`);
//! a view line is a view the window can show (a radio line; a click shows it, `window_views`). A line that only waits for a choice the page offers says that
//! ([`missing`]); everything else stays `Coming`, with its tooltip. A click on an enabled line opens
//! that dialog; the gate carries the answer out like every other gesture.
//!
//! Assumption (one, on purpose): the record a line of a selection works on is the choice in the scope of the FIRST `context` parameter of its
//! command, else (the command declares none) in the scope of the source the entry calls (`chosen_record`), so two things are tied here:
//! the scope the command belongs to and the record it works on. The safety net is
//! the check of the module per line: `Records::can_command` with a record only lets a record that is a row of a form whose `may` names the
//! command, so a record of another kind is never offered.
//!
//! Pattern: Command over Specification (the facts decide `Enabled`, the same facts build the command that a click runs; one function
//! answers both, so a line can never be open without an action behind it).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::overlays::Overlays;
use fs_components_mf2::Mf2Texts;
use fs_components_words::{Args, TextId, Words};

use crate::create_ask::{Question, needs_of};
use crate::draw::Ctx;
use crate::form_at::{FormAt, SourceId};
use crate::records::Records;
use crate::view::{ActionView, MenuItem, MenuState, View};
use crate::write_gate::WriteGate;

/// The place the gate of a menu line stands at: the one action it carries is bound here (no place of a page).
const PLACE: &str = "menu";

/// What a click needs: the records, the overlays of the window and the words of the gate.
#[derive(Clone)]
pub(crate) struct Click {
    pub ctx: Arc<Ctx>,
    /// Where the dialog opens: the overlays of the window (a double in tests).
    pub overlays: Arc<dyn Overlays>,
    /// What the reader chose, asked by the dialogs of the lines: the scope of the page the click stands on (a page: its own; the menu
    /// bar of the window: the scope of the page that is shown NOW, [`crate::page_scope::ActiveScope`]).
    pub scope: crate::made::Scope,
}

impl Click {
    pub(crate) fn of(ctx: &Ctx) -> Self {
        Self::over(ctx, ctx.scope.clone())
    }

    /// A click that asks `scope` (the menu bar of a window, whose pages each have their own).
    pub(crate) fn over(ctx: &Ctx, scope: crate::made::Scope) -> Self {
        Self {
            ctx: Arc::new(ctx.clone()),
            overlays: ctx.overlays.clone(),
            scope,
        }
    }
}

/// The form of the source `source` whose page may run `command` without a record (create), or on `record`, if any: the FIRST such form
/// that source serves.
fn form_for(
    records: &dyn Records,
    source: SourceId,
    command: &str,
    record: Option<&str>,
) -> Option<String> {
    records
        .forms()
        .iter()
        .map(|d| d.declared.form.name.clone())
        .find(|f| records.can_command(FormAt::new(source, f), command, record))
}

/// The record a line of a selection works on: the one chosen in the scope its command binds (`context` of its parameter, as
/// `task.create` takes the board); a command that binds none (`board.rename` takes only a name) falls back to the scope of the SOURCE
/// the entry calls (`item.source_scope`). `None` = nothing chosen yet (or no scope at all), so the line cannot run.
fn chosen_record(click: &Click, item: &MenuItem) -> Option<String> {
    click
        .ctx
        .selections
        .line(item)?
        .chosen(&*click.ctx.records, &*click.scope)
}

/// What a locked line waits for: a choice that a select of this page offers and that is not made yet.
pub(crate) struct Missing {
    /// The word of that select (its option `what`, in the reader's language); `None` = the description gives none.
    pub what: Option<String>,
}

impl Missing {
    /// The one sentence of a line that waits for this choice.
    pub(crate) fn sentence(&self, texts: &Mf2Texts) -> String {
        match &self.what {
            Some(what) => texts
                .say(
                    &TextId::new("host-menu-needs-choice"),
                    &Args::new().text("what", what.as_str()),
                )
                .text()
                .to_owned(),
            None => texts.plain("host-reason-context-unbound"),
        }
    }
}

/// Is `item` locked only because nothing is chosen? The scope is the one its command binds (`context`), for a line of a selection else
/// the scope of its source. `None` when a choice is there or nothing on the pages offers one (then the reader can do nothing about it).
pub(crate) fn missing(view: &View, click: &Click, item: &MenuItem) -> Option<Missing> {
    let command = item.command.as_deref()?;
    let scope = needs_of(&click.ctx, item.source, command)
        .or_else(|| item.source_scope.clone().filter(|_| item.needs_record))?;
    // a choice its source no longer has is no choice (`Selection::chosen`)
    let made = if item.needs_record {
        chosen_record(click, item).is_some()
    } else {
        click.scope.chosen(&scope).is_some()
    };
    if made {
        return None;
    }
    let offering = view
        .pages
        .iter()
        .flat_map(|p| &p.places)
        .find(|p| p.info.option("scope") == Some(scope.as_str()))?;
    Some(Missing {
        what: offering.info.option("what").map(str::to_owned),
    })
}

/// The dialog a click on `item` opens; `None` = nothing can be asked or run, so the line is not open.
fn question(click: &Click, item: &MenuItem) -> Option<Question> {
    let command = item.command.as_deref()?;
    // a command of the page (create) has no record; a line of a selection runs on the record chosen now
    let record = if item.needs_record {
        Some(chosen_record(click, item)?)
    } else {
        None
    };
    let ctx = &click.ctx;
    let form = form_for(&*ctx.records, item.source, command, record.as_deref())?;
    let action = ActionView {
        source: item.source,
        trigger: "activate".to_owned(),
        at: Some(PLACE.to_owned()),
        command: command.to_owned(),
        open: None,
        confirm: item.confirm,
        label: item.label.clone(),
        hint: item.label.clone(),
    };
    let gate = Arc::new(WriteGate {
        records: Arc::clone(&ctx.records),
        actions: Arc::new(vec![action.clone()]),
        form: form.clone(),
        source: item.source,
        block: "empty-state".to_owned(),
        place: PLACE.to_owned(),
        after: ctx.after_write.clone(),
        say: Arc::clone(&ctx.say),
    });
    // the same question the button of the empty state asks (`create_ask`), so both ways follow the contract together
    gate.may_fire(Gesture::new("activate"), record.as_deref())
        .ok()?;
    let declared = matches!(gate.ask_of(Gesture::new("activate"), record.as_deref()), Ok(Some(a)) if !a.items.is_empty() || a.confirm.is_some());
    let field = ctx
        .records
        .naming_field(FormAt::unsaid(&form))
        .unwrap_or_default();
    (declared || !field.is_empty()).then(|| Question {
        overlays: Arc::clone(&click.overlays),
        gate,
        action,
        field,
        origin: PLACE.to_owned(),
        scope: Arc::clone(&click.scope),
        record,
        selection: ctx.selections.line(item),
    })
}

/// The lines of the program menu as they are NOW: `Coming` becomes `Enabled` where a click has something to do. `click` = `None`
/// when this window has nothing that could carry a click out (no lines are opened then).
pub(crate) fn resolved(view: &View, click: Option<&Click>) -> Vec<MenuItem> {
    // the views this description really draws: the `view=` of its placements; a view line of any other name stays `Coming`
    let drawn: Vec<&str> = view
        .pages
        .iter()
        .flat_map(|p| &p.places)
        .filter_map(|pl| pl.info.view.as_deref())
        .collect();
    let window = crate::window_views::WindowViews::of(view);
    view.menu
        .iter()
        .map(|i| {
            let mut i = i.clone();
            // a view line needs no click, but is on only when this description draws that view (`menus`: on, nothing to switch)
            let opens = if i.command.is_none() {
                if window.any() {
                    window.offers(&i.id)
                } else {
                    drawn.contains(&i.id.as_str())
                }
            } else {
                click.is_some_and(|c| question(c, &i).is_some())
            };
            if i.state == MenuState::Coming && opens {
                i.state = MenuState::Enabled;
            }
            i
        })
        .collect()
}

/// A click on the line `id`: opens its dialog, or shows its view. `false` = no open line of the program menu has this id (the
/// caller goes on).
pub(crate) fn run(items: &[MenuItem], click: &Click, id: &str) -> bool {
    let Some(item) = items.iter().find(|i| i.id == id) else {
        return false;
    };
    if item.command.is_none() {
        return item.is_view() && click.ctx.views.show(id);
    }
    // only a line that is open runs; Hidden and Coming open nothing (a line of a selection runs while a record is chosen)
    if let Some(q) = question(click, item).filter(|_| item.state != MenuState::Hidden) {
        q.open();
    }
    true
}

#[cfg(test)]
mod click_tests;
#[cfg(test)]
mod delete_ask_tests;
#[cfg(test)]
mod manager_prefill_tests;
#[cfg(test)]
mod manager_tests;
#[cfg(test)]
mod missing_tests;
#[cfg(test)]
mod selected_source_tests;
#[cfg(test)]
mod selected_tests;
#[cfg(test)]
mod stale_choice_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod window_tests;
