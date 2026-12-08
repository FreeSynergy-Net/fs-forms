//! What a question to [`super::Names`] takes and gives.
//!
//! Pattern: Value Object.

use std::num::NonZeroU32;

use fs_interfaces::module::Named;

use crate::view::Coded;

/// The type a reference points to: `target` of the type field, the same word as `kinds[].object` of the owner. Compared exactly
/// (no case folding). A field without one points anywhere and cannot be routed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TargetType(String);

impl TargetType {
    /// The target as a type description says it.
    ///
    /// # Errors
    /// `ref-kind-unknown` for an empty one.
    pub fn parse(target: &str) -> Result<Self, Coded> {
        if target.is_empty() {
            return Err(Coded::new("ref-kind-unknown"));
        }
        Ok(Self(target.to_owned()))
    }

    /// The word, for the wire and for texts.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The identity of a record as the owner gave it (an AS2 id): opaque, never shown as a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordId(String);

impl RecordId {
    /// The id as a row or a field value holds it; `None` for an empty value (nothing is referred to).
    #[must_use]
    pub fn parse(id: &str) -> Option<Self> {
        (!id.is_empty()).then(|| Self(id.to_owned()))
    }

    /// The id, for the wire and for the command that writes the reference.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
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

/// A record that may be chosen: its id and the name the person is given. Only a shown name makes a candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    id: RecordId,
    named: Named,
}

impl Candidate {
    /// `None` unless `named` is a shown name: what is gone or not shown is never offered.
    #[must_use]
    pub fn new(id: RecordId, named: Named) -> Option<Self> {
        matches!(named, Named::Shown { .. }).then_some(Self { id, named })
    }

    /// The id the command writes.
    #[must_use]
    pub const fn id(&self) -> &RecordId {
        &self.id
    }

    /// The name, always `Named::Shown` (with `detail` and the `asker` mark, "choose me").
    #[must_use]
    pub const fn named(&self) -> &Named {
        &self.named
    }
}

/// Whether a page of candidates is all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// Nobody else fits.
    Complete,
    /// More fit than were asked for.
    More,
}

/// One answer of the owner to a [`Sought`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CandidatePage {
    /// In the rank of the owner.
    pub items: Vec<Candidate>,
    /// Whether there are more.
    pub rest: Rest,
    /// Set when the owner has no search for the type and these are its list, unfiltered: `ref-search-absent` with the owner's
    /// reason. The picker says it.
    pub listed: Option<Coded>,
}

impl CandidatePage {
    /// A searched page.
    #[must_use]
    pub fn new(items: Vec<Candidate>, rest: Rest) -> Self {
        Self {
            items,
            rest,
            listed: None,
        }
    }

    /// The same page, as the list of an owner without search.
    #[must_use]
    pub fn listed_because(mut self, why: Coded) -> Self {
        self.listed = Some(why);
        self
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
