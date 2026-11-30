//! The menus of a window as data: the menu of the program (what its description says) and the menu `View` with one radio line per
//! frontend of the program (the rows come from the catalog, [`FrontendRow`] of `fs-components-commands`; the line of the chosen one
//! is on). Nothing is drawn here: the shell of `fs-components-app` draws what these lines say.
//!
//! Pattern: Builder (data in, menu model out); the id of a line is the id of its command (`layout.frontend.<frontend>`), so a click
//! reaches the owner as the command `layout.frontend`.

use fs_components_app::{Menu, MenuEntry};
use fs_components_commands::{FRONTEND, FrontendRow, frontend_line_id};
use fs_components_mf2::Mf2Texts;

use crate::menu_run::Click;
use crate::view::{MenuItem, MenuState, View};

fn menu_entry(texts: &Mf2Texts, item: &MenuItem) -> Option<MenuEntry> {
    match item.state {
        MenuState::Hidden => None, // rights come before "coming": a command she may not run is not shown at all
        MenuState::Enabled => Some(MenuEntry::new(&item.id, &item.label)),
        // described but nothing behind it: said on the line and in its tooltip, never a line that looks open
        MenuState::Coming => Some(
            MenuEntry::new(
                &item.id,
                format!("{} ({})", item.label, texts.plain("host-menu-coming")),
            )
            .disabled_because(texts.plain(if item.needs_record {
                "host-menu-needs-selection"
            } else {
                "host-menu-coming-why"
            })),
        ),
    }
}

/// The menus of the program, one per title the description gives its lines (`[[menu]]` with a `label`, the words from its
/// `[[message]]`), in the order of the description; the lines of no titled menu go under the word of the host. `click` = what a click
/// can run (`None`: nothing, every line stays `Coming`). Empty when no line is to be shown.
pub(crate) fn program_menus(texts: &Mf2Texts, view: &View, click: Option<&Click>) -> Vec<Menu> {
    let mut groups: Vec<(String, Vec<MenuEntry>)> = Vec::new();
    for item in crate::menu_run::resolved(&view.menu, click) {
        let Some(entry) = menu_entry(texts, &item) else {
            continue;
        };
        let title = if item.group.is_empty() {
            texts.plain("host-title")
        } else {
            item.group.clone()
        };
        match groups.iter_mut().find(|(t, _)| *t == title) {
            Some((_, entries)) => entries.push(entry),
            None => groups.push((title, vec![entry])),
        }
    }
    groups
        .into_iter()
        .map(|(title, entries)| Menu::new(title, entries))
        .collect()
}

/// The prefix of the id of a frontend line: what follows is the name of the frontend.
pub(crate) fn line_prefix() -> String {
    format!("{FRONTEND}.")
}

/// The menu `View`: one radio line per row, the row `chosen` on. Fewer than two rows is no choice: no menu.
pub(crate) fn frontend_menu(texts: &Mf2Texts, rows: &[FrontendRow], chosen: &str) -> Option<Menu> {
    (rows.len() > 1).then(|| {
        let entries = rows
            .iter()
            .map(|r| MenuEntry::new(frontend_line_id(r).as_str(), &r.id).radio(r.id == chosen))
            .collect();
        Menu::new(texts.plain("host-menu-view"), entries)
    })
}

/// The menus of a window, in the order of the title bar: the program's (one or more), "Edit" (undo, redo), "View".
pub(crate) fn menus_of(
    texts: &Mf2Texts,
    view: &View,
    rows: &[FrontendRow],
    chosen: &str,
    (edit, click): (Menu, Option<&Click>),
) -> Vec<Menu> {
    program_menus(texts, view, click)
        .into_iter()
        .chain([edit])
        .chain(frontend_menu(texts, rows, chosen))
        .collect()
}
