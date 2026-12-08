//! The settings window of the CALLING program: the description `net.freesynergy.Settings/settings` (installed by the host, never a copy
//! built in) drawn READ ONLY with the settings of that one program. This crate filters by the owner itself, whatever the host answers;
//! a name that is no program name shows nothing.
//!
//! What only the host knows comes through [`SettingsPort`]: the program's name, where the installed description is, who answers
//! `app.settings`. The window is opened through [`Surfaces`]; one per opener, a second choice while it is open does nothing.
//!
//! Pattern: Port (`SettingsPort`) with a Factory ([`SettingsOpener`]: parts in, window out).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_app::AppWidget;
use fs_components_commands::standard::SETTINGS;
use fs_components_words::Locale;
use fs_forms_layout::FrontendKey;
use fs_settings::{Owner, OwnerKind};
use fs_types::{CommonSets, Surroundings};

use crate::blocks::Blocks;
use crate::compose::compose;
use crate::file::FileLink;
use crate::form_texts::{Reader, languages_of};
use crate::owner_filter::OwnerFilter;
use crate::records::Records;
use crate::settings_list::{SettingsAsk, SettingsSources, words_of};
use crate::sources::Sources;
use crate::view::{Coded, View};
use crate::window_owner::host::Surfaces;
use crate::words::words;

/// The program and frontend of the description that is opened.
const EXTENDS: &str = "net.freesynergy.Settings";
const FRONTEND: &str = "settings";

/// What the host knows about the settings of the program of a window.
#[non_exhaustive]
#[derive(Clone)]
pub struct SettingsParts {
    /// The package name of the calling program (`[program] name`): the owner `program.<name>`.
    pub program: String,
    /// The installed description of the settings window: the file, or a folder that holds it.
    pub description: PathBuf,
    /// The frontend places beside it ([`FileLink::with_frontend_places`]), checked by the host.
    pub frontend_places: Vec<PathBuf>,
    /// Who answers `app.settings`.
    pub ask: Arc<dyn SettingsAsk>,
}

impl SettingsParts {
    /// The parts without frontend places.
    pub fn new(
        program: impl Into<String>,
        description: impl Into<PathBuf>,
        ask: Arc<dyn SettingsAsk>,
    ) -> Self {
        Self {
            program: program.into(),
            description: description.into(),
            frontend_places: Vec::new(),
            ask,
        }
    }
}

/// Pattern: Port: the host side of the settings window.
pub trait SettingsPort: Send + Sync {
    /// Asked every time the person opens the settings, so what was installed meanwhile is seen.
    ///
    /// # Errors
    /// The code that says why there is no settings window (shown in the status line).
    fn settings(&self) -> Result<SettingsParts, Coded>;
}

/// Opens the settings window of one program.
pub struct SettingsOpener {
    caller: String,
    locale: Locale,
    port: Arc<dyn SettingsPort>,
    surfaces: Arc<dyn Surfaces>,
    open: Arc<AtomicBool>,
}

impl SettingsOpener {
    /// For the program with the `AppStream` id `caller`.
    pub fn new(
        caller: impl Into<String>,
        locale: Locale,
        port: Arc<dyn SettingsPort>,
        surfaces: Arc<dyn Surfaces>,
    ) -> Self {
        Self {
            caller: caller.into(),
            locale,
            port,
            surfaces,
            open: Arc::default(),
        }
    }

    /// What the window shows: the description worded for the calling program, and its rows.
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
        let owner = match Owner::new(OwnerKind::Program, &parts.program) {
            Ok(owner) => OwnerFilter::Owner(owner),
            Err(_) => OwnerFilter::Many(Vec::new()),
        };
        let mut view = loaded.view;
        let around = Surroundings::new(languages_of(&lang), CommonSets::default());
        let reader = Reader::new(&loaded.layout, &around);
        if let Some(title) = reader.said("settings-title-program") {
            view.title = crate::title_word::fill_program(&title, &self.caller);
        }
        if let Some(none) = reader.said("settings-empty-text-program") {
            for place in view.places_mut() {
                if place.block == "empty-state" {
                    place.title = Some(none.clone());
                }
            }
        }
        view.menu.retain(|m| m.id != SETTINGS); // no settings inside the settings
        view.providers_connected();
        let ask = parts.ask;
        let sources =
            SettingsSources::new(move || ask.ask(), words_of(&loaded.layout, &lang)).only(owner);
        let range = view.sources.first().cloned().unwrap_or_default();
        let records = sources.connect(&range, None, Path::new(""))?;
        Ok((view, records))
    }

    fn window(&self) -> Result<AppWidget, Coded> {
        let (view, records) = self.page()?;
        let comp = compose(&view, &Blocks);
        crate::window::app_with(&words(&self.locale), &self.locale, &view, &comp, records)
            .map_err(|e| Coded::new("host-notice-window-failed").with("cause", e.to_string()))
    }

    /// Opens the window; nothing happens while it is open.
    ///
    /// # Errors
    /// As [`SettingsOpener::page`], or `host-notice-window-failed`.
    pub fn open(&self) -> Result<(), Coded> {
        if self.open.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let open = Arc::clone(&self.open);
        let shown = self.window().and_then(|app| {
            self.surfaces
                .show(app, Box::new(move || open.store(false, Ordering::SeqCst)))
        });
        if shown.is_err() {
            self.open.store(false, Ordering::SeqCst);
        }
        shown
    }
}
