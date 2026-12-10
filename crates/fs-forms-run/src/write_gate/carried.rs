//! The expectation of a write: the revision of the record the reader SAW, sent back as the precondition (`Invocation.expect`) of the write
//! command that declares it (`commands.json`, `"expect": "required"`). The host reads the revision from the record view (`RecordView.revision`,
//! the same read as the values a dialog shows), holds it unchanged from the moment the dialog opens (the pin, [`Pin`]) and never parses,
//! compares or draws it: whether it is still current is the module's decision (a refusal `form-source-conflict`, see `write::conflict`).
//! It is no argument and no field of any dialog.
//!
//! Not here: parsing or comparing a revision, the conflict decision, merge or retry, drawing.
//!
//! Pattern: Memento + Optimistic Lock (the `ETag` / `If-Match` of HTTP: the read gives the token, the write sends it as its precondition).
//! Deviation: the host never inspects the memento (a Tolerant Reader of the declaration); the module alone interprets it.

use fs_components_core::form_write::WriteRefused;
use fs_interfaces::module::RevisionToken;

use crate::command_params::DeclaredCommand;
use crate::form_at::FormAt;
use crate::records::Records;

/// The refusal code of a write that must carry a revision and has none (the record said none): refused before anything is sent.
pub const MISSING_EXPECTATION: &str = "missing-expectation";

/// What a record said about its revision at one reading, held by the dialog from its opening (`OpenDialogs`), so the revision sent is the
/// one of the read the reader saw. `None` = the record said none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pin {
    revision: Option<RevisionToken>,
}

impl Pin {
    /// Reads the revision of `record` now, from the same read the shown values come from: the record hands it over, nothing is asked of
    /// the reader.
    #[must_use]
    pub fn read(records: &dyn Records, at: FormAt<'_>, record: &str) -> Self {
        Self {
            revision: records.revision(at, record),
        }
    }

    /// The revision the record had when the pin was taken.
    #[must_use]
    pub fn revision(&self) -> Option<&RevisionToken> {
        self.revision.as_ref()
    }
}

/// What the declaration of a command says about the revision of its record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Expectation {
    required: bool,
}

impl Expectation {
    /// What the declaration says (nothing without a declaration: no revision is sent). A word this host does not know counts as required
    /// (`fs_module::Expect::is_required`: a skipped compare-and-set loses a write).
    #[must_use]
    pub fn of(decl: Option<&DeclaredCommand>) -> Self {
        Self {
            required: decl.is_some_and(|d| d.expect.is_required()),
        }
    }

    /// Whether the command wants the revision of its record.
    #[must_use]
    pub fn is_required(self) -> bool {
        self.required
    }

    /// The `expect` of the call, from the pin of the record: none for a command that wants none (never sent unasked: the module refuses an
    /// unwanted one), the pinned revision for one that wants it.
    ///
    /// # Errors
    /// `missing-expectation` when the command wants a revision and the pin has none: nothing is sent.
    pub fn expect_of(self, pin: Option<&Pin>) -> Result<Option<RevisionToken>, WriteRefused> {
        if !self.required {
            return Ok(None);
        }
        pin.and_then(Pin::revision)
            .cloned()
            .map(Some)
            .ok_or_else(|| WriteRefused::new(MISSING_EXPECTATION))
    }
}
