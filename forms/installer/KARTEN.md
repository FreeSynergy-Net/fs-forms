# Cards (missing parts) of the installer descriptions, 01.12.2026

Workflow frontend-beschreiben, order 8f. Nothing here is built; each line is a card with its reason. Sources: .scratch/bauplan/installer.md, .scratch/woche-11-23/installer/KARTEN-C3-C1-installer.md (cards 1-10 there stay valid), drafts I-F1..I-F4 in .scratch/woche-11-23/installer/frontends/.

1. Module and contract: contract `store@>=0.0.1, <0.1.0` (schema store.capnp vs. `contract = "packages"` in commands.json, card 7 of C3/C1) and the types `Package`, `Source`, `Job` are from the drafts, not checked against the module. Card: fix the name, adjust `[[requires]]`/`[[source]]`.
2. Category strip (`sidebar`) and search field (`searchbox`) of I-F1: the layout check says PlaceTakes in the workbench places `side`/`toolbar` (sidebar and searchbox are not forms or commands there). Card to components/forms: places for navigation strip and search field. Categories come from `Package.facets` (card 8), search has no parameter in the contract (card 2).
3. Filter row (`segmented`) of I-F2 and tabs (`tablist`) of I-F3/I-F4: same PlaceTakes reason in `toolbar`. Card: tab/segment place.
4. Detail panel (`program-detail`, I-F2), job panel (`install-job`, I-F3), program row (`program-row`, I-F3) and card (`program-card`, I-F1): the blocks exist in the catalog but are "not built in this version" in the host (picture showed host-error-block-not-built, first run). I-F1 uses `tile-grid`, I-F2/I-F3/I-F4 use `grid`. Card: build the four blocks, then switch.
5. Two sources on one page (list + detail in I-F2, packages + jobs in I-F3, sources + history in I-F4): the sample host answers only one source (`sample-many-sources`). So each description has ONE source; history of jobs (I-F4) and detail are cards. Same as groups/wiki.
6. Installed packages with update state (the original I-F3): the record `Package` has no update state (card 1 of C3/C1); I-F3 therefore shows the jobs. Card: state field or derived form, then a second sight of the packages.
7. Dialog (`confirm-dialog`, `license-dialog`) has no place in the workbench (`dialog` is no place): card. Licence/preview before installing: form not built.
8. Sample data are the generator's lorem (`columns`, `state`; column heads read "Person"): card to fs-forms-testdata for a fixed source with package, source and job words (version, address, phase).
9. Commands (install, update, uninstall, source.*, job.cancel), action with a fixed argument (update-all), confirm: not written (layout only); card 9 of C3/C1.
10. Progress in bytes/s, queue, retry, state offline: no fields (cards 4 and 5 of C3/C1).
