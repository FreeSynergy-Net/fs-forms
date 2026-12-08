//! A checked description becomes the [`View`] of the host: pages with their placements in order, the program menu, the title.
//! No provider is asked in this version (the catalog and the providers of `fs-forms-bind` are not wired), so no part is locked
//! for a data reason and the window carries ONE notice that says so; nothing is made to look connected.
//!
//! Pattern: Anti-corruption mirror (the model of the layout in, the narrow view out).

use fs_forms_layout::{ActionTarget, Confirm, Item, Layout, MenuDoc, MenuKind, OnWhat, Words};

use crate::form_at::SourceId;
use crate::view::{ActionView, Coded, MenuItem, MenuState, PageView, View};
use crate::word_key::word_key;

/// The sentence of an MF2 key in `lang`, else in English; `None` when the description has none (never the key).
pub(crate) fn said(layout: &Layout, key: &str, lang: &str) -> Option<String> {
    let find = |l: &str| {
        layout
            .doc()
            .messages
            .iter()
            .find(|m| m.v.key == key && m.v.lang == l)
            .map(|m| m.v.message.clone())
    };
    find(lang).or_else(|| find("en"))
}

/// The text of an MF2 key in `lang`, else in English, else the key itself (a visible gap, not a blank).
fn text(layout: &Layout, key: &str, lang: &str) -> String {
    said(layout, key, lang).unwrap_or_else(|| key.to_owned())
}

/// The words of a menu line: its `label`, else the sentence under the key of what it calls (`event.create` is `event-create`, the key
/// of the action's own words), and only when the description says neither the bare name: a gap that shows, never a made-up word.
fn words_of(layout: &Layout, e: &MenuDoc, name: &str, lang: &str) -> String {
    e.label_key
        .as_deref()
        .and_then(|k| said(layout, k, lang))
        .or_else(|| said(layout, &word_key(name), lang))
        .or_else(|| e.label_key.clone())
        .unwrap_or_else(|| name.to_owned())
}

fn menu_items(
    layout: &Layout,
    entries: &[Item<MenuDoc>],
    (lang, group): (&str, &str),
    out: &mut Vec<MenuItem>,
) {
    for e in entries {
        let line = |id: &str, command: Option<&str>, n: Option<u32>| MenuItem {
            id: id.to_owned(),
            label: words_of(layout, &e.v, id, lang),
            // the description only names the line; whether it works is known when the menu is made (`menu_run::resolved`)
            state: MenuState::Coming,
            group: group.to_owned(),
            command: command.map(str::to_owned),
            needs_record: matches!(e.v.on, Some(OnWhat::Selected)),
            source_scope: n.and_then(|n| crate::feed::source_scope(layout, n)),
            source: n.map_or(SourceId::UNSAID, SourceId::from_layout),
        };
        let mut inner = group.to_owned();
        match e.v.kind {
            MenuKind::Command => {
                if let Some((n, name)) = &e.v.command {
                    out.push(line(name, Some(name), Some(*n)));
                }
            }
            MenuKind::View => {
                if let Some(view) = &e.v.view {
                    out.push(line(view, None, None));
                }
            }
            MenuKind::Menu => {
                if let Some(title) = e.v.label_key.as_deref().and_then(|k| said(layout, k, lang)) {
                    inner = title;
                }
            }
            MenuKind::Standard(kind) => {
                let (title, lines) = crate::standard::lines_of(kind, lang);
                inner =
                    e.v.label_key
                        .as_deref()
                        .and_then(|k| said(layout, k, lang))
                        .unwrap_or(title);
                out.extend(lines.into_iter().map(|mut l| {
                    l.group.clone_from(&inner);
                    l
                }));
            }
            MenuKind::Separator => {}
        }
        menu_items(layout, &e.v.children, (lang, &inner), out);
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
    menu_items(layout, &doc.menu, (lang, ""), &mut menu);
    let mut notices = vec![Coded::new("host-notice-no-providers")];
    if let Some(name) = crate::style::unknown(doc.style.as_deref()) {
        // said, never silent: the window then uses the style set for the program
        notices.push(Coded::new("host-notice-style-unknown").with("style", name));
    }
    notices.extend(crate::scope_template::notices(layout));
    notices.extend(crate::frame_run::notices(layout));
    // an action of a block that is not drawn is offered to nobody
    let hidden: Vec<&str> = doc
        .pages
        .iter()
        .flat_map(|p| crate::drawn_places::hidden(&p.v))
        .collect();
    let mut actions: Vec<ActionView> = doc
        .actions
        .iter()
        .filter(|a| {
            a.v.at
                .as_ref()
                .is_none_or(|e| !hidden.contains(&e.as_str()))
        })
        .filter_map(|a| match &a.v.target {
            ActionTarget::Command { source, command } => {
                // a message key is kebab case: the dots of the command are dashes
                let key = word_key(command);
                Some(ActionView {
                    source: SourceId::from_layout(*source),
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
                source: SourceId::UNSAID,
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
    // a command bound to a slot (`create` of a select) is the action of that place when no `[[action]]` says it
    let from_binds = crate::bind_actions::from_binds(layout, &actions, &|k| text(layout, k, lang));
    actions.extend(from_binds);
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
        heads: crate::head_words::of(layout, lang),
    }
}

/// Does the action ask the reader first: `confirm` and `choice` do, `none` and no word do not.
fn confirms(word: Option<&Confirm>) -> bool {
    matches!(word, Some(Confirm::Confirm | Confirm::Choice))
}
