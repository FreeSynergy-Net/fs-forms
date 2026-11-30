//! A checked description becomes the [`View`] of the host: pages with their placements in order, the program menu, the title.
//! No provider is asked in this version (the catalog and the providers of `fs-forms-bind` are not wired), so no part is locked
//! for a data reason and the window carries ONE notice that says so; nothing is made to look connected.
//!
//! Pattern: Anti-corruption mirror (the model of the layout in, the narrow view out).

use fs_forms_layout::{ActionTarget, Confirm, Item, Layout, MenuDoc, MenuKind, Words};

use crate::view::{ActionView, Coded, MenuItem, MenuState, PageView, View};

/// The text of an MF2 key in `lang`, else in English, else the key itself (a visible gap, not a blank).
fn text(layout: &Layout, key: &str, lang: &str) -> String {
    let find = |l: &str| {
        layout
            .doc()
            .messages
            .iter()
            .find(|m| m.v.key == key && m.v.lang == l)
            .map(|m| m.v.message.clone())
    };
    find(lang)
        .or_else(|| find("en"))
        .unwrap_or_else(|| key.to_owned())
}

fn menu_items(layout: &Layout, entries: &[Item<MenuDoc>], lang: &str, out: &mut Vec<MenuItem>) {
    for e in entries {
        match e.v.kind {
            MenuKind::Command => {
                if let Some((_, name)) = &e.v.command {
                    out.push(MenuItem {
                        id: name.clone(),
                        // the words of the description (`label`), else the command name as before
                        label: e
                            .v
                            .label_key
                            .as_deref()
                            .map_or_else(|| name.clone(), |k| text(layout, k, lang)),
                        // no provider is connected: the command is there but does not run yet
                        state: MenuState::Coming,
                    });
                }
            }
            MenuKind::View => {
                if let Some(view) = &e.v.view {
                    let label =
                        e.v.label_key
                            .as_deref()
                            .map_or_else(|| view.clone(), |k| text(layout, k, lang));
                    out.push(MenuItem {
                        id: view.clone(),
                        label,
                        state: MenuState::Coming,
                    });
                }
            }
            _ => {}
        }
        menu_items(layout, &e.v.children, lang, out);
    }
}

/// The view of `layout` for a reader of `lang`.
#[must_use]
pub fn view_of(layout: &Layout, lang: &str) -> View {
    let doc = layout.doc();
    let pages = doc
        .pages
        .iter()
        .zip(0u32..)
        .map(|(p, seq)| PageView {
            page: p.v.page.clone(),
            seq,
            frame: p.v.frame.clone(),
            locks: Vec::new(),
            places: crate::from_places::place_views(layout, &p.v, lang),
        })
        .collect();
    let mut menu = Vec::new();
    menu_items(layout, &doc.menu, lang, &mut menu);
    let mut notices = vec![Coded::new("host-notice-no-providers")];
    if let Some(name) = crate::style::unknown(doc.style.as_deref()) {
        // said, never silent: the window then uses the style set for the program
        notices.push(Coded::new("host-notice-style-unknown").with("style", name));
    }
    let actions = doc
        .actions
        .iter()
        .filter_map(|a| match &a.v.target {
            ActionTarget::Command { command, .. } => {
                // a message key is kebab case: the dots of the command are dashes
                let key = command.replace('.', "-");
                Some(ActionView {
                    trigger: a.v.trigger.word().to_owned(),
                    at: a.v.at.as_ref().map(|e| e.as_str().to_owned()),
                    command: command.clone(),
                    open: None,
                    confirm: confirms(a.v.confirm.as_ref()),
                    label: text(layout, &key, lang),
                    hint: text(layout, &format!("{key}-placeholder"), lang),
                })
            }
            // `open` is carried out by the window owner (`HostWindows::open_embed`), no command of a module
            ActionTarget::Open { elem } => Some(ActionView {
                trigger: a.v.trigger.word().to_owned(),
                at: a.v.at.as_ref().map(|e| e.as_str().to_owned()),
                command: "open".to_owned(),
                open: Some(elem.as_str().to_owned()),
                confirm: confirms(a.v.confirm.as_ref()),
                label: String::new(),
                hint: String::new(),
            }),
            // a workflow is no command; it is not offered
            ActionTarget::Workflow(_) => None,
        })
        .collect();
    View {
        actions,
        wants: crate::feed::wants_of(layout),
        feeds: crate::feed::feeds_of(layout),
        sources: doc.sources.iter().map(|s| s.v.range.clone()).collect(),
        frontend: doc.key.frontend.clone(),
        title: text(layout, &doc.title_key, lang),
        style: doc.style.clone(),
        pages,
        menu,
        notices,
    }
}

/// Does the action ask the reader first: `confirm` and `choice` do, `none` and no word do not.
fn confirms(word: Option<&Confirm>) -> bool {
    matches!(word, Some(Confirm::Confirm | Confirm::Choice))
}
