//! Reading a description from disk: a blueprint folder (`scaffold.toml` names the file), a folder of `forms/*.toml`, or one file.
//! The host knows no program: the path decides, nothing is built in. A description that is missing or unreadable is a
//! [`HostError`] that the window shows (`host-error-layout-missing`, `host-error-layout-unreadable`), never an empty window.
//!
//!
//! Next to the program folder there may be frontend places (`frontends/<program>/` of the frontend packages): see `file_places`.
//!
//! Pattern: Adapter (files to the model of `fs-forms-layout`), behind the port `LayoutLink`; over several places it is a Composite
//! (one answer; the places are folders, not a tree).

use std::path::PathBuf;

use fs_forms_layout::{Layout, Limits};
use fs_types::{CommonSets, Surroundings};

use super::file_places::{available, locate};
use crate::error::HostError;
use crate::form_texts::languages_of;
use crate::from_layout::view_for;
use crate::link::LayoutLink;
use crate::view::View;

/// The description at a path.
#[derive(Clone, Debug)]
pub struct FileLink {
    root: PathBuf,
    frontend_places: Vec<PathBuf>,
    around: Surroundings,
    limits: Limits,
}

impl FileLink {
    /// A link to the description at `root`; `lang` is the language of the words of the window (`en` when a text has no twin).
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, lang: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            frontend_places: Vec::new(),
            around: Surroundings::new(languages_of(&lang.into()), CommonSets::default()),
            limits: Limits::declared(),
        }
    }

    /// The surroundings of the window (the reader's languages and the shared sets) instead of the language alone.
    #[must_use]
    pub fn with_surroundings(mut self, around: Surroundings) -> Self {
        self.around = around;
        self
    }

    /// Frontend places beside the program folder (`.../frontends/<program>/`), the first one wins; every one wins over the program
    /// folder. `layout =` of the program's `scaffold.toml` is looked up in each of them, and so is `forms/`. A file hides the file of
    /// the same name in a later place, a frontend id hides the same id in a later place. A place that does not exist holds nothing.
    /// No link inside a place is followed. WHETHER a place may be trusted (owner, rights, the place itself being a link) is the
    /// caller's check. With a single description file as the root the places are not looked at.
    #[must_use]
    pub fn with_frontend_places(mut self, places: impl IntoIterator<Item = PathBuf>) -> Self {
        self.frontend_places.extend(places);
        self
    }

    /// The limits of the instance (its scheme policy included) that every file is checked against; the default is `Limits::declared()`.
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }
}

/// A description that was really loaded: the view, the file it came from and the id it carries.
///
/// Pattern: Value object: the answer of [`FileLink::load`], so a host or a check can say which file it shows.
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The resolved description.
    pub view: View,
    /// The checked description the view was made from (what a host needs besides the view: e.g. the test data it derives from it).
    pub layout: Layout,
    /// The file that was read, relative to the folder the link was made with (for a single file: its file name). A file out of a
    /// frontend place keeps its full path, so a host can say where it came from.
    pub file: PathBuf,
}

impl Loaded {
    /// `frontend <id> from <file>`: the line a host or check logs, from what was loaded and not from what was asked.
    #[must_use]
    pub fn line(&self) -> String {
        let file = self.file.to_string_lossy().replace('\\', "/");
        format!("frontend {} from {file}", self.view.frontend)
    }
}

impl FileLink {
    /// The ids of all frontends the folder and its frontend places describe for `extends`, sorted.
    ///
    /// # Errors
    /// A folder or a description in it could not be read.
    pub fn available(&self, extends: &str) -> Result<Vec<String>, HostError> {
        available(&self.root, &self.frontend_places, &self.limits, extends)
    }

    /// Like `resolve`, but says which file was loaded.
    ///
    /// # Errors
    /// The same as `resolve`; a `frontend` that no description carries is `frontend-unknown` with the ids that exist.
    pub fn load(&self, extends: &str, frontend: &str) -> Result<Loaded, HostError> {
        let (file, layout) = self.locate(extends, frontend)?;
        // a single file is its own root: strip_prefix then leaves nothing, so the name of the file is taken
        let file = match file.strip_prefix(&self.root) {
            Ok(rel) if rel.as_os_str().is_empty() => {
                file.file_name().map_or_else(|| file.clone(), PathBuf::from)
            }
            Ok(rel) => rel.to_path_buf(),
            Err(_) => file,
        };
        let mut view = view_for(&layout, &self.around);
        view.title = crate::title_word::fill_program(&view.title, extends);
        Ok(Loaded { view, layout, file })
    }
}

impl FileLink {
    fn locate(&self, extends: &str, frontend: &str) -> Result<(PathBuf, Layout), HostError> {
        locate(
            &self.root,
            &self.frontend_places,
            &self.limits,
            extends,
            frontend,
        )
    }
}

impl LayoutLink for FileLink {
    fn resolve(&self, extends: &str, frontend: &str) -> Result<View, HostError> {
        let (_file, layout) = self.locate(extends, frontend)?;
        let mut view = view_for(&layout, &self.around);
        view.title = crate::title_word::fill_program(&view.title, extends);
        Ok(view)
    }
}
