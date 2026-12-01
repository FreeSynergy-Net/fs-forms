//! What the description tells a source besides the contracts (the checked layout and its `[sample]` text).
//!
//! Pattern: Parameter object.

use std::path::Path;

use fs_forms_layout::Layout;

/// What the description says that a source may need besides the contracts: the checked description itself, and in it the section
/// `[sample]` as text (as the exchange reader gives it). One value for the one question "what does this window show"; there is no
/// second reader of the file in the host. `None` for a view that came without a description (the socket cannot deliver one yet).
///
/// Pattern: Parameter object (what `connect_sample` is told about the description, so the port can grow without a new argument).
#[derive(Clone, Copy, Debug, Default)]
pub struct Described<'a> {
    layout: Option<&'a Layout>,
    package: Option<&'a Path>,
}

impl<'a> Described<'a> {
    /// The description a view was made from, if there is one.
    #[must_use]
    pub fn of(layout: Option<&'a Layout>) -> Self {
        Self {
            layout,
            package: None,
        }
    }
    /// No description (a view from memory).
    #[must_use]
    pub fn none() -> Self {
        Self {
            layout: None,
            package: None,
        }
    }
    /// The checked description.
    #[must_use]
    pub fn layout(&self) -> Option<&'a Layout> {
        self.layout
    }
    /// The text of `[sample]` (TOML with the top-level key `sample`), `None` when the description has none. It is NOT checked here:
    /// its reader is `fs-forms-testdata`.
    #[must_use]
    pub fn sample(&self) -> Option<&'a str> {
        self.layout.and_then(|l| l.doc().sample.as_deref())
    }
}

impl<'a> Described<'a> {
    /// The folder of the records the package brings (`sample/` next to the description), where the host found one.
    #[must_use]
    pub fn with_package(mut self, dir: Option<&'a Path>) -> Self {
        self.package = dir;
        self
    }
    /// The folder of the records the package brings, if there is one (a type with a file `<Type>.toml` there is served from it).
    #[must_use]
    pub fn package(&self) -> Option<&'a Path> {
        self.package
    }
}

/// The folder `sample/` of the package of the description at `description` (a folder with `scaffold.toml`, a folder with `forms/`, or one
/// description file inside `forms/`); `None` when there is none. One place for the rule, so no host guesses it twice.
#[must_use]
pub fn package_dir(description: &Path) -> Option<std::path::PathBuf> {
    let root = if description.is_dir() {
        description
    } else {
        let parent = description.parent()?;
        if parent.file_name().is_some_and(|n| n == "forms") {
            parent.parent()?
        } else {
            parent
        }
    };
    let dir = root.join("sample");
    dir.is_dir().then_some(dir)
}

/// [`crate::open`] for the description a view came from: the package folder of the records (`sample/`) is found beside the description
/// (`package_dir`) and handed on. The ONE place that wires it, so the host and the tests cannot differ. The folder is taken as it is
/// on disk: a `sample/` that is a link is followed (the files in it are not: a linked file is refused by the reader).
#[must_use]
pub fn open_described(
    c: &crate::Config,
    view: &crate::View,
    layout: Option<&Layout>,
    texts: &fs_components_mf2::Mf2Texts,
    running: &Path,
    sources: &dyn crate::Sources,
) -> crate::Opened {
    let package = c.description.as_deref().and_then(package_dir);
    let described = Described::of(layout).with_package(package.as_deref());
    crate::open(c, view, &described, texts, running, sources)
}
