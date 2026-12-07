//! The check of the gestures an `[[action]]` binds, against the form of the block it is at (`--check`, the starter): the command of the
//! action must be one the module binds to a channel of the form (else the control stays locked: yellow `action-channel-mismatch`),
//! every argument of the slot must be a channel of the form (red `action-arg-unknown`), and a channel the command must have but the
//! slot does not carry comes from the record (yellow `action-arg-from-record`, so it is visible). A slot without arguments needs no
//! channel (a menu command the form has no channel for): there is nothing to match. The description names NO arguments; they are the
//! slot's (`Slot::args`, the contract).
//!
//! Pattern: Specification (pure rules over the view and the form catalog), reporting as `Finding`s like `form_check::report`.

use fs_forms_layout::CatalogRules;

use crate::form_at::{FormAt, SourceId};
use crate::form_check::Finding;
use crate::form_data::FormData;
use crate::records::Records;
use crate::view::{ActionView, Coded, View};

fn finding(code: &str, a: &ActionView, red: bool, extra: (&str, &str)) -> Finding {
    Finding {
        code: Coded::new(code)
            .with("trigger", a.trigger.clone())
            .with("command", a.command.clone())
            .with(extra.0, extra.1),
        red,
    }
}

/// The block of the place `elem` in the view and the source that feeds it.
fn block_at<'a>(view: &'a View, elem: &str) -> Option<(&'a str, SourceId)> {
    view.pages
        .iter()
        .flat_map(|p| &p.places)
        .find(|p| !p.elem.is_empty() && p.elem == elem)
        .map(|p| (p.block.as_str(), p.source))
}

/// The findings for the actions of `view` that bind a gesture with arguments. Records that offer no form of the block say nothing.
#[must_use]
pub fn action_report(view: &View, records: &dyn Records) -> Vec<Finding> {
    let rules = crate::blocks::Blocks::rules();
    let offered = records.forms();
    let mut out = Vec::new();
    // a question belongs to ONE action: the same command twice at one place and trigger, when it asks first or has parameters, is ambiguous
    for (n, a) in view.actions.iter().enumerate() {
        let twin = view.actions[..n]
            .iter()
            .any(|b| (&b.at, &b.trigger, &b.command) == (&a.at, &a.trigger, &a.command));
        if twin
            && (a.confirm
                || !records
                    .command_params(SourceId::UNSAID, &a.command)
                    .is_empty())
        {
            out.push(finding(
                "action-ask-ambiguous",
                a,
                true,
                ("at", a.at.as_deref().unwrap_or("")),
            ));
        }
    }
    for a in &view.actions {
        let Some((block, source)) = a.at.as_deref().and_then(|e| block_at(view, e)) else {
            continue;
        };
        let Some(args) = rules
            .command_args(block, &a.trigger)
            .filter(|x| !x.is_empty())
        else {
            continue;
        };
        let Some(data) = crate::blocks::forms_of(block)
            .iter()
            .find_map(|f| FormData::at(&offered, FormAt::new(source, f.name())))
        else {
            continue;
        };
        let form = &data.declared.form.name;
        let Some(channel) = records.channel_of(FormAt::new(source, form), &a.command) else {
            out.push(finding("action-channel-mismatch", a, false, ("form", form)));
            continue;
        };
        let Some(def) = crate::write::definition(data) else {
            continue;
        };
        for arg in args.iter().filter(|x| def.channel(x).is_none()) {
            out.push(finding("action-arg-unknown", a, true, ("arg", arg)));
        }
        // a gesture whose command declares NONE of its values could write nothing: red (the parameters are the module's); next to a
        // declared one, an undeclared value is bound for display (`write::declared` leaves it out or refuses the change)
        let params = records.command_params(a.source, &a.command);
        let declared = |arg: &str| {
            crate::write::field_of(data, arg).is_some_and(|f| params.iter().any(|p| p.name == f))
        };
        if !params.is_empty() && !args.iter().any(|arg| declared(arg)) {
            for arg in &args {
                if crate::write::field_of(data, arg).is_some() {
                    out.push(finding("slot-args-not-params", a, true, ("arg", arg)));
                }
            }
        }
        // a required parameter of the command no argument of the slot carries needs the dialog (yellow: said, nothing is locked)
        for p in params.iter().filter(|p| p.required) {
            let carried = args
                .iter()
                .any(|arg| crate::write::field_of(data, arg) == Some(p.name.as_str()));
            if !carried {
                out.push(finding(
                    "slot-params-not-args",
                    a,
                    false,
                    ("param", &p.name),
                ));
            }
        }
        let writes = def.channel(&channel).and_then(|c| c.writes.as_ref());
        for w in writes.into_iter().flatten().filter(|w| w.required) {
            if !args.contains(&w.channel) {
                out.push(finding(
                    "action-arg-from-record",
                    a,
                    false,
                    ("channel", &w.channel),
                ));
            }
        }
    }
    out
}
