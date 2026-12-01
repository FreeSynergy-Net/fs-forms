# Cards (missing parts) of the vault descriptions, 01.12.2026

Workflow frontend-beschreiben, order forms-vault. Nothing here is built; each line is a card with its reason. Source of the plan: .scratch/bauplan/vault.md (Haiku, ungegengelesen).

1. Module and contract: the module is `fs-module-vault` (repo exists, no tags); the contract name `vault@>=0.1, <0.2` and the type names `Secret`, `Retention`, `AuditEntry` are placeholders, not checked against `schema/vault.capnp` of fs-interfaces. Card: name the types from the schema, then adjust `[[requires]]`/`[[source]]`. There is no repo `fs-vault` (program) yet.
2. SECURITY RULE: the vault gives nothing out. No description has a value field and the sample data hold only the generator's lorem (never a made-up secret, no canary marker either). Whether sample data may ever show a masked value is a decision of the security owner, not of a layout.
3. Input / masking component (missing, V1 of COMPONENTS-MAENGEL): entering a secret (create, generate, rotate) and the masked display (dots, show-once with timer) have no component. V-F2 is a plain `detail-page`; the masked value and the show-once button stay out (`offen`). Card to lane C: component `secret-input`/`secret-mask`, never a normal text field.
4. Retention overview (missing): V-F3 uses the generic `timeline` (bars-in-time@1.0) as a stand-in (`vorlaeufig`). Card: component/form `retention-overview` (ADR 0108 E1) with deadline, state and "forget now"; the settings schema of the deadlines is not proven.
5. Entry list (V-F1): `records` (workbenches) has a defect and no user (V1); V-F1 uses the generic `table`; columns show the generator's names (`Person`, `columns`, `state`). Card: a fixed sample source for entries (name, place, date) in fs-forms-testdata, and a row form with a lock/state mark.
6. Audit log (V-F4): `table` stand-in; card: form for audit rows (when, who, what) in the catalog; no filter, no export.
7. Commands (create, generate, show once, rotate, forget with deadline, lock/unlock, search, import/export KDBX with the filepicker): not written; no binding in a layout. Card to the module; the file import needs the filepicker component (V2, wired nowhere).
8. Quick lock (lock all) display and notification (`notification.ask`, ADR 0106): no component, plan only. Card.
9. Entries + detail side by side (list-detail) need two sources in the sample host (`sample-many-sources`): card, as with groups and wiki.
10. Menus: only the standard program and help menus; the vault-specific menu tree (no model program studied here, no model pictures) is not written. Card to `menue-baum` once a model (KeePassXC, Bitwarden) is chosen.

## Head words (column-heads, 01.12.2026)
- V-F1 and V-F4 carry `channel-label`, `field-columns`, `field-state` as `[[message]]` (en + de): the heads of the table. Convention in CHANGELOG (Unreleased, "Head words of a table").
- `field-columns` / `field-state` are the names the generator gives the fields of the sample data; with a real module they are never asked (its fields have names and word ids): dead text then, to delete (card C1).
- CHECK CARD: `fs-forms-layout` does not know the keys `channel-*` / `field-*`; a slip is only said by the host at run time.
