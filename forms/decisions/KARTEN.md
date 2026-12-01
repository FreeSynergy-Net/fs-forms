# Cards (missing parts) of the decisions descriptions, 01.12.2026

Workflow frontend-beschreiben, order 8e. Nothing here is built; each line is a card with its reason.

1. Contract: there is no `decisions` contract (only `schema/surveys.capnp`, draft). The name `decisions@>=0.1, <0.2` in the descriptions is an ASSUMPTION; types Poll, Option and the forms offered are not verified against any module.
2. Result bars per option (votes, share): no block draws a bar from a value. `progressbar` and `meter` take no data (`accepts = []`, no form). Card "missing component: bar chart / result bars" (charts-worker in fs-components).
3. Yes / If needed / No grid (participants x time slots, When2meet heatmap): no block with selectable cells or answer chips; `calendar-grid` and `timeline` only show bars. Card "missing component: answer grid".
4. Slots of the date poll: the generator has no slot type, so D-F3 and D-F4 use the fixed sample `events.sample` (type Event, fictional calendar entries of the sample). The picture host now gives the window the "now" of that set (2026-11-16, DONE 01.12.2026: before, the Today mark followed the system clock and D-F4 showed an empty week on other days); with `--sample-now` the day is chosen. Card: a `fixed` sample of slots (type Slot) in fs-forms-testdata.
5. Detail fields of D-F5: DONE 01.12.2026 as a sample (generator, `fields = ["method", "result", "fixed-by"]`, plus summary, state, progress). Still open: the real names and words of method, state, result, "a person fixes the date" come from the module (card: catalog of the module, then a fixed sample).
6. Voter group (electorate, minimum group): needs `person-picker` (a dialog, no place in the workbench) and the module groups: card.
7. Commands (create poll, add option, vote, close, fix the result, export CSV): not written, no module declares them here.
8. Link taking part without an account, time zones block, time window field (fs-forms no. 57): not describable with a block; cards from the DESIGN.md gaps of fs-decisions.
9. Sample column names are the generator's (`Person`, `columns`, `state`, lorem words).
