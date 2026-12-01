//! What a line of the program menu does: the lines come from the description (`View::menu`, all `Coming` as the description only names
//! them); this file makes them honest at the time the menu is made. A command line is `Enabled` only when the records say the person may
//! run it (the `may` of the page, [`Records::can_command`]) AND a click has something to do (the dialog of the command, or the one line
//! that names a record, the same as the button of the empty state); a line that works on a selection has none in a menu of the program;
//! a view line is the view this description draws (on; see `menus`). Everything else stays `Coming`, with its tooltip. A click on an enabled line opens
//! that dialog; the gate carries the answer out like every other gesture.
//!
//! Pattern: Command over Specification (the facts decide `Enabled`, the same facts build the command that a click runs; one function
//! answers both, so a line can never be open without an action behind it).

use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_core::overlays::Overlays;
use fs_components_core::page_scope::PageScope;

use crate::create_ask::Question;
use crate::draw::Ctx;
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
    pub scope: Arc<dyn PageScope>,
}

impl Click {
    pub(crate) fn of(ctx: &Ctx) -> Self {
        Self::over(ctx, ctx.scope.clone())
    }

    /// A click that asks `scope` (the menu bar of a window, whose pages each have their own).
    pub(crate) fn over(ctx: &Ctx, scope: Arc<dyn PageScope>) -> Self {
        Self {
            ctx: Arc::new(ctx.clone()),
            overlays: ctx.overlays.clone(),
            scope,
        }
    }
}

/// The form whose page may run `command` without a record (create), if any: the FIRST such form of the program (a program with several
/// forms and the same command is ambiguous until the line knows the page it stands on).
fn form_for(records: &dyn Records, command: &str) -> Option<String> {
    records
        .forms()
        .iter()
        .map(|d| d.declared.form.name.clone())
        .find(|f| records.can_command(f, command, None))
}

/// The dialog a click on `item` opens; `None` = nothing can be asked or run, so the line is not open.
fn question(click: &Click, item: &MenuItem) -> Option<Question> {
    let command = item.command.as_deref().filter(|_| !item.needs_record)?;
    let ctx = &click.ctx;
    let form = form_for(&*ctx.records, command)?;
    let action = ActionView {
        trigger: "activate".to_owned(),
        at: Some(PLACE.to_owned()),
        command: command.to_owned(),
        open: None,
        confirm: false,
        label: item.label.clone(),
        hint: item.label.clone(),
    };
    let gate = Arc::new(WriteGate {
        records: Arc::clone(&ctx.records),
        actions: Arc::new(vec![action.clone()]),
        form: form.clone(),
        block: "empty-state".to_owned(),
        place: PLACE.to_owned(),
        after: ctx.after_write.clone(),
        say: Arc::clone(&ctx.say),
    });
    // the same question the button of the empty state asks (`create_ask`), so both ways follow the contract together
    gate.may_fire(Gesture::new("activate"), None).ok()?;
    let declared =
        matches!(gate.ask_of(Gesture::new("activate"), None), Ok(Some(a)) if !a.items.is_empty());
    let field = ctx.records.naming_field(&form).unwrap_or_default();
    (declared || !field.is_empty()).then(|| Question {
        overlays: Arc::clone(&click.overlays),
        gate,
        action,
        field,
        origin: PLACE.to_owned(),
        scope: Arc::clone(&click.scope),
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
    view.menu
        .iter()
        .map(|i| {
            let mut i = i.clone();
            // a view line needs no click, but is on only when this description draws that view (`menus`: on, nothing to switch)
            let opens = if i.command.is_none() {
                drawn.contains(&i.id.as_str())
            } else {
                click.is_some_and(|c| question(c, &i).is_some())
            };
            if i.state == MenuState::Coming && !i.needs_record && opens {
                i.state = MenuState::Enabled;
            }
            i
        })
        .collect()
}

/// A click on the line `id`: opens its dialog. `false` = no open line of the program menu has this id (the caller goes on).
pub(crate) fn run(items: &[MenuItem], click: &Click, id: &str) -> bool {
    let Some(item) = items.iter().find(|i| i.id == id && i.command.is_some()) else {
        return false;
    };
    // only a line that is open runs; Hidden, Coming and a line of a selection open nothing
    if let Some(q) =
        question(click, item).filter(|_| item.state != MenuState::Hidden && !item.needs_record)
    {
        q.open();
    }
    true
}

#[cfg(test)]
mod click_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod window_tests;
