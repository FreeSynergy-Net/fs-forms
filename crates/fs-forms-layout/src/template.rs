//! Templates and fills: a template is a stored layout with declared words, a fill names one and gives the words their values.
//!
//! Pattern: Prototype – a template is a checked-in description that [`Template::expand`] copies and fills; the copy is made
//! once at import, not at each use. The templates are found through a Registry ([`Templates`]).

mod expand;
mod fill;

pub use fill::Fill;

use semver::{Version, VersionReq};

use crate::check_text::range_bounds;
use crate::codes::LayoutCode;
use crate::doc::LayoutDoc;
use crate::shim::Coded;
use crate::template_names::{ParamName, TemplateId};

/// One declared word of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamDecl {
    name: ParamName,
    doc: String,
}

impl ParamDecl {
    /// A word and one line that says what to put there.
    #[must_use]
    pub fn new(name: ParamName, doc: String) -> Self {
        Self { name, doc }
    }

    /// The name, written `{name}` in the strings of the template.
    #[must_use]
    pub fn name(&self) -> &ParamName {
        &self.name
    }

    /// The line that says what to put there.
    #[must_use]
    pub fn doc(&self) -> &str {
        &self.doc
    }
}

/// A template: a description whose strings (outside the messages) may carry `{param}`. Its id is the frontend name of the
/// description; the program of the description is empty (a template belongs to no program).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    id: TemplateId,
    doc: LayoutDoc,
    version: Version,
    params: Vec<ParamDecl>,
}

impl Template {
    /// The description with its words, its version and the declared words. A word that is still there after the ops of a fill
    /// must get a value. `None` when the frontend name of `doc` is no [`TemplateId`].
    #[must_use]
    pub fn new(doc: LayoutDoc, version: Version, params: Vec<ParamDecl>) -> Option<Self> {
        Some(Self {
            id: TemplateId::parse(&doc.key.frontend)?,
            doc,
            version,
            params,
        })
    }

    /// The id a fill names in `uses`.
    #[must_use]
    pub fn id(&self) -> &TemplateId {
        &self.id
    }

    /// Does the template declare this word?
    #[must_use]
    pub fn declares(&self, name: &ParamName) -> bool {
        self.params.iter().any(|p| &p.name == name)
    }
}

/// `uses = "manager@>=1.0, <2.0"`: an id and a version range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateRef {
    id: TemplateId,
    range: VersionReq,
}

impl TemplateRef {
    /// Reads the text, in the one spelling of every range of a description ([`range_bounds`]).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bounds = range_bounds(text)?;
        let (_, req) = crate::check_text::split_range(text);
        Some(Self {
            id: TemplateId::parse(bounds.name)?,
            range: VersionReq::parse(req).ok()?,
        })
    }
}

/// Pattern: Registry – finds a template by id and version range.
pub trait Templates {
    /// The newest template with this id inside the range.
    ///
    /// # Errors
    /// `fill-template-unknown` (no template of this id), `fill-template-version` (none in the range).
    fn find(&self, r: &TemplateRef) -> Result<&Template, Coded<LayoutCode>>;
}

/// The registry over a list of templates.
#[derive(Clone, Debug, Default)]
pub struct TemplateRegistry(Vec<Template>);

impl TemplateRegistry {
    /// A registry of these templates.
    #[must_use]
    pub fn new(templates: Vec<Template>) -> Self {
        Self(templates)
    }
}

impl Templates for TemplateRegistry {
    fn find(&self, r: &TemplateRef) -> Result<&Template, Coded<LayoutCode>> {
        let of_id = || self.0.iter().filter(|t| t.id == r.id);
        if let Some(t) = of_id()
            .filter(|t| r.range.matches(&t.version))
            .max_by(|a, b| a.version.cmp(&b.version))
        {
            return Ok(t);
        }
        let found: Vec<String> = of_id().map(|t| t.version.to_string()).collect();
        let coded = if found.is_empty() {
            Coded::new(LayoutCode::FillTemplateUnknown).with("template", &r.id)
        } else {
            Coded::new(LayoutCode::FillTemplateVersion)
                .with("template", &r.id)
                .with("wanted", &r.range)
                .with("found", found.join(" "))
        };
        Err(coded.with("line", 0))
    }
}
