//! The standard lines of every program (ADR 0065): what `kind = "standard-program"` and `kind = "standard-help"` of a description stand
//! for. Ids, words, symbols and shortcuts are those of `fs-components-commands` (`standard_commands()`); only Ctrl+, is added here,
//! the command of the settings carries none there yet.
//!
//! Pattern: Registry of Strategies: one object per line behind the trait [`Standard`], listed in [`LINES`]; a new line is a new object,
//! no `match` over ids.

use fs_components_app::{AppWidget, Menu, MenuEntry, Status, key_names, shell_words};
use fs_components_commands::standard::{ABOUT, HELP, QUIT, SETTINGS};
use fs_components_commands::{
    Command, CommandId, Commands, FocusContext, Keymap, Platform, Shortcut, TextKey,
    standard_commands,
};
use fs_components_mf2::Mf2Texts;
use fs_components_words::Locale;
use fs_forms_layout::MenuStandard;

use crate::panel_slot::CLOSE;
use crate::settings_open::SettingsOpener;
use crate::view::{Coded, MenuItem, MenuState};

/// What the host of a window can do behind the standard lines.
#[derive(Clone, Default)]
pub(crate) struct Host<'a> {
    pub settings: Option<&'a SettingsOpener>,
}

/// Pattern: Strategy: one standard line.
pub(crate) trait Standard: Sync {
    /// The command id (`app.*`).
    fn id(&self) -> &'static str;
    /// The entry of a description that brings the line.
    fn kind(&self) -> MenuStandard;
    /// Open, or locked as "not finished yet".
    fn state(&self, _host: &Host<'_>) -> MenuState {
        MenuState::Coming
    }
    /// The shortcut the command model does not have.
    fn extra_shortcut(&self) -> Option<&'static str> {
        None
    }
    /// A click or the shortcut.
    ///
    /// # Errors
    /// The code to say in the status line.
    fn run(&self, _host: &Host<'_>) -> Result<(), Coded> {
        Ok(())
    }
}

struct Settings;

impl Standard for Settings {
    fn id(&self) -> &'static str {
        SETTINGS
    }
    fn kind(&self) -> MenuStandard {
        MenuStandard::Program
    }
    fn state(&self, host: &Host<'_>) -> MenuState {
        if host.settings.is_some() {
            MenuState::Enabled
        } else {
            MenuState::Coming
        }
    }
    fn extra_shortcut(&self) -> Option<&'static str> {
        Some("Primary+,")
    }
    fn run(&self, host: &Host<'_>) -> Result<(), Coded> {
        host.settings.map_or(Ok(()), SettingsOpener::open)
    }
}

/// The shell of `fs-components-app` closes the window itself.
struct Quit;

impl Standard for Quit {
    fn id(&self) -> &'static str {
        QUIT
    }
    fn kind(&self) -> MenuStandard {
        MenuStandard::Program
    }
    fn state(&self, _: &Host<'_>) -> MenuState {
        MenuState::Enabled
    }
}

/// A line nothing answers yet (Null Object).
struct Unbuilt(&'static str, MenuStandard);

impl Standard for Unbuilt {
    fn id(&self) -> &'static str {
        self.0
    }
    fn kind(&self) -> MenuStandard {
        self.1
    }
}

/// The lines, in the order of their menu.
const LINES: &[&dyn Standard] = &[
    &Settings,
    &Quit,
    &Unbuilt(HELP, MenuStandard::Help),
    &Unbuilt(ABOUT, MenuStandard::Help),
];

pub(crate) fn find(id: &str) -> Option<&'static dyn Standard> {
    LINES.iter().copied().find(|l| l.id() == id)
}

fn command(line: &dyn Standard) -> Option<Command> {
    let command = standard_commands()
        .iter()
        .find(|c| c.id.as_str() == line.id())?
        .clone();
    Some(match line.extra_shortcut().map(Shortcut::parse) {
        Some(Ok(key)) => command.shortcut(key),
        _ => command,
    })
}

/// The title of the menu `kind` brings and its lines, in `lang`.
pub(crate) fn lines_of(kind: MenuStandard, lang: &str) -> (String, Vec<MenuItem>) {
    let say = shell_words(&Locale::parse(lang).unwrap_or_else(|_| Locale::english()));
    let title = say(&TextKey::from(match kind {
        MenuStandard::Help => "shell-menu-help",
        MenuStandard::Program => "shell-menu-program",
    }));
    let items = LINES
        .iter()
        .filter(|l| l.kind() == kind)
        .filter_map(|l| {
            let label = say(&command(*l)?.label);
            Some(MenuItem::new(l.id(), &label, l.state(&Host::default())))
        })
        .collect();
    (title, items)
}

/// Opens the lines this `host` answers.
pub(crate) fn offer(menu: &mut [MenuItem], host: &Host<'_>) {
    for item in menu {
        if let Some(line) = find(&item.id) {
            item.state = line.state(host);
        }
    }
}

/// Symbol and shortcut on the standard lines, the menu of the help at the end of the bar.
pub(crate) fn dress(menus: &mut [Menu], locale: &Locale) {
    let (platform, names) = (Platform::current(), key_names(locale));
    for entry in menus.iter_mut().flat_map(|m| m.entries.iter_mut()) {
        let Some(command) = find(&entry.id).and_then(command) else {
            continue;
        };
        let mut dressed: MenuEntry = entry.clone();
        if let Some(icon) = &command.icon {
            dressed = dressed.icon(icon);
        }
        if let Some(first) = command.shortcuts.first().filter(|_| !entry.disabled) {
            let shown = first.display(platform, &names);
            dressed = dressed.shortcut(shown, first.aria_resolved(platform));
        }
        *entry = dressed;
    }
    menus.sort_by_key(|m| {
        m.entries
            .iter()
            .any(|e| find(&e.id).is_some_and(|l| l.kind() == MenuStandard::Help))
    });
}

/// Answers a standard line (a refusal goes to the status line of `app`); `false`: `id` is none.
pub(crate) fn run(
    id: &str,
    settings: Option<&SettingsOpener>,
    (app, texts): (&AppWidget, &Mf2Texts),
) -> bool {
    let Some(line) = find(id) else {
        return false;
    };
    if let Err(why) = line.run(&Host { settings }) {
        app.set_status(Some(Status::Problem(crate::parts::line(texts, &why))));
    }
    true
}

/// The key that closes the panel opened last; it is no line of a menu.
fn close_panel() -> Option<Command> {
    let key = Shortcut::parse("Escape").ok()?;
    Some(Command::new(CLOSE, "host-panel-close").shortcut(key))
}

/// `base`, the shortcuts of the standard lines that are open in `menus` and Escape for the panels (not while typing).
pub(crate) fn keymap(base: Commands, menus: &[Menu], platform: Platform) -> Keymap {
    let commands = menus
        .iter()
        .flat_map(|m| &m.entries)
        .filter(|e| !e.disabled)
        .filter_map(|e| find(&e.id).and_then(command))
        .chain(close_panel())
        .fold(base, Commands::with);
    Keymap::from_commands(&commands, platform).only_in(&CommandId::new(CLOSE), FocusContext::Global)
}
