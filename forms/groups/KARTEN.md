# Cards (missing parts) of the groups descriptions, 01.12.2026

Workflow frontend-beschreiben, order 8e. Nothing here is built; each line is a card with its reason.

1. Member list beside the tree (G-F1 as list-detail): the host answers only ONE source with `--sample-data` (`sample-many-sources`), so G-F1 is the tree alone and G-F2 is the member list alone. Card: second source in the sample host, then G-F1 gets `table` (source 2, type Member) in `main` and the tree in `side`.
2. Depth in the sample tree: `cases = [ { case = "tree", depth = 4 } ]` is `case-impossible` from a description (the catalog of the pinned fs-interfaces has no `parent` relation yet). The host still draws the six groups with the relation `edge-kind` as a tree (picture G-F1).
3. DONE 01.12.2026 (generator, no program code): G-F3 shows three fields (`type`, `settings`, `mirror-state`) and summary, state and progress, made by the generator for a form of ONE whole record; the names are the author's (`full = true` and `fields = [...]` in `[[sample.set]]`). Still open: the REAL fields and their words come from the type catalog of the module `groups` (not verified here): card, then a `fixed` sample like `person-directory.sample`.
4. Add member: `person-picker` is a dialog (no place in the workbench takes it), needs a command of the module (add member with role): card to the module groups.
5. Invitations (G-F4): the type `Invitation` with rows@1.0.0 is not verified against the module (draft contract); expiry and role are column names of the module. Accept/decline only by the invited person: no command written.
6. Commands (create group, rename, delete with confirm, add/remove member, invite): not written, the module does not declare them in anything readable here; card to the module groups.
7. Sample column names are the generator's (`Person`, `columns`, `state`, lorem words); a named fixed source for groups (Member with a role) would show real words: card to fs-forms-testdata.
