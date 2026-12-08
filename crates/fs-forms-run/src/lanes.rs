//! The data of one block with lanes: the cards of its own source, and, when a binding names a second source for the heads of a grouping,
//! the rows of that source as the lanes (`LanePlan`: off, missing, on). Data goes to the block by (source, form, type), so the lane
//! list `rows@1.0.0` of type `Lane` is never taken for the `rows@1.0.0` of type `Task`.
//!
//! A lane list that cannot be used (not installed, scope unknown, no entry for the type, rows that do not fit the form, the slot shut by
//! the plan) is never silent: the result is `LanePlan::Missing` and the codes that say why (`host-notice-lanes-missing` first); the
//! block with its columns is still drawn.
//!
//! The key of a lane is the IRI of the head (the key of its row). The cards of a module carry the NAME of the assignee for now: a lane
//! then takes the name as its key (`align`), until the cards carry IRIs; the card is never lost, a value without a head gets a lane at the
//! end (the component's `lanes_of`).
//!
//! Pattern: Adapter (rows of two sources in, the input of the cards, the heads and the lane plan out); the checks are Specifications.

use std::collections::HashSet;

use fs_components_core::form_read::FormInput;
use fs_components_kanban::{LaneHead, LanePlan};
use fs_forms_bind::SlotRole;

use crate::feed::{Feed, HeadsRef, Want};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, empty_input, input_of};
use crate::heads_use::{Got, HEADS_USES};
use crate::records::Records;
use crate::view::{Coded, View};

/// What one block is given: the cards, the rows of the heads for the lanes slot, the plan for the board, the words for the notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The rows of the cards (the block's own source).
    pub input: FormInput,
    /// The rows of the heads (the source of the binding), when they are usable.
    pub heads: Option<FormInput>,
    /// What the board is told about lanes.
    pub plan: LanePlan,
    /// The codes the window shows as a `partial-notice` (empty = nothing to say).
    pub notices: Vec<Coded>,
}

/// The data for (`source`, `form`, `data_type`): [`FormData::at`] narrowed to the type. `None` = the module offers nothing for it, or
/// no source is said and several serve the form.
#[must_use]
pub fn pick<'a>(
    forms: &'a [FormData],
    form: &str,
    source: u32,
    data_type: &str,
) -> Option<&'a FormData> {
    let at = FormAt::new(SourceId::from_layout(source), form);
    FormData::at_typed(forms, at, data_type)
}

/// The codes of a lock of the plan that are about the heads of the slot `slot` (a lock of another slot says nothing about it): the
/// producer set the slot role and, when it knows it, the slot; the code text is never read. A lock that names no slot counts for every
/// slot with heads (the safe side: a notice too many, never one too few).
fn about_heads(c: &Coded, slot: &str) -> bool {
    c.slot_role == Some(SlotRole::Heads) && c.slot.as_deref().is_none_or(|s| s == slot)
}

/// The form the heads of the block come as: the first the slot `slot` of the catalog names (`heads=` of the contract); another slot
/// with heads (`columns`) says nothing here. A block whose catalog names none is an error (`host-notice-lanes-form-undeclared`), never a
/// default form: the binding asks for something the block cannot take.
pub(crate) fn heads_form(block: &str, slot: &str) -> Result<String, Coded> {
    crate::bind_spec::block_spec(block)
        .and_then(|b| {
            b.slots
                .into_iter()
                .find(|s| s.name == slot && !s.heads.is_empty())
        })
        .and_then(|s| s.heads.into_iter().next())
        .map(|f| f.name)
        .ok_or_else(|| Coded::new("host-notice-lanes-form-undeclared").with("block", block))
}

