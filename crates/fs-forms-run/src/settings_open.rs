//! The settings page: the description `net.freesynergy.Settings/settings` (installed by the host, never a copy
//! built in) with the records of the settings module, read and written like every module form, showing the settings its [`SettingsReach`]
//! covers. This crate filters by the owners itself, whatever the host serves; inside a program nothing can be changed.
//!
//! What only the host knows comes through [`SettingsPort`]: the reach of the page, where the installed description is, who answers
//! the contract of the description ([`Sources`]). Where the form appears is the injected [`FormPlace`]; one per opener, never a second one while it is open: choosing
//! it again closes it where the place can (a panel; a window of its own stays, the person closes it).
//!
//! Pattern: Port (`SettingsPort`) with a Factory ([`SettingsOpener`]: parts in, opened form out).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_commands::standard::SETTINGS;
use fs_components_words::Locale;
use fs_forms_layout::FrontendKey;

use crate::blocks::Blocks;
use crate::compose::compose;
use crate::file::FileLink;
use crate::form_place::{FormPlace, OpenedForm};
use crate::records::Records;
use crate::settings_reach::SettingsReach;
use crate::settings_records::SettingsRecords;
use crate::sources::Sources;
use crate::view::{Coded, View};
use crate::window_owner::WindowId;

/// The program and frontend of the description that is opened.
const EXTENDS: &str = "net.freesynergy.Settings";
const FRONTEND: &str = "settings";

/// What the host knows about the settings page of a window.
#[non_exhaustive]
#[derive(Clone)]
pub struct SettingsParts {
    /// Whose settings the page shows, where a change goes and which words name it.
    pub reach: SettingsReach,
    /// The installed description of the settings: the file, or a folder that holds it.
    pub description: PathBuf,
    /// The frontend places beside it ([`FileLink::with_frontend_places`]), checked by the host.
    pub frontend_places: Vec<PathBuf>,
    /// Who connects the contract `settings` of the description to the settings module.
    pub sources: Arc<dyn Sources>,
}

impl SettingsParts {
    /// The parts without frontend places.
    pub fn new(
        reach: SettingsReach,
        description: impl Into<PathBuf>,
        sources: Arc<dyn Sources>,
    ) -> Self {
        Self {
            reach,
            description: description.into(),
            frontend_places: Vec::new(),
            sources,
        }
    }
}

/// Pattern: Port: the host side of the settings.
pub trait SettingsPort: Send + Sync {
    /// Asked every time the person opens the settings, so what was installed meanwhile is seen.
    ///
    /// # Errors
    /// The code that says why there are no settings (shown in the status line).
    fn settings(&self) -> Result<SettingsParts, Coded>;
}

/// Opens the settings page of one window.
pub struct SettingsOpener {
    caller: String,
    locale: Locale,
    port: Arc<dyn SettingsPort>,
    place: Arc<dyn FormPlace>,
    open: Arc<AtomicBool>,
}

impl SettingsOpener {
    /// For the program with the `AppStream` id `caller`.
    pub fn new(
        caller: impl Into<String>,
        locale: Locale,
        port: Arc<dyn SettingsPort>,
        place: Arc<dyn FormPlace>,
    ) -> Self {
        Self {
            caller: caller.into(),
            locale,
            port,
            place,
            open: Arc::default(),
        }
    }

    /// What the window shows: the description worded for its reach, and the rows of that reach.
    ///
    /// # Errors
    /// The code of the host, of a description that is not there, or of the source.
    pub fn page(&self) -> Result<(View, Arc<dyn Records>), Coded> {
        let parts = self.port.settings()?;
        let lang = self.locale.primary().to_owned();
        let loaded = FileLink::new(&parts.description, lang.clone())
            .with_frontend_places(parts.frontend_places.clone())
            .load(EXTENDS, FRONTEND)
            .map_err(|e| {
                let key = FrontendKey {
                    extends: EXTENDS.to_owned(),
                    frontend: FRONTEND.to_owned(),
                };
                eprintln!("fs-forms-run: {e}");
                Coded::new("host-notice-frontend-missing")
                    .with("extends", key.extends)
                    .with("frontend", key.frontend)
            })?;
        let mut view = loaded.view;
        parts
            .reach
            .word(&mut view, &loaded.layout, &lang, &self.caller);
        view.menu.retain(|m| m.id != SETTINGS); // no settings inside the settings
        parts.reach.rule().keep(&mut view.actions);
        view.providers_connected();
        let running = std::env::current_exe().unwrap_or_default();
        let records = parts
            .sources
            .connect_wanted(&view.wants_or_ranges(), None, &running)?;
        let records = SettingsRecords::new(records, parts.reach, Some(&loaded.layout), &lang);
        Ok((view, Arc::new(records)))
    }

    fn opened(&self) -> Result<OpenedForm, Coded> {
        let (view, records) = self.page()?;
        let composition = compose(&view, &Blocks);
        Ok(OpenedForm {
            view,
            composition,
            records,
        })
    }

    /// Opens the settings in the place of this opener; while they are open it asks the place to close them.
    ///
    /// # Errors
    /// As [`SettingsOpener::page`], or the code of the place that could not show them.
    pub fn open(&self) -> Result<(), Coded> {
        let key = WindowId::of(&self.caller, FRONTEND);
        if self.open.swap(true, Ordering::SeqCst) {
            self.place.close(&key); // its `on_closed` frees the flag
            return Ok(());
        }
        let open = Arc::clone(&self.open);
        let shown = self.opened().and_then(|opened| {
            let head = opened.view.title.clone();
            let closed = Box::new(move || open.store(false, Ordering::SeqCst));
            self.place.show(&key, &head, opened, closed)
        });
        if shown.is_err() {
            self.open.store(false, Ordering::SeqCst);
        }
        shown
    }
}
