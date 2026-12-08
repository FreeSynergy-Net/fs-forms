//! The closed words of the wire: one table per enum, read and written from the same place (the enums of the file words delegate to the
//! model crate's own table; the others, which the model crate has no words for yet, are here).
//!
//! Pattern: Value Object with a 1:1 text form.

use fs_forms_layout::{
    Cause, Confirm, Field, FilterCond, FilterOp, LogAction, Navigation, OnWhat, OpName, OrderBy,
    Origin, OverlayState, Position, Trigger,
};

/// A closed word list: every variant has exactly one word.
pub(crate) trait Words: Sized + Copy {
    fn word(self) -> &'static str;
    fn from_word(w: &str) -> Option<Self>;
}

macro_rules! words {
    ($t:ty { $($v:ident => $w:literal),* $(,)? }) => {
        impl Words for $t {
            fn word(self) -> &'static str { match self { $(<$t>::$v => $w),* } }
            fn from_word(w: &str) -> Option<Self> { match w { $($w => Some(<$t>::$v),)* _ => None } }
        }
    };
}

/// The enums whose words the model crate owns (the words of the exchange file): ONE table, ours only delegates.
macro_rules! shared {
    ($($t:ty),*) => {$(
        impl Words for $t {
            fn word(self) -> &'static str { <$t as fs_forms_layout::Words>::word(self) }
            fn from_word(w: &str) -> Option<Self> { <$t as fs_forms_layout::Words>::from_word(w) }
        }
    )*};
}
shared!(
    OnWhat, Navigation, Trigger, Confirm, OrderBy, Field, Position, OpName
);
words!(FilterOp { And => "and", Or => "or", Not => "not", Xor => "xor", Is => "is" });
words!(FilterCond { Equals => "equals", AnyOf => "any-of", Range => "range", IsEmpty => "is-empty", Term => "term" });
words!(Origin { Package => "package", Person => "person", Import => "import" });
words!(OverlayState { Applied => "applied", Conflict => "conflict", Orphaned => "orphaned", Off => "off" });
words!(Cause {
    TargetRemoved => "target-removed", TargetChanged => "target-changed", AnchorRemoved => "anchor-removed",
    FieldUnknown => "field-unknown", TypeMismatch => "type-mismatch", Locked => "locked", ResultInvalid => "result-invalid",
    AllowlistWidened => "allowlist-widened",
});

words!(LogAction {
    Create => "create", Save => "save", Delete => "delete", Import => "import", Install => "install", Update => "update",
    Uninstall => "uninstall", OverlayCreate => "overlay-create", OverlayOps => "overlay-ops", OverlayState => "overlay-state",
    OverlayDelete => "overlay-delete", OverlayImport => "overlay-import", ConflictResolve => "conflict-resolve",
    Lock => "lock", Unlock => "unlock",
});
