//! What a question to [`super::Names`] takes and gives.
//!
//! Pattern: Value Object.

use std::num::NonZeroU32;

use fs_components_core::referent::{AskerMark, ReasonWord, Referent, ShownText};
use fs_interfaces::module::{CandidatePage, Named, TargetType};

use crate::view::Coded;

/// The code of a reference that cannot be routed.
const KIND_UNKNOWN: &str = "ref-kind-unknown";

/// The target as a type description says it, read at the edge of the host.
///
/// # Errors
/// `ref-kind-unknown` for an empty one: the field points anywhere and cannot be routed.
pub fn target_of(target: &str) -> Result<TargetType, Coded> {
    TargetType::parse(target).ok_or_else(|| Coded::new(KIND_UNKNOWN))
}

/// What the picker says when these are the unfiltered list of an owner without search: `ref-search-absent` with the owner's
/// reason; `None` for a searched page.
#[must_use]
pub fn listed_notice(page: &CandidatePage) -> Option<Coded> {
    let why = page.listed.as_ref()?;
    Some(Coded::new("ref-search-absent").with("reason", why.as_str()))
}

/// What one reference field may show for one id. Drawn in exactly one place.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Referred {
    /// The owner answered.
    Answer(Named),
    /// Asked, not there yet.
    Pending,
    /// No module of the window owns the type (the catalog can offer one).
    NoOwner,
    /// Two modules of the window own the type: nothing is guessed.
    OwnerTwice,
    /// The owner is declared but cannot be reached now.
    Unreachable,
}

impl Referred {
    /// The code of what is said instead of a name; `None` for a shown name and while it is loading.
    #[must_use]
    pub fn code(&self) -> Option<Coded> {
        let code = match self {
            Self::Answer(Named::Shown { .. }) | Self::Pending => return None,
            Self::Answer(Named::Gone) => "ref-gone",
            // `Named` grows: an answer this reader does not know shows nothing.
            Self::Answer(_) => "ref-not-shown",
            Self::NoOwner => "ref-no-owner",
            Self::OwnerTwice => "ref-owner-twice",
            Self::Unreachable => "host-notice-data-unreachable",
        };
        Some(Coded::new(code))
    }

    /// What may be drawn for it: the one mapping from an answer to the look of the components. The sentence of a reason is the
    /// word of [`Referred::code`].
    #[must_use]
    pub fn look(&self) -> Referent {
        if let Self::Answer(Named::Shown {
            name,
            detail,
            asker,
            ..
        }) = self
        {
            return Referent::Name {
                name: ShownText::new(name.as_str()),
                detail: detail.as_deref().map(ShownText::new),
                mine: if *asker {
                    AskerMark::Mine
                } else {
                    AskerMark::Other
                },
            };
        }
        self.code()
            .and_then(|c| ReasonWord::parse(&c.code))
            .map_or(Referent::Waiting, Referent::Withheld)
    }

    /// The look of a reference whose field says no type: nobody can be asked.
    pub(crate) fn kind_unknown() -> Referent {
        ReasonWord::parse(KIND_UNKNOWN).map_or(Referent::Waiting, Referent::Withheld)
    }
}

/// What a person looks for: the typed text (empty = anybody) and how many answers are wanted at most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sought {
    text: String,
    limit: NonZeroU32,
}

impl Sought {
    /// At most `limit` records that fit `text`.
    #[must_use]
    pub fn new(text: impl Into<String>, limit: NonZeroU32) -> Self {
        Self {
            text: text.into(),
            limit,
        }
    }

    /// The typed text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The most answers wanted.
    #[must_use]
    pub const fn limit(&self) -> NonZeroU32 {
        self.limit
    }
}

/// The candidates as far as they are there.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Candidates {
    /// Asked, not there yet.
    Pending,
    /// The page.
    Found(CandidatePage),
}
