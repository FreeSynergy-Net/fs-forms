//! The menus of a window as data: the menu of the program (what its description says) and the menu `View` with one radio line per
//! frontend of the program (the rows come from the catalog, [`FrontendRow`] of `fs-components-commands`; the line of the chosen one
//! is on). Nothing is drawn here: the shell of `fs-components-app` draws what these lines say.
//!
//! The view lines of the description (`kind = "view"`, one per `[[view]]`) are lines of the menu `View` of the host, not a second
//! menu of the same name: the one title holds them first, one of them ticked (the view shown, `window_views`; a click shows another
//! one in the same window), then, after a separator, the frontends: real other surfaces, never another view of the same records.
//!
//! Pattern: Builder (data in, menu model out); the id of a line is the id of its command (`layout.frontend.<frontend>`), so a click
//! reaches the owner as the command `layout.frontend`.

use fs_components_app::{Menu, MenuEntry};
use fs_components_commands::{FRONTEND, FrontendRow, frontend_line_id};
use fs_components_mf2::Mf2Texts;

use crate::menu_run::{Click, Missing};
use crate::view::{MenuItem, MenuState, View};
use crate::window_views::WindowViews;

fn menu_entry(
    texts: &Mf2Texts,
    item: &MenuItem,
    missing: Option<&Missing>,
    views: &WindowViews,
) -> Option<MenuEntry> {
    match item.state {
        MenuState::Hidden => None, // rights come before "coming": a command she may not run is not shown at all
        // one radio line per view of the window: the one shown is ticked
        MenuState::Enabled if item.is_view() => {
            Some(MenuEntry::new(&item.id, &item.label).radio(views.ticked(&item.id)))
        }
        MenuState::Enabled => Some(MenuEntry::new(&item.id, &item.label)),
        // only a choice is missing: the line keeps its word and says what to choose, it is not "coming"
        MenuState::Coming if missing.is_some() => missing
            .map(|m| MenuEntry::new(&item.id, &item.label).disabled_because(m.sentence(texts))),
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
/// can run (`None`: nothing, every command line stays `Coming`). Empty when no line is to be shown. The view lines stand in their group
/// here (a window without frontends has no menu `View` of the host); [`menus_of`] puts them into that menu instead.
pub(crate) fn program_menus(texts: &Mf2Texts, view: &View, click: Option<&Click>) -> Vec<Menu> {
    split_menus(texts, view, click, false).0
}

/// The menus of the program and, apart, the view lines (`apart`: they are not in a group but the second part of the result).
fn split_menus(
    texts: &Mf2Texts,
    view: &View,
    click: Option<&Click>,
    apart: bool,
) -> (Vec<Menu>, Vec<MenuEntry>) {
    let mut groups: Vec<(String, Vec<MenuEntry>)> = Vec::new();
    let mut views = Vec::new();
    let window = click.map_or_else(|| WindowViews::of(view), |c| c.ctx.views.clone());
    for item in crate::menu_run::resolved(view, click) {
        let missing = click.and_then(|c| crate::menu_run::missing(view, c, &item));
        let Some(entry) = menu_entry(texts, &item, missing.as_ref(), &window) else {
            continue;
        };
        if apart && item.is_view() {
            views.push(entry);
            continue;
        }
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
    let menus = groups
        .into_iter()
        .map(|(title, entries)| Menu::new(title, entries))
        .collect();
    (menus, views)
}

/// The prefix of the id of a frontend line: what follows is the name of the frontend.
pub(crate) fn line_prefix() -> String {
    format!("{FRONTEND}.")
}

/// The menu `View`: the view lines of the description first, then a separator and one radio line per row, the row `chosen` on.
/// Fewer than two rows is no choice: no lines of frontends (the menu stays when the description has a view line).
pub(crate) fn frontend_menu(
    texts: &Mf2Texts,
    (lines, rows): (Vec<MenuEntry>, &[FrontendRow]),
    chosen: &str,
) -> Option<Menu> {
    if rows.len() < 2 {
        return (!lines.is_empty()).then(|| Menu::new(texts.plain("host-menu-view"), lines));
    }
    let mut entries = lines;
    if !entries.is_empty() {
        entries.push(MenuEntry::separator());
    }
    let frontends = rows
        .iter()
        .map(|r| MenuEntry::new(frontend_line_id(r).as_str(), &r.id).radio(r.id == chosen));
    entries.extend(frontends);
    Some(Menu::new(texts.plain("host-menu-view"), entries))
}

/// The menus of the program with the menu "Edit" of the host (undo, redo): ONE title is one menu. A description that has a menu of
/// the same name gets the lines of the host on top of its own, at its place in the bar; else the host's menu follows the program's.
pub(crate) fn with_edit(mut menus: Vec<Menu>, edit: Menu) -> Vec<Menu> {
    match menus.iter_mut().find(|m| m.label == edit.label) {
        Some(own) => {
            let lines = std::mem::take(&mut own.entries);
            own.entries = edit.entries;
            own.entries.push(MenuEntry::separator());
            own.entries.extend(lines);
        }
        None => menus.push(edit),
    }
    menus
}

/// The menus of a window, in the order of the title bar: the program's (one or more), "Edit" (undo, redo), "View".
pub(crate) fn menus_of(
    texts: &Mf2Texts,
    view: &View,
    rows: &[FrontendRow],
    chosen: &str,
    (edit, click): (Menu, Option<&Click>),
) -> Vec<Menu> {
    let (menus, mut lines) = split_menus(texts, view, click, true);
    // a description without views ticks the line of what it draws; beside a choice of frontends the chosen one is the only tick,
    // so that line is only shown
    if rows.len() > 1 && !WindowViews::of(view).any() {
        for line in lines.iter_mut().filter(|l| l.checked) {
            *line = MenuEntry::new(line.id.clone(), line.label.clone())
                .radio(false)
                .disabled();
        }
    }
    with_edit(menus, edit)
        .into_iter()
        .chain(frontend_menu(texts, (lines, rows), chosen))
        .collect()
}

#[cfg(test)]
mod tests {
    use fs_components_app::{Menu, MenuEntry};

    use super::with_edit;

    fn menu(label: &str, ids: &[&str]) -> Menu {
        let entries = ids.iter().map(|i| MenuEntry::new(*i, *i)).collect();
        Menu::new(label, entries)
    }

    fn lines(menus: &[Menu]) -> Vec<(&str, Vec<&str>)> {
        menus
            .iter()
            .map(|m| {
                let ids = m.entries.iter().map(|e| e.id.as_str()).collect();
                (m.label.as_str(), ids)
            })
            .collect()
    }

    #[test]
    fn a_menu_edit_of_the_description_and_the_host_s_are_one() {
        let program = vec![
            menu("Program", &["quit"]),
            menu("Edit", &["create"]),
            menu("View", &[]),
        ];
        let all = with_edit(program, menu("Edit", &["undo", "redo"]));
        assert_eq!(
            lines(&all),
            [
                ("Program", vec!["quit"]),
                ("Edit", vec!["undo", "redo", "", "create"]),
                ("View", vec![]),
            ]
        );
    }

    #[test]
    fn without_one_the_host_s_menu_follows() {
        let all = with_edit(vec![menu("Program", &[])], menu("Edit", &["undo"]));
        assert_eq!(lines(&all), [("Program", vec![]), ("Edit", vec!["undo"])]);
    }
}
