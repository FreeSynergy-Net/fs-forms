# Cards (missing parts) of the settings description, 02.12.2026

Workflow form-neu, step bau (E2). Nothing here is built; each line is a card with its reason.

1. Access in every frontend (symbol button in the window head + menu "program" -> `app.settings`): the menu line is `Coming` today (`menu_run::question` finds no form to ask) and the menu "has only the shared state and cannot open a window" (`host/switch.rs`, S6-7b). Card: owner opens `net.freesynergy.Settings/settings` as `Placement::Window` on the command `app.settings`; the symbol button is a part of the shell head of fs-components-app.
2. Host binding `app.settings` -> `SettingsAnswer` (fs-starter-host): C1 (S2). This crate has the port `SettingsAsk` and `SettingsSources`; the starter hands `|| answer.answer(None)` and `description_words(layout, lang)`.
3. Tooltip "not changeable yet" per entry: no block of the catalog draws `fields-in-groups@1.0.0` (the form for settings); the block `table` has no per-row tooltip. Card to C4 (fs-components): block for `fields-in-groups@1.0.0` with `Disabled::wrap(Why::Unsupported)`. Until then the column `state` says it in words on every row.
4. Texts of the entries (`setting-label-*`, `setting-about-*`) come from the declaring packages; without a text the key is shown (as in the picture).
5. Writing (change, reset, lock) is the next stage: `change`/`reset` of `fields-in-groups@1.0.0`.
