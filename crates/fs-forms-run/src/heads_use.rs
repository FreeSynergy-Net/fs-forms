//! What a block does with the heads of a slot. A binding of a slot with heads (`lanes`, `columns`) names a second source; each slot
//! has ONE object that says what the rows of that source become in the data of the block, and what is shown when they cannot be used.
//! The host asks the list `HEADS_USES`, never a slot name: a new use of heads is a new object in the list.
//!
//! Pattern: Strategy – what one heads slot does with usable heads, or with heads that cannot be used.

use fs_components_core::form_read::{FormInput, HeadRow, Heads};
use fs_components_kanban::{LaneHead, LanePlan};

use crate::columns_use::ColumnsUse;
use crate::feed::HeadsRef;
use crate::lanes::Placed;

/// The rows of the heads as the module gave them, and the heads `align` made of them (key and label as the cards carry them).
pub(crate) struct Got {
    /// The rows of the source of the heads.
    pub rows: FormInput,
    /// The heads in the order of the module.
    pub heads: Vec<LaneHead>,
}

/// One use of the heads of one slot.
pub(crate) trait HeadsUse: Sync {
    /// The slot of the block this use is for.
    fn slot(&self) -> &'static str;
    /// The code that opens the notice when the heads cannot be used.
    fn missing_code(&self) -> &'static str;
    /// The channel of the cards whose values the heads name (the heads are matched against it).
    fn grouping_of<'a>(&self, h: &'a HeadsRef) -> &'a str;
    /// Puts the heads (`Ok`) or the lack of them (`Err`; the notice is already in `p`) into what the block is given.
    fn apply(&self, p: Placed, h: &HeadsRef, got: Result<&Got, ()>) -> Placed;
}

/// Every use of heads the host knows, in the order it asks them.
pub(crate) static HEADS_USES: &[&dyn HeadsUse] = &[&LanesUse, &ColumnsUse];

/// The heads of the slot `lanes` are the lanes (swimlanes) of the board.
pub(crate) struct LanesUse;

impl HeadsUse for LanesUse {
    fn slot(&self) -> &'static str {
        "lanes"
    }

    fn missing_code(&self) -> &'static str {
        "host-notice-lanes-missing"
    }

    fn grouping_of<'a>(&self, h: &'a HeadsRef) -> &'a str {
        &h.grouping
    }

    fn apply(&self, mut p: Placed, h: &HeadsRef, got: Result<&Got, ()>) -> Placed {
        p.plan = match got {
            Ok(g) => LanePlan::On {
                grouping: h.grouping.clone(),
                heads: g.heads.clone(),
            },
            Err(()) => LanePlan::Missing,
        };
        p.heads = got.ok().map(|g| g.rows.clone());
        p.input.heads = match &p.plan {
            LanePlan::Off => None,
            LanePlan::Missing => Some(Heads::Missing),
            LanePlan::On { heads, .. } => Some(Heads::Rows(
                heads
                    .iter()
                    .map(|h| HeadRow {
                        key: h.key.clone(),
                        label: h.label.clone(),
                    })
                    .collect(),
            )),
        };
        p
    }
}
