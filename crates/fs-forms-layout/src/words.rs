//! The closed text words of the model enums (the words of the exchange file), one table per enum, read and written from one place.
//!
//! Pattern: Value Object with a 1:1 text form.

use crate::doc::{
    BindFrom, Confirm, MenuKind, MenuStandard, Navigation, OnWhat, OrderBy, Placement, Shown,
    Trigger,
};
use crate::overlay::{Field, OpKind, OpName, OverlayScope, Position};
use crate::shim::Reference;

/// A closed word list: every variant has exactly one word.
pub trait Words: Sized + Copy {
    /// The word of a variant.
    fn word(self) -> &'static str;
    /// The variant of a word.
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
words!(OpName { Set => "set", Remove => "remove", Insert => "insert", Move => "move" });
words!(OnWhat { Always => "always", Selected => "selected" });
words!(Navigation { Single => "single", ListDetail => "list-detail" });
words!(Trigger { Button => "button", Activate => "activate", Menu => "menu", Key => "key", Drop => "drop", QuickAdd => "quick-add", Submit => "submit" });
words!(Confirm { None => "none", Confirm => "confirm", Choice => "choice" });
words!(OrderBy { Field => "field", Order => "order" });
words!(Placement { Panel => "panel", Window => "window" });
words!(Shown { Start => "start", OnOpen => "on-open" });
words!(Position { Before => "before", After => "after", FirstChild => "first-child", LastChild => "last-child" });
words!(Field {
    TitleKey => "title-key", Style => "style", LabelKey => "label-key", Shortcut => "shortcut", OnWhat => "on-what",
    Command => "command", View => "view", TextKey => "text-key", Frame => "frame", Navigation => "navigation", Block => "block",
    Source => "source", Path => "path", Role => "role", Name => "name", Scheme => "scheme", Message => "message",
    Grouping => "grouping", SearchKind => "search-kind", Descending => "descending", Value => "value", Low => "low", High => "high",
    Trigger => "trigger", Confirm => "confirm", Workflow => "workflow", Range => "range", DataType => "data-type",
});

impl Words for MenuKind {
    fn word(self) -> &'static str {
        match self {
            MenuKind::Menu => "menu",
            MenuKind::Standard(MenuStandard::Program) => "standard-program",
            MenuKind::Standard(MenuStandard::Help) => "standard-help",
            MenuKind::Command => "command",
            MenuKind::View => "view",
            MenuKind::Separator => "separator",
        }
    }
    fn from_word(w: &str) -> Option<Self> {
        Some(match w {
            "menu" => MenuKind::Menu,
            "standard-program" => MenuKind::Standard(MenuStandard::Program),
            "standard-help" => MenuKind::Standard(MenuStandard::Help),
            "command" => MenuKind::Command,
            "view" => MenuKind::View,
            "separator" => MenuKind::Separator,
            _ => return None,
        })
    }
}

impl MenuKind {
    /// The word as the pair the wire and the store keep: `kind`, and `standard` for a standard line.
    #[must_use]
    pub fn split(self) -> (&'static str, Option<&'static str>) {
        let word = self.word();
        word.strip_prefix(STANDARD_PREFIX)
            .map_or((word, None), |which| (STANDARD, Some(which)))
    }

    /// The kind of that pair; `standard` counts only for a standard line.
    #[must_use]
    pub fn from_split(kind: &str, standard: &str) -> Option<Self> {
        if kind == STANDARD {
            Self::from_word(&format!("{STANDARD_PREFIX}{standard}"))
        } else {
            Self::from_word(kind)
        }
    }
}
const STANDARD: &str = "standard";
const STANDARD_PREFIX: &str = "standard-";

impl OpKind {
    /// Which of the four ops it is.
    #[must_use]
    pub fn name(&self) -> OpName {
        match self {
            Self::Set { .. } => OpName::Set,
            Self::Remove { .. } => OpName::Remove,
            Self::Insert { .. } => OpName::Insert,
            Self::Move { .. } => OpName::Move,
        }
    }
}

impl OverlayScope {
    /// The word of the scope; the person is [`OverlayScope::owner`].
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Self::Instance => "instance",
            Self::Person(_) => "person",
        }
    }

    /// Whose overlay it is; none for the instance.
    #[must_use]
    pub fn owner(&self) -> Option<&Reference> {
        match self {
            Self::Instance => None,
            Self::Person(person) => Some(person),
        }
    }

    /// The scope of a word; `owner` is read only for a person.
    ///
    /// # Errors
    /// What `owner` answers.
    pub fn from_word<E>(
        word: &str,
        owner: impl FnOnce() -> Result<Reference, E>,
    ) -> Result<Option<Self>, E> {
        Ok(match word {
            "instance" => Some(Self::Instance),
            "person" => Some(Self::Person(owner()?)),
            _ => None,
        })
    }
}

/// Pattern: Adapter - the texts of a stored binding as each reader has them; [`BindFrom::from_word`] asks only for those its
/// kind needs.
pub trait BindTexts {
    /// What a text that cannot be read gives.
    type Error;
    /// The field path.
    ///
    /// # Errors
    /// The text cannot be read.
    fn path(&self) -> Result<String, Self::Error>;
    /// The role word of a field.
    ///
    /// # Errors
    /// The text cannot be read.
    fn role(&self) -> Result<String, Self::Error>;
    /// The name of a grouping, order or command.
    ///
    /// # Errors
    /// The text cannot be read.
    fn name(&self) -> Result<String, Self::Error>;
}

impl BindFrom {
    /// The word of the source kind.
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Self::Records => "records",
            Self::Field { .. } => "field",
            Self::Grouping(_) => "grouping",
            Self::Order(_) => "order",
            Self::Command(_) => "command",
            Self::Lock => "lock",
            Self::Condition => "condition",
        }
    }

    /// Path and role of a field source.
    #[must_use]
    pub fn field(&self) -> Option<(&str, &str)> {
        match self {
            Self::Field { path, role } => Some((path, role)),
            _ => None,
        }
    }

    /// The name of a grouping, order or command source.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Grouping(name) | Self::Order(name) | Self::Command(name) => Some(name),
            _ => None,
        }
    }

    /// The source of a word; none for a word this model does not know.
    ///
    /// # Errors
    /// What `texts` answers for a text the kind needs.
    pub fn from_word<T: BindTexts>(word: &str, texts: &T) -> Result<Option<Self>, T::Error> {
        Ok(Some(match word {
            "records" => Self::Records,
            "field" => Self::Field {
                path: texts.path()?,
                role: texts.role()?,
            },
            "grouping" => Self::Grouping(texts.name()?),
            "order" => Self::Order(texts.name()?),
            "command" => Self::Command(texts.name()?),
            "lock" => Self::Lock,
            "condition" => Self::Condition,
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