/// The heads in the order the module gave them; the key of a head is its IRI unless the cards carry names (then all keys are names).
pub(crate) fn align(heads: &FormInput, cards: &FormInput, grouping: &str) -> Vec<LaneHead> {
    let used: HashSet<&str> = cards.rows.iter().flat_map(|r| r.all(grouping)).collect();
    let label =
        |r: &fs_components_core::form_read::FormRow| r.get("label").unwrap_or(&r.key).to_owned();
    // ONE decision for the whole list (an empty lane has no card to say which it is): the cards carry names, not IRIs
    let by_name = !heads.rows.iter().any(|r| used.contains(r.key.as_str()))
        && heads.rows.iter().any(|r| used.contains(label(r).as_str()));
    heads
        .rows
        .iter()
        .map(|r| {
            let name = label(r);
            LaneHead::new(if by_name { &name } else { &r.key }, &name)
        })
        .collect()
}

/// Why the heads cannot be used, else the rows of the heads.
fn heads_data<'a>(
    records: &dyn Records,
    forms: &'a [FormData],
    feed: &Feed,
    h: &HeadsRef,
    form: &str,
) -> Result<&'a FormData, Vec<Coded>> {
    let slot = h.slot.as_str();
    let shut: Vec<Coded> = feed
        .slot_locks
        .iter()
        .filter(|c| about_heads(c, slot))
        .cloned()
        .collect();
    let read: Vec<Coded> = records
        .source_problems()
        .into_iter()
        .filter(|(n, _)| *n == h.source)
        .map(|(_, c)| c.for_slot(SlotRole::Heads))
        .collect();
    if !shut.is_empty() || !read.is_empty() {
        return Err(shut.into_iter().chain(read).collect());
    }
    if forms.iter().all(|d| d.source != h.source) {
        return Err(vec![
            Coded::new("host-notice-lanes-source-absent").with("source", h.source.to_string()),
        ]);
    }
    let Some(data) = forms.iter().find(|d| {
        d.source == h.source && d.declared.form.name == form && d.data_type == h.data_type
    }) else {
        return Err(vec![
            Coded::new("bind-error-heads-form-missing")
                .for_slot(SlotRole::Heads)
                .with("form", form)
                .with("type", h.data_type.clone()),
        ]);
    };
    let mut misfit = crate::form_check::misfit(data);
    // the heads name records too: a block that draws no mark takes no heads that fill it
    misfit.extend(crate::form_check::unmarked(&feed.block, data));
    if misfit.is_empty() {
        Ok(data)
    } else {
        Err(misfit)
    }
}

/// The feed of the placement of `block` that is fed by `source`; with no source said only when all feeds of the block name one.
pub(crate) fn feed_of<'a>(feeds: &'a [Feed], block: &str, source: SourceId) -> Option<&'a Feed> {
    let mut of_block = feeds.iter().filter(|f| f.block == block);
    if source == SourceId::UNSAID {
        let first = of_block.next()?;
        return of_block.all(|f| f.source == first.source).then_some(first);
    }
    of_block.find(|f| f.source == source.number())
}

/// The data of the block `block`: its cards and, when its feed names heads, the lanes. For a caller that has no placement; see
/// [`placed_at`].
#[must_use]
pub fn placed(records: &dyn Records, block: &str, feeds: &[Feed]) -> Placed {
    placed_at(records, (block, SourceId::UNSAID), feeds)
}

/// The records the placement of `block` fed by `source` is given ([`placed_at`] makes its input of them).
pub(crate) fn fed(
    records: &dyn Records,
    (block, source): (&str, SourceId),
    feeds: &[Feed],
) -> Option<FormData> {
    let name = crate::blocks::forms_of(block).first()?.name().to_owned();
    let (source, data_type) = feed_of(feeds, block, source)
        .map_or((source.number(), ""), |f| (f.source, f.data_type.as_str()));
    pick(&records.forms(), &name, source, data_type).cloned()
}

