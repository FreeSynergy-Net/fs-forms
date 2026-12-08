# Cards (missing parts) of the settings description, 02.12.2026

Workflow form-neu, step bau (E2). Nothing here is built; each line is a card with its reason.

1. Access in every program: the menu line `app.settings`, Ctrl+, and the head button are built (07.12.); the line opens this window when the host answers the port `SettingsPort` (`Sources::settings_port`). Open: the starter does not answer it yet, so the line is locked "not finished yet"; no installed package ships this file (SM-6).
2. Host binding (fs-starter-host, C1): connect the contract `settings` of this description to the settings module like any module and give `SettingsParts` its `Sources`; the starter's `SettingsHost` adapter goes.
3. The column `state` says in words why a row cannot be changed; a block for `fields-in-groups@1.0.0` is still missing (card to C4).
4. Texts of the entries (`setting-label-*`, `setting-about-*`) come from the declaring packages; without a text the key is shown (as in the picture).
5. Writing is built (W-3, 08.12.): `value.set` for settings with a list, `value.reset`. Open: editors of the other kinds (W-4); the module's map of `rows@1.0.0` carries neither `lock-reason` nor `kind`; a button "open in settings" inside a program (today words only).

## E3 (02.12.2026)
- Question 61 (answered by the user, 02.12.: a AND c, NOT b): the owner filter of a program window is `program.<name>`; `module.*` is NOT mixed in; the value stack default - global - per program is only a contract in the ADR addendum (note: with `Owner(program)` a program sees neither `fs.*` nor `theme.*`, so neither theme nor language; those global ones belong in fs-settings, the value stack is only a contract in the ADR addendum). It stays the parameter `OwnerFilter` (All / Owner / Many); the caller builds it.
- A row has no owner field; the filter reads the owner from the key `<prefix>.<owner>.<local>` (the catalog check of fs-settings guarantees key = owner).
