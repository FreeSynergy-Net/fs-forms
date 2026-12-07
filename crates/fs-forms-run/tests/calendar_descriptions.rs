//! The four calendar descriptions (C-F1 month, C-F2 week, C-F3 agenda, C-F4 timeline) read with the exchange reader and checked against
//! the REAL block catalog of this build (places, takes, counts, slots), and the source they name is the MODULE `event` (the contract
//! name is the module name, as `person` for the people descriptions), never the old contract name `events`.
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, SourceScope};
use fs_forms_run::Blocks;
use fs_forms_run::word_key;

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

/// The id a description extends is the `AppStream` id of the program `calendars`, as the manifest of its frontend package says it.
#[test]
fn every_description_extends_the_program_calendars() {
    for name in files() {
        assert_eq!(
            read(&name).key.extends,
            "net.freesynergy.Calendars",
            "{name}"
        );
    }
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
        assert_eq!(ranges, ["event@>=0.1.0, <0.2.0"; 2], "{name}");
        // the requirement line is the same range (a file that still says `events@` anywhere is the old name)
        assert!(!text.contains("events@"), "{name}: the old contract name");
        assert_eq!(
            text.matches("contract = \"event@>=0.1.0, <0.2.0\"").count(),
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

/// The commands the module `event` declares in its `catalog/commands.json` (fs-module-event 0.1.0 = tag v0.1.0, 10 commands incl. calendar.rename/delete/search; checked 03.12.2026 with `git show v0.1.0:catalog/commands.json`; the lower bound of the contract is 0.1.0 because 0.0.1 has 3 commands, no type `Calendar` and no form `rows`).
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

/// The multi-calendar package (03.12.2026): every description chooses the calendar in a `select` over the module's `Calendar` rows (scope `calendars`)
/// and has the calendar menu (create, rename and delete on the chosen one). Source 1 stays `all` (the module event knows no other scope for the
/// events yet); `event.search` is NOT in the menu (its answer is a scope the host does not open yet: card).
#[test]
fn every_description_manages_several_calendars() {
    for name in files() {
        let doc = read(&name);
        // source 1 = events, `all`; source 2 = calendars, scope `calendars`
        let scopes: Vec<&str> = doc
            .sources
            .iter()
            .map(|s| s.v.scope.as_ref().map_or("", SourceScope::text))
            .collect();
        assert_eq!(scopes, ["all", "calendars"], "{name}");
        let types: Vec<&str> = doc.sources.iter().map(|s| s.v.data_type.as_str()).collect();
        assert_eq!(types, ["Event", "Calendar"], "{name}");
        // the select sits on a page, reads source 2 and sets the scope `calendars` (a slip in the word would pass the layout check)
        let leaves: Vec<_> = doc.pages.iter().flat_map(|p| p.v.leaves()).collect();
        let selects: Vec<_> = leaves.iter().filter(|l| l.v.block == "select").collect();
        assert_eq!(selects.len(), 1, "{name}: one select");
        let sel = selects[0].v;
        assert_eq!(sel.source, Some(2), "{name}");
        let attr = |n: &str| {
            sel.set
                .iter()
                .find(|a| a.v.name == n)
                .map(|a| a.v.value.as_str())
        };
        assert_eq!(attr("scope"), Some("calendars"), "{name}");
        // the bind of the slot `create` runs `calendar.create` (not `event.create`: that would write an event under the name of a calendar)
        let create: Vec<_> = sel
            .bindings
            .iter()
            .filter(|b| b.v.slot == "create")
            .collect();
        assert_eq!(create.len(), 1, "{name}: the select offers New calendar");
        assert_eq!(
            create[0].v.from,
            fs_forms_layout::BindFrom::Command("calendar.create".into()),
            "{name}: the command of the select bind"
        );
        // the menu: create, rename (selected), delete (selected); no `event.search`
        let mut lines = Vec::new();
        for m in &doc.menu {
            walk(&m.v, &mut lines);
        }
        let find = |c: &str| lines.iter().find(|(cmd, _)| cmd == c);
        assert!(find("calendar.create").is_some(), "{name}");
        for c in ["calendar.rename", "calendar.delete"] {
            assert_eq!(
                find(c).map(|l| l.1.is_some()),
                Some(true),
                "{name}: {c} on = selected"
            );
        }
        assert!(
            find("event.search").is_none(),
            "{name}: event.search is not in the menu"
        );
        // no empty-state button for calendars (the module makes its own calendar at the first start)
        assert!(
            doc.actions
                .iter()
                .all(|a| !format!("{:?}", a.v.target).contains("calendar.")),
            "{name}: no calendar action in the empty state"
        );
        // the empty state of the grid sits at `block:<page>/empty` where there is one
        for l in leaves.iter().filter(|l| l.v.block == "empty-state") {
            assert!(
                l.elem
                    .as_ref()
                    .is_some_and(|e| e.as_str().ends_with("/empty")),
                "{name}"
            );
        }
    }
}

fn read(name: &str) -> fs_forms_layout::LayoutDoc {
    let text = std::fs::read_to_string(format!("{}/{name}", dir())).unwrap();
    read_layout(&mut text.as_bytes(), Path::new(name), Format::Toml)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// (command, `on`) of every command line of a menu, depth first.
fn walk(m: &fs_forms_layout::MenuDoc, out: &mut Vec<(String, Option<()>)>) {
    if let Some((_, c)) = &m.command {
        out.push((c.clone(), m.on.as_ref().map(|_| ())));
    }
    for c in &m.children {
        walk(&c.v, out);
    }
}

/// The words of the command lines of a menu (`calendar.rename` -> `calendar-rename`), depth first.
fn command_words(m: &fs_forms_layout::MenuDoc, out: &mut Vec<String>) {
    out.extend(m.command.iter().map(|(_, c)| word_key(c)));
    for c in &m.children {
        command_words(&c.v, out);
    }
}

/// Every message key a description uses (title, menu labels, view labels via the menu, block title/text, the `what` of a select) has a word
/// in German AND English (a missing language is a hole the layout check does not see).
#[test]
fn every_used_message_key_has_german_and_english_words() {
    fn menu_keys(m: &fs_forms_layout::MenuDoc, out: &mut Vec<String>) {
        out.extend(m.label_key.clone());
        for c in &m.children {
            menu_keys(&c.v, out);
        }
    }
    for name in files() {
        let doc = read(&name);
        let mut keys = vec![doc.title_key.clone()];
        for m in &doc.menu {
            menu_keys(&m.v, &mut keys);
        }
        // a menu line or a bind without a label of its own is worded by its command (`calendar.rename` -> the word `calendar-rename`)
        let mut commands = Vec::new();
        for m in &doc.menu {
            command_words(&m.v, &mut commands);
        }
        for l in doc.pages.iter().flat_map(|p| p.v.leaves()) {
            commands.extend(l.v.bindings.iter().filter_map(|b| match &b.v.from {
                fs_forms_layout::BindFrom::Command(c) => Some(word_key(c)),
                _ => None,
            }));
        }
        assert!(
            commands.iter().any(|c| c == "calendar-rename"),
            "{name}: the check would pass on nothing: {commands:?}"
        );
        keys.extend(commands.into_iter().filter(|c| c.starts_with("calendar-")));
        for l in doc.pages.iter().flat_map(|p| p.v.leaves()) {
            keys.extend(l.v.title_key.clone());
            keys.extend(l.v.text_key.clone());
            keys.extend(
                l.v.set
                    .iter()
                    .filter(|a| a.v.name == "what")
                    .map(|a| a.v.value.clone()),
            );
        }
        assert!(
            keys.len() > 6,
            "{name}: the check would pass on nothing: {keys:?}"
        );
        for key in keys {
            for lang in ["de", "en"] {
                assert!(
                    doc.messages.iter().any(|m| m.v.key == key
                        && m.v.lang == lang
                        && !m.v.message.trim().is_empty()),
                    "{name}: no word `{key}` in {lang}"
                );
            }
        }
    }
}