/// The data of the placement of `block` fed by `source`.
#[must_use]
pub(crate) fn placed_at(
    records: &dyn Records,
    (block, source): (&str, SourceId),
    feeds: &[Feed],
) -> Placed {
    let name = crate::blocks::forms_of(block)
        .first()
        .map(|f| f.name().to_owned())
        .unwrap_or_default();
    let forms = records.forms();
    let feed = feed_of(feeds, block, source);
    let (source, data_type) =
        feed.map_or((source.number(), ""), |f| (f.source, f.data_type.as_str()));
    let input = pick(&forms, &name, source, data_type).map_or_else(|| empty_input(&name), input_of);
    let mut out = Placed {
        input,
        heads: None,
        plan: LanePlan::Off,
        notices: Vec::new(),
    };
    let Some(feed) = feed else {
        return out;
    };
    for u in HEADS_USES {
        let Some(h) = feed.heads.iter().find(|h| h.slot == u.slot()) else {
            continue;
        };
        let got = heads_form(block, u.slot())
            .map_err(|c| vec![c])
            .and_then(|form| heads_data(records, &forms, feed, h, &form));
        out = match got {
            Ok(data) => {
                let rows = input_of(data);
                let heads = align(&rows, &out.input, u.grouping_of(h));
                u.apply(out, h, Ok(&Got { rows, heads }))
            }
            Err(codes) => {
                out.notices.push(Coded::new(u.missing_code()));
                // the codes of the slot's own form/source say which slot they are about, so a broken `columns` never shuts `lanes`
                out.notices.extend(codes.into_iter().map(|c| {
                    if c.slot_role.is_some() {
                        c.in_slot(u.slot())
                    } else {
                        c
                    }
                }));
                u.apply(out, h, Err(()))
            }
        };
    }
    out
}

/// A source of heads that follows a choice of the page and was not read: at window open nothing is chosen, so nothing is missing
/// (`lanes:column:{selected-list}`, the columns of the board nobody chose yet). A source with a reported problem is not waiting.
/// Waiting is a state, not a fact of the description: the want must follow a choice AND read nothing now (a plain `selected-list`
/// source is read as "all" while nothing is chosen, so its absence is a lack).
///
/// Pattern: Specification (one predicate over the want, the forms and the problems of the source).
fn waits_for_choice(wants: &[Want], records: &dyn Records, h: &HeadsRef) -> bool {
    wants
        .iter()
        .any(|w| w.n == h.source && w.follows.is_some() && w.reads_nothing())
        && records.forms().iter().all(|d| d.source != h.source)
        && records
            .source_problems()
            .iter()
            .all(|(n, _)| *n != h.source)
}

/// Puts what the lanes have to say into the window, WHEN IT OPENS (nothing is chosen yet): the codes of every block with a feed of
/// heads become locks of single slots of its place (the block is still drawn; the window draws a `partial-notice`). A head that only
/// [waits for a choice](waits_for_choice) says nothing; a lock the plan has on its slot is still said. True when a place got one.
pub(crate) fn show_notices(view: &mut View, records: &dyn Records) -> bool {
    let mut feeds = view.feeds_now();
    for feed in &mut feeds {
        let locks = &feed.slot_locks;
        feed.heads.retain(|h| {
            locks.iter().any(|c| about_heads(c, &h.slot))
                || !waits_for_choice(&view.wants, records, h)
        });
    }
    let mut any = false;
    for place in view.places_mut() {
        for c in placed_at(records, (&place.block, place.source), &feeds).notices {
            if !place.slot_locks.contains(&c) {
                place.slot_locks.push(c);
                any = true;
            }
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::heads_form;

    #[test]
    fn the_heads_form_is_asked_of_one_slot() {
        // `lanes` and `columns` both name `rows` (fs-components 0.2.2); a slot without heads (`cards`) names none, and one that does not exist neither
        assert_eq!(heads_form("board", "lanes").as_deref(), Ok("rows"));
        assert_eq!(heads_form("board", "columns").as_deref(), Ok("rows"));
        for slot in ["cards", "nowhere"] {
            let err = heads_form("board", slot).expect_err(slot);
            assert_eq!(
                err,
                crate::view::Coded::new("host-notice-lanes-form-undeclared").with("block", "board")
            );
        }
    }
}

#[cfg(test)]
mod waiting_tests;
