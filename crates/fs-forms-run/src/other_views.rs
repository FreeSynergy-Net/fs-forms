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
    let Some(at) = view.menu.iter().rposition(MenuItem::is_view) else {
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
    fn another_frontend_is_a_locked_line_below_the_views() {
        let calendar = include_str!("../../../forms/calendar/calendar.toml");
        let dir = std::env::temp_dir().join(format!("fs-forms-other-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join("calendar.toml"), calendar).expect("write");
        let other = calendar.replace("id = \"calendar\"", "id = \"dispatch\"");
        std::fs::write(dir.join("dispatch.toml"), other).expect("write");
        let extends = "net.freesynergy.Calendars";
        let mut view = FileLink::new(&dir, "en")
            .load(extends, "calendar")
            .expect("calendar")
            .view;
        super::add(&mut view, (&dir, &[]), (extends, "en"));
        std::fs::remove_dir_all(&dir).expect("clean");
        let others: Vec<(&str, MenuState)> = view
            .menu
            .iter()
            .filter(|m| m.id.starts_with("other-view-"))
            .map(|m| (m.id.as_str(), m.state))
            .collect();
        assert_eq!(others, [("other-view-dispatch", MenuState::Coming)]);
    }
}
