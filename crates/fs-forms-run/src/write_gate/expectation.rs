//! The carried value (CV): a value the host reads WITH the record, never draws, never asks, and sends back unchanged as an argument of the
//! write command whose parameter the module marked `carried` (`commands.json`, `"carried": true`; the revision of the record is the usual
//! one). The host knows no name (`rev` is the module's word) and no meaning: the text is opaque, never parsed or compared here. What it
//! was when the reader opened the dialog is what comes back (the pin, [`Pin`]); whether that is still current is the module's decision (a
//! refusal `form-source-conflict`, see `write::conflict`).
//!
//! Not here: parsing or comparing a revision, the conflict decision, merge or retry, drawing.
//!
//! Pattern: Memento (the record's state token travels with the read and comes back with the write) delivered as a Decorator of the
//! arguments of the bound call. Deviation: the host never inspects the memento (a Tolerant Reader of the declaration); the module alone
//! interprets it.

use fs_components_core::form_write::{WriteArg, WriteRefused, WriteValue};

use crate::command_params::{DeclaredCommand, StoredFact};
use crate::form_at::FormAt;
use crate::records::Records;

/// The name of a parameter as the module declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamName(String);

impl ParamName {
    /// The name as the module wrote it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The text of a carried value: opaque, it is handed back exactly as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarriedText(String);

impl CarriedText {
    /// The text as read.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One carried value: the parameter it goes to and its opaque text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarriedValue {
    name: ParamName,
    text: CarriedText,
}

impl CarriedValue {
    /// The parameter the value is sent as.
    #[must_use]
    pub fn name(&self) -> &ParamName {
        &self.name
    }

    /// The opaque text.
    #[must_use]
    pub fn text(&self) -> &CarriedText {
        &self.text
    }
}

/// What a record carried at one reading: the values and the first REQUIRED carried parameter it had no value for. Held by the dialog
/// from its opening (`OpenDialogs`), so the values sent are the values of the read the reader saw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pin {
    values: Vec<CarriedValue>,
    missing: Option<ParamName>,
}

impl Pin {
    /// The values the record carried.
    #[must_use]
    pub fn values(&self) -> &[CarriedValue] {
        &self.values
    }

    /// The first required carried parameter the record had no value for.
    #[must_use]
    pub fn missing(&self) -> Option<&ParamName> {
        self.missing.as_ref()
    }

    /// The values joined to the arguments of the call (an argument of the same name is replaced: the pin is the module's word, no caller
    /// overrides it). A record that lacks a REQUIRED value is refused before anything is sent (`form-write-missing{field}`).
    ///
    /// # Errors
    /// `form-write-missing` naming the parameter.
    pub fn attach(&self, args: &mut Vec<WriteArg>) -> Result<(), WriteRefused> {
        if let Some(name) = &self.missing {
            let mut why = WriteRefused::new("form-write-missing");
            why.params
                .push(("field".to_owned(), name.as_str().to_owned()));
            return Err(why);
        }
        for value in &self.values {
            args.retain(|a| a.name != value.name.as_str());
            args.push(WriteArg {
                name: value.name.as_str().to_owned(),
                value: WriteValue::Text(value.text.as_str().to_owned()),
            });
        }
        Ok(())
    }
}

/// The parameters of one command the module declares `carried`.
#[derive(Clone, Debug, Default)]
pub struct CarriedValues {
    needs: Vec<(ParamName, bool)>,
}

impl CarriedValues {
    /// What the declaration says is carried (nothing without a declaration).
    #[must_use]
    pub fn of(decl: Option<&DeclaredCommand>) -> Self {
        let needs = decl
            .into_iter()
            .flat_map(|d| d.params.iter())
            .filter(|p| p.is_carried())
            .map(|p| (ParamName(p.fact().to_owned()), p.required))
            .collect();
        Self { needs }
    }

    /// Whether the command carries nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.needs.is_empty()
    }

    /// The names of the carried parameters: the dialog never asks them.
    pub fn names(&self) -> impl Iterator<Item = &ParamName> {
        self.needs.iter().map(|(n, _)| n)
    }

    /// Whether `name` is carried (and so no field of a dialog).
    #[must_use]
    pub fn hides(&self, name: &str) -> bool {
        self.names().any(|n| n.as_str() == name)
    }

    /// Reads the carried values of `record` now, from the same copy the shown values come from (`Records::prefill`): the record hands
    /// its values over, nothing is asked of the reader. A record without a value for an optional parameter carries none of it.
    #[must_use]
    pub fn read(&self, records: &dyn Records, at: FormAt<'_>, record: &str) -> Pin {
        let mut pin = Pin::default();
        for (name, required) in &self.needs {
            let text = records
                .prefill(at, record, name.as_str())
                .into_iter()
                .find(|t| !t.is_empty());
            match text {
                Some(text) => pin.values.push(CarriedValue {
                    name: name.clone(),
                    text: CarriedText(text),
                }),
                None if *required && pin.missing.is_none() => pin.missing = Some(name.clone()),
                None => {}
            }
        }
        pin
    }
}
