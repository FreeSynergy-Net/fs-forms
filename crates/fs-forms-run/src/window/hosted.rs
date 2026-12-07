//! A window whose host answers the standard lines.
//!
//! Pattern: Facade over [`super::window_hosted`].

use std::sync::Arc;

use fs_components_app::{AppError, AppWidget};
use fs_components_mf2::{Mf2Texts, NoDates};
use fs_components_words::Locale;

use crate::clock::SystemClock;
use crate::compose::Composition;
use crate::records::NoRecords;
use crate::settings_open::SettingsOpener;
use crate::style::StyleCell;
use crate::view::View;

/// [`super::app`] whose line `app.settings` opens the settings window with `settings`; `None` keeps it locked.
///
/// # Errors
/// The shell could not be made.
pub fn app_hosted(
    texts: &Mf2Texts,
    locale: &Locale,
    view: &View,
    comp: &Composition,
    settings: Option<Arc<SettingsOpener>>,
) -> Result<AppWidget, AppError> {
    super::window_hosted(
        texts,
        locale,
        view,
        comp,
        Arc::new(NoRecords),
        Arc::new(StyleCell::default()),
        (Arc::new(SystemClock), Arc::new(NoDates), settings),
    )
    .map(|(widget, ..)| widget)
}
