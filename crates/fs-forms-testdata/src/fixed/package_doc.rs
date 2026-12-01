//! The file `sample/<Type>.toml` of a package: the records of one AS2 type as the author wrote them, and how each form reads them.
//!
//! Pattern: Adapter (TOML text in, a value object out; strict, `deny_unknown_fields`: an unknown key is an error, never ignored).
//! Departure from AS2 text: a record here is a flat table of FIELDS (the properties of the type); the map of a form says which field
//! fills which channel, as a module declares it (`ModuleForm::map`), so one record serves every form of its type.
//!
//! ```toml
//! type = "Item"
//! [[record]]                        # one table of fields per record; text, whole numbers, true/false, dates ("2026-11-03", "2026-11-03T09:30")
//! name = "First item"
//! [form.rows]                       # the NAME of the form (any version): channel = field, or channel = ["field"]
//! label = "name"
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use crate::error::{Failure, SampleCode, fail};

/// One record: field -> value as written.
pub(super) type Fields = BTreeMap<String, toml::Value>;

/// One form: channel -> the fields that fill it.
pub(super) type Map = BTreeMap<String, Vec<String>>;

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

fn fields<'de, D: Deserializer<'de>>(d: D) -> Result<Map, D::Error> {
    let raw = BTreeMap::<String, OneOrMany>::deserialize(d)?;
    Ok(raw
        .into_iter()
        .map(|(k, v)| match v {
            OneOrMany::One(f) => (k, vec![f]),
            OneOrMany::Many(fs) => (k, fs),
        })
        .collect())
}

#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub(super) struct Wrapped(#[serde(deserialize_with = "fields")] pub Map);

/// The parsed file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageDoc {
    /// The AS2 type of the records.
    pub r#type: String,
    /// The records, in the order of the file.
    #[serde(default)]
    pub record: Vec<Fields>,
    /// Per form name: channel -> fields (one name or a list, as `ModuleForm::map`; only one field per channel can be read for now).
    #[serde(default)]
    pub form: BTreeMap<String, Wrapped>,
}

impl PackageDoc {
    /// Reads the text of a file.
    ///
    /// # Errors
    /// `section-bad` when the text is not TOML of this shape or has no record.
    pub(super) fn read(text: &str) -> Result<Self, Failure> {
        let doc: Self = toml::from_str(text)
            .map_err(|e| fail(SampleCode::SectionBad, "what", e.message().to_owned()))?;
        if doc.record.is_empty() {
            return Err(fail(SampleCode::SectionBad, "what", "no [[record]]"));
        }
        Ok(doc)
    }
}
