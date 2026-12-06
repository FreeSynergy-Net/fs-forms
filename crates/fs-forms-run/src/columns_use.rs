//! The heads of the slot `columns` are the named columns of the board, also the empty ones. The block reads the channel `column`
//! (its `choices`, in order) and nothing else: so the heads go there, whatever the binding calls its `grouping` (the block's contract
//! has no other channel for columns). A column named by a card but not by the heads is drawn behind them by the block, never lost.
//! When the heads cannot be used the choices stay as the module gave them and the notice `host-notice-columns-missing` says so.
//!
//! Pattern: Strategy – the `columns` object of `HeadsUse`.

use fs_components_core::form_read::ChannelInfo;

use crate::feed::HeadsRef;
use crate::heads_use::{Got, HeadsUse};
use crate::lanes::Placed;

/// The channel of the cards the block draws its columns from.
const COLUMN_CHANNEL: &str = "column";

/// The heads of `columns`: the choices of the channel `column`.
pub(crate) struct ColumnsUse;

impl HeadsUse for ColumnsUse {
    fn slot(&self) -> &'static str {
        "columns"
    }

    fn missing_code(&self) -> &'static str {
        "host-notice-columns-missing"
    }

    fn grouping_of<'a>(&self, _: &'a HeadsRef) -> &'a str {
        COLUMN_CHANNEL
    }

    /// A source that can be read but is empty (no rows) wins: the `choices` become empty, also those the module gave itself.
    fn apply(&self, mut p: Placed, _: &HeadsRef, got: Result<&Got, ()>) -> Placed {
        let Ok(g) = got else {
            return p;
        };
        let choices: Vec<(String, String)> = g
            .heads
            .iter()
            .map(|h| (h.key.clone(), h.label.clone()))
            .collect();
        match p
            .input
            .channels
            .iter_mut()
            .find(|c| c.name == COLUMN_CHANNEL)
        {
            Some(c) => c.choices = choices,
            None => p.input.channels.push(ChannelInfo {
                name: COLUMN_CHANNEL.to_owned(),
                fields: Vec::new(),
                choices,
            }),
        }
        p
    }
}
