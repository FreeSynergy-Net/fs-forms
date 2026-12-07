//! The other frontends of a program as lines of the menu that holds the view of the open one, so the person sees that they exist (the
//! timeline of a calendar). A window made from files cannot change its frontend yet (only the window owner, `HostWindows`, can), so
//! each line is locked and says "not finished yet"; the starter's `--frontend ID` opens one.
//!
//! Pattern: Null Object (a line that stands for a command that does not exist yet).

use std::path::{Path, PathBuf};

use crate::file::FileLink;
use crate::view::{MenuItem, MenuState, View};

/// Adds one locked line per other frontend of `extends`, named by its title, below the view line of the description. A description
/// without a view line gets none (it has no menu for them), a frontend that cannot be read is left out (it says why when opened).
pub(crate) fn add(
    view: &mut View,
    (root, places): (&Path, &[PathBuf]),
    (extends, lang): (&str, &str),
) {
    let Some(at) = view.menu.iter().rposition(|m| m.command.is_none()) else {
        return;
    };
    let group = view.menu[at].group.clone();
    let files = FileLink::new(root, lang.to_owned()).with_frontend_places(places.to_vec());
    let Ok(ids) = files.available(extends) else {
        return;
    };
    let lines: Vec<MenuItem> = ids
        .iter()
        .filter(|id| **id != view.frontend)
        .filter_map(|id| {
            let title = files.load(extends, id).ok()?.view.title;
            let mut line = MenuItem::new(&format!("other-view-{id}"), &title, MenuState::Coming);
            line.group.clone_from(&group);
            Some(line)
        })
        .collect();
    view.menu.splice(at + 1..=at, lines);
}

#[cfg(test)]
mod tests {
    use crate::file::FileLink;
    use crate::view::MenuState;

    #[test]
    fn the_month_lists_the_timeline_as_a_locked_line_below_its_view() {
        let dir = std::path::PathBuf::from(format!(
            "{}/../../forms/calendar",
            env!("CARGO_MANIFEST_DIR")
        ));
        let extends = "net.freesynergy.Calendars";
        let mut view = FileLink::new(&dir, "en")
            .load(extends, "calendar-month")
            .expect("month")
            .view;
        super::add(&mut view, (&dir, &[]), (extends, "en"));
        let group = view
            .menu
            .iter()
            .find(|m| m.label == "Month")
            .expect("the view line")
            .group
            .clone();
        let others: Vec<(&str, MenuState)> = view
            .menu
            .iter()
            .filter(|m| m.id.starts_with("other-view-") && m.group == group)
            .map(|m| (m.id.as_str(), m.state))
            .collect();
        assert_eq!(
            others,
            [
                ("other-view-calendar-agenda", MenuState::Coming),
                ("other-view-calendar-gantt", MenuState::Coming),
                ("other-view-calendar-week", MenuState::Coming),
            ]
        );
    }
}
