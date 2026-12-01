# Cards (missing parts) of the wiki descriptions, 01.12.2026

Workflow frontend-beschreiben, order 8e. Nothing here is built; each line is a card with its reason. Source of the plan: .scratch/bauplan/wiki.md (partly unverified).

1. Module and contract: the wiki lives in the repo `fs-texts` (move to fs-text planned, ADR 0076); the contract `wiki@>=0.1, <0.2` and the type names `Page`, `Revision` are placeholders, not checked against texts.capnp (draft). Card: name the module and its types, then adjust `[[requires]]`/`[[source]]`.
2. Reader (reading a page, W-F3): the blocks `text-view` and `page-block` declare no form in the catalog, so the sample generator cannot fill them. W-F3 is therefore the detail-page of one record (single-record); since 01.12.2026 it also shows three sample fields (`path`, `language`, `edited-by`, the author's names) and summary, state, progress from the generator - but NOT the formatted text itself. Card: a form for formatted text (document) in the catalog, then W-F3 gets `text-view` in `main`.
3. Page tree with the wiki rows: `page-tree-row` (grip, icon, title, state dot) has no form either; W-F1 uses the generic `tree` block (tree@1.0). Card: tree-item form with a state, then `page-tree-row` as item.
4. Search hits: the block `search-hit` (rows@1.0) is in the catalog but "not built in this version" in the host (picture showed host-error-block-not-built), so W-F2 uses `grid`; card: build `search-hit`, then W-F2 switches to it. Search field (`searchbox`) above the hits (W-F2): the host answers only one source with `--sample-data`, and a command for the query is not written. Card: searchbox with a search command of the module (search over name, path, content).
5. History (W-F4): `revision-row` has no form; W-F4 is a `table` (rows@1.0, type Revision). Restoring a version is a command of the page: card to the module. A timeline of the revisions (bars-in-time) is possible later.
6. Editor (block editor of the wiki): not now, waits for Blinc and the code-editor component (plan: editor as the third frontend). Card.
7. Commands (create page, rename, delete to trash and restore, create folder, reorder, backlinks, templates, redirects, import/export Markdown): not written; the module does not declare them in anything readable here. Card to the module.
8. Page list in the sample is the generator's lorem (`columns`, `state`); a named fixed source for pages/revisions would show real words: card to fs-forms-testdata.
9. Tree + page side by side (list-detail) needs two sources in the sample host (`sample-many-sources`): card, as with groups.
