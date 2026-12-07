//! The settings of the CALLING program: the description `net.freesynergy.Settings/settings` (installed by the host, never a copy
//! built in) drawn READ ONLY with the settings of that one program. This crate filters by the owner itself, whatever the host answers;
//! a name that is no program name shows nothing.
//!
//! What only the host knows comes through [`SettingsPort`]: the program's name, where the installed description is, who answers
//! `app.settings`. Where the form appears is the injected [`FormPlace`]; one per opener, never a second one while it is open: choosing
//! it again closes it where the place can (a panel; a window of its own stays, the person closes it).
//!
//! Pattern: Port (`SettingsPort`) with a Factory ([`SettingsOpener`]: parts in, opened form out).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_commands::standard::SETTINGS;
use fs_components_words::Locale;
use fs_forms_layout::FrontendKey;
use fs_settings::{Owner, OwnerKind};

use crate::blocks::Blocks;
use crate::compose::compose;
use crate::file::FileLink;
use crate::form_place::{FormPlace, OpenedForm};
use crate::from_layout::said;
use crate::owner_filter::OwnerFilter;
use crate::records::Records;
use crate::settings_list::{SettingsAsk, SettingsSources, words_of};
use crate::sources::Sources;
use crate::view::{Coded, View};
use crate::window_owner::WindowId;

/// The program and frontend of the description that is opened.
const EXTENDS: &str = "net.freesynergy.Settings";
const FRONTEND: &str = "settings";

/// What the host knows about the settings of the program of a window.
#[non_exhaustive]
#[derive(Clone)]
pub struct SettingsParts {
    /// The package name of the calling program (`[program] name`): the owner `program.<name>`.
    pub program: String,
    /// The installed description of the settings: the file, or a folder that holds it.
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

/// Pattern: Port: the host side of the settings.
pub trait SettingsPort: Send + Sync {
    /// Asked every time the person opens the settings, so what was installed meanwhile is seen.
    ///
    /// # Errors
    /// The code that says why there are no settings (shown in the status line).
    fn settings(&self) -> Result<SettingsParts, Coded>;
}

/// Opens the settings of one program.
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
        if let Some(title) = said(&loaded.layout, "settings-title-program", &lang) {
            view.title = crate::title_word::fill_program(&title, &self.caller);
        }
        if let Some(none) = said(&loaded.layout, "settings-empty-text-program", &lang) {
            for place in view.pages.iter_mut().flat_map(|p| &mut p.places) {
                if place.block == "empty-state" {
                    place.title = Some(none.clone());
                }
            }
        }
        view.menu.retain(|m| m.id != SETTINGS); // no settings inside the settings
        view.notices
            .retain(|n| n.code != "host-notice-no-providers");
        let ask = parts.ask;
        let sources =
            SettingsSources::new(move || ask.ask(), words_of(&loaded.layout, &lang)).only(owner);
        let range = view.sources.first().cloned().unwrap_or_default();
        let records = sources.connect(&range, None, Path::new(""))?;
        Ok((view, records))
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
