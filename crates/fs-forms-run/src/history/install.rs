//! Putting the menus and the one handler into a window ([`Edit::install`]) and the hook that runs after every accepted write.
//!
//! Pattern: Observer (the hook of [`crate::AfterWrite`] is the one observer of the gate). After an accepted write the lines are set
//! again AND the window is woken: the sources behind its blocks (the options of a `select`, the rows of a board) are read again
//! on the next build, so what the module wrote shows at once, not at the next click.

use std::sync::PoisonError;

use fs_components_app::{AppError, AppWidget, shell_words};
use fs_components_commands::standard::{REDO, UNDO};
use fs_components_commands::{CommandId, FocusContext, Platform, TextKey};

use super::{Edit, commands};
use crate::after_write::AfterWrite;

impl Edit {
    /// Puts the menus, the one handler and the shortcuts into `app` (call again to refresh the locked lines) and sets the hook
    /// [`Edit::after`]: after every accepted write of the board the lines are set again, so "Undo" is open after a card was moved, and
    /// the window is woken so it draws the records of the module as they are now.
    ///
    /// # Errors
    /// [`AppError::DuplicateMenuEntry`] when two lines share an id; nothing changes then.
    pub fn install(&self, app: &AppWidget) -> Result<(), AppError> {
        *self.app.lock().unwrap_or_else(PoisonError::into_inner) = Some(app.clone());
        self.menus_into(app)?;
        // the hook holds a copy with a hook of its own that nobody sets (no cycle hook - copy - hook)
        let again = Self {
            after: AfterWrite::default(),
            ..self.clone()
        };
        self.after.set(move || {
            let app = again
                .app
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            if let Some(app) = app {
                // a failure to refresh leaves the old lines; the write itself is done
                let _ = again.menus_into(&app);
                // the records changed (a record deleted, a board renamed): build again, the mounts read their source anew
                again.repaint.wake();
                // the reading after the write failed: the board shows the old state, the status line says so (never silent)
                // and a later good reading takes the notice back (only this one)
                let texts = crate::words::words(&again.locale);
                crate::status::follow_stale(&app, &texts, again.records.stale().as_deref());
            }
        });
        Ok(())
    }

    pub(super) fn menus_into(&self, app: &AppWidget) -> Result<(), AppError> {
        let mut menus = (self.menus)();
        crate::standard::dress(&mut menus, &self.locale);
        let platform = Platform::current();
        // undo and redo keep their own rule (not in a text field); the open standard lines come on top
        let map = crate::standard::keymap(commands(), &menus, platform);
        let map = [UNDO, REDO]
            .into_iter()
            .map(CommandId::new)
            .fold(map, |map, id| map.only_in(&id, FocusContext::Global));
        app.set_menus(menus, self.handler())?;
        let say = shell_words(&self.locale);
        app.set_shortcuts(map, move |key: &TextKey| say(key), self.locale.clone());
        Ok(())
    }
}
