//! A window whose host answers the standard lines, and what such a window gets from around it.
//!
//! Pattern: Facade over [`super::window_hosted`].

use std::sync::Arc;

use fs_components_app::{AppError, AppWidget};
use fs_components_mf2::{DateData, Mf2Texts, NoDates};
use fs_components_words::Locale;

use crate::clock::{Clock, SystemClock};
use crate::compose::Composition;
use crate::panel_slot::PanelSlot;
use crate::records::NoRecords;
use crate::settings_open::SettingsOpener;
use crate::style::StyleCell;
use crate::view::View;

/// What a window gets from around it: its clock, the date data, the way to the settings and the slot of its panels.
pub(crate) type Around = (
    Arc<dyn Clock>,
    Arc<dyn DateData>,
    Option<Arc<SettingsOpener>>,
    Arc<PanelSlot>,
);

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
        (
            Arc::new(SystemClock),
            Arc::new(NoDates),
            settings,
            Arc::default(),
        ),
    )
    .map(|(widget, ..)| widget)
}
