//! A command bound to a slot of a placement (`[[page.place.bind]] slot = "create" command = "board.create"`) is a gesture of that place,
//! like an `[[action]]` with `at` = the place and `trigger` = the slot: the select offers "New board" through its slot `create`, and
//! the description says it once, at the slot, not a second time as an action. The host reads the bindings it would otherwise not see
//! (it only read the `[[action]]`s) and makes the same [`ActionView`] of them; the gate and the dialog of the command then work as for
//! any other trigger (`ask_of`, `fire`).
//!
//! An `[[action]]` of the same place and trigger wins: a slot that has its own action (drop, menu, quick-add, activate) is never doubled,
//! so descriptions that say it twice do not change. The words are the messages under the key of the command (`board-create`), as for
//! an action.
//!
//! Pattern: Adapter (the binding of a slot in, the action view out), applied only where the description has no action yet.

use fs_forms_layout::{BindFrom, BlockDoc, ElemId, Layout, PlaceNode};

use crate::form_at::SourceId;
use crate::view::ActionView;
use crate::word_key::word_key;

/// One placed block with its element id.
fn blocks_of(layout: &Layout) -> Vec<(&ElemId, &BlockDoc)> {
    let mut out = Vec::new();
    for page in &layout.doc().pages {
        for b in &page.v.blocks {
            if let Some(e) = &b.elem {
                out.push((e, &b.v));
            }
        }
        for n in &page.v.places {
            if let (PlaceNode::Block(b), Some(e)) = (&n.v, &n.elem) {
                out.push((e, b));
            }
        }
    }
    out
}

/// The actions the bindings of the placed blocks make that no `[[action]]` of `existing` already makes (same place, same trigger).
/// `label` gives the words of a key (the message in the language of the reader).
pub(crate) fn from_binds(
    layout: &Layout,
    existing: &[ActionView],
    label: &dyn Fn(&str) -> String,
) -> Vec<ActionView> {
    let mut out: Vec<ActionView> = Vec::new();
    for (elem, block) in blocks_of(layout) {
        for b in &block.bindings {
            let BindFrom::Command(command) = &b.v.from else {
                continue;
            };
            let at = Some(elem.as_str().to_owned());
            let taken = existing
                .iter()
                .chain(&out)
                .any(|a| a.at == at && a.trigger == b.v.slot);
            if taken {
                continue;
            }
            let key = word_key(command);
            out.push(ActionView {
                source: SourceId::from_layout(layout.doc().source_of(block)),
                trigger: b.v.slot.clone(),
                at,
                command: command.clone(),
                open: None,
                confirm: false,
                label: label(&key),
                hint: label(&format!("{key}-placeholder")),
            });
        }
    }
    out
}
