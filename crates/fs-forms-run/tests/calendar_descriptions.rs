//! The four calendar descriptions (C-F1 month, C-F2 week, C-F3 agenda, C-F4 timeline) read with the exchange reader and checked against
//! the REAL block catalog of this build (places, takes, counts, slots), and the source they name is the MODULE `event` (the contract
//! name is the module name, as `person` for the people descriptions), never the old contract name `events`.
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::Limits;
use fs_forms_run::Blocks;

fn dir() -> String {
    format!("{}/../../forms/calendar", env!("CARGO_MANIFEST_DIR"))
}

/// The file names of the descriptions (sorted).
fn files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .expect("forms/calendar")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    names.sort();
    names
}

#[test]
fn there_are_four_calendar_descriptions() {
    assert_eq!(files().len(), 4, "{:?}", files());
}

#[test]
fn every_description_names_the_module_event_as_its_source() {
    for name in files() {
        let path = format!("{}/{name}", dir());
        let text = std::fs::read_to_string(&path).unwrap();
        let doc = read_layout(&mut text.as_bytes(), Path::new(&name), Format::Toml)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let ranges: Vec<&str> = doc.sources.iter().map(|s| s.v.range.as_str()).collect();
        // two sources of the module: 1 = the events, 2 = the calendars (the select)
        assert_eq!(ranges, ["event@>=0.0.1, <0.2.0"; 2], "{name}");
        // the requirement line is the same range (a file that still says `events@` anywhere is the old name)
        assert!(!text.contains("events@"), "{name}: the old contract name");
        assert_eq!(
            text.matches("contract = \"event@>=0.0.1, <0.2.0\"").count(),
            3,
            "{name}"
        );
    }
}

#[test]
fn every_description_reads_and_passes_the_layout_check_of_the_real_catalog() {
    for name in files() {
        let path = format!("{}/{name}", dir());
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let doc = read_layout(&mut text.as_bytes(), Path::new(&name), Format::Toml)
            .unwrap_or_else(|e| panic!("{name}: the exchange reader says {e:?}"));
        if let Err(problems) = doc.check(&Blocks::rules(), &Limits::declared()) {
            panic!("{name}: the layout check says {problems:?}");
        }
    }
}

/// The commands the module `event` declares in its `catalog/commands.json` (fs-module-event 0.1.0, 10 commands incl. calendar.rename/delete/search; read 03.12.2026 from the worktree .scratch/wt-event-020, not yet a tag; branch unreviewed/event-0-2-0 head ddff176, catalog says version 0.1.0).
const EVENT_COMMANDS: [&str; 10] = [
    "event.create",
    "event.update",
    "event.delete",
    "event.get",
    "event.list",
    "event.search",
    "calendar.create",
    "calendar.list",
    "calendar.rename",
    "calendar.delete",
];

#[test]
fn every_bound_command_is_a_command_of_the_module_event() {
    for name in files() {
        let text = std::fs::read_to_string(format!("{}/{name}", dir())).unwrap();
        let lines: Vec<&str> = text
            .lines()
            .filter(|l| l.trim_start().starts_with("command"))
            .collect();
        assert!(
            !lines.is_empty(),
            "{name}: no bound command found (the check would pass on nothing)"
        );
        for line in lines {
            let cmd = line
                .split('=')
                .nth(1)
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            assert!(
                EVENT_COMMANDS.contains(&cmd),
                "{name}: `{cmd}` is not served by the module event"
            );
        }
    }
}

/// The multi-calendar package (03.12.2026): every description chooses the calendar in a `select` over the module's `Calendar` rows (scope `calendars`),
/// has the calendar menu (create, rename and delete on the chosen one), the search entry, and offers "New calendar" in the empty state.
#[test]
fn every_description_manages_several_calendars_and_searches() {
    for name in files() {
        let text = std::fs::read_to_string(format!("{}/{name}", dir())).unwrap();
        for needle in [
            "type = \"Calendar\"\nscope = \"calendars\"",
            "block = \"select\"",
            "command = \"calendar.create\"",
            "command = \"calendar.rename\"\non = \"selected\"",
            "command = \"calendar.delete\"\non = \"selected\"",
            "command = \"event.search\"",
            "at = \"block:",
        ] {
            assert!(
                text.contains(needle),
                "{name}: missing `{}`",
                needle.replace('\n', " / ")
            );
        }
        // the empty database offers "New calendar" (an empty-state action on source 2), not an appointment
        assert!(
            text.contains("trigger = \"activate\"\nsource = 2\ncommand = \"calendar.create\""),
            "{name}: the empty state does not offer the first calendar"
        );
    }
}
