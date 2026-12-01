//! The records a package brings: `sample/<Type>.toml` next to its description, served as a fixed source for every program the same way.
//!
//! Pattern: Object Mother behind a Registry (the data are the package's own, in a file of the standard of a description; this code
//! names no program and no type). Departures: the mother is made from a file, not from code; a form without a map in the file is an
//! error (`unsupported`), never filled by the generator behind the author's back; one value per channel (what a stored record keeps).

use std::fs;
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use fs_forms_bind::ModuleForm;
use fs_interfaces::forms::{Art, Channel, Form};
use fs_types::Zone;

use super::package_doc::{Fields, PackageDoc};
use super::{FixedRegistry, FixedSlice, FixedSource, Names};
use crate::assemble::{label_of, module_form, stored};
use crate::content::{self, ContentCtx, Order};
use crate::defaults;
use crate::error::{Failure, SampleCode, fail};
use crate::spec::{Relation, SetWish, Span};
use crate::value::{Moment, Record, Value};

/// The biggest file read (a sample is a few records, not a database).
const LIMIT: u64 = 1 << 20;

/// The records of one type, from the file of a package.
#[derive(Clone, Debug)]
pub struct PackageRecords {
    name: String,
    doc: PackageDoc,
}

fn unsupported(what: impl Into<String>) -> Failure {
    fail(SampleCode::Unsupported, "what", what)
}

impl PackageRecords {
    /// The records of the text of a file.
    ///
    /// # Errors
    /// `section-bad`.
    pub fn from_text(text: &str) -> Result<Self, Failure> {
        let doc = PackageDoc::read(text)?;
        Ok(Self {
            name: format!("package-records:{}", doc.r#type),
            doc,
        })
    }

    /// The records of `<dir>/<data_type>.toml`; `None` when the package has no such file.
    ///
    /// # Errors
    /// `unsupported` for a type that is no file name, a link, or a file over the limit; whatever `from_text` says.
    pub fn in_dir(dir: &Path, data_type: &str) -> Result<Option<Self>, Failure> {
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if data_type.is_empty() || !data_type.chars().all(plain) {
            return Err(unsupported(format!("type `{data_type}` is no file name")));
        }
        let file = dir.join(format!("{data_type}.toml"));
        let Ok(meta) = fs::symlink_metadata(&file) else {
            return Ok(None);
        };
        if !meta.is_file() || meta.len() > LIMIT {
            return Err(unsupported(format!(
                "{} is a link, no file, or over the limit",
                file.display()
            )));
        }
        let text = fs::read_to_string(&file)
            .map_err(|e| unsupported(format!("{}: {e}", file.display())))?;
        let mother = Self::from_text(&text)?;
        if mother.doc.r#type != data_type {
            return Err(fail(
                SampleCode::TypeMismatch,
                "what",
                format!("{} says type {}", file.display(), mother.doc.r#type),
            ));
        }
        Ok(Some(mother))
    }
}

/// Moment of a text: `2026-11-03` or `2026-11-03T09:30[:00]`.
fn moment(text: &str) -> Option<Moment> {
    if let Ok(d) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return Some(Moment::Date(d));
    }
    ["%Y-%m-%dT%H:%M", "%Y-%m-%dT%H:%M:%S"]
        .iter()
        .find_map(|f| NaiveDateTime::parse_from_str(text, f).ok())
        .map(Moment::Local)
}

/// The value of a field for a channel: the kind written must be one the channel takes.
fn value(channel: &Channel, field: &str, written: &toml::Value) -> Result<Value, Failure> {
    let takes = |a: Art| channel.arts.contains(&a);
    let bad = || {
        unsupported(format!(
            "field `{field}` does not fit channel `{}`",
            channel.name
        ))
    };
    match written {
        toml::Value::String(t) => match moment(t) {
            Some(m) if takes(Art::Time) => Ok(Value::Time(m)),
            _ if takes(Art::Text) => Ok(Value::Text(t.clone())),
            _ if takes(Art::Reference) => Ok(Value::Reference(t.clone())),
            _ => Err(bad()),
        },
        toml::Value::Integer(n) if takes(Art::Number) => Ok(Value::Number(*n)),
        toml::Value::Boolean(b) if takes(Art::Flag) => Ok(Value::Flag(*b)),
        _ => Err(bad()),
    }
}

/// One record as the channels of `form` read it through `map`; a required channel without a field is an error.
fn record(
    form: &Form,
    map: &std::collections::BTreeMap<String, String>,
    row: &Fields,
) -> Result<Record, Failure> {
    if let Some(unknown) = map.keys().find(|c| form.channel(c).is_none()) {
        return Err(unsupported(format!(
            "{} has no channel `{unknown}`",
            form.key()
        )));
    }
    let mut out = Record::new();
    for channel in &form.channels {
        let written = map
            .get(&channel.name)
            .and_then(|f| row.get(f).map(|w| (f, w)));
        match written {
            Some((field, w)) => {
                out.insert(channel.name.clone(), value(channel, field, w)?);
            }
            None if channel.required
                && !channel
                    .arts
                    .iter()
                    .all(|a| matches!(a, Art::Records | Art::Command)) =>
            {
                return Err(unsupported(format!(
                    "channel `{}` of {} has no field in a record",
                    channel.name,
                    form.key()
                )));
            }
            None => {}
        }
    }
    Ok(out)
}

impl FixedSource for PackageRecords {
    fn name(&self) -> &str {
        &self.name
    }

    fn data_type(&self) -> &str {
        &self.doc.r#type
    }

    fn now(&self, _zone: &Zone) -> Result<Option<Moment>, Failure> {
        Ok(None)
    }

    fn fill(&self, form: &Form, window: &Span, zone: &Zone) -> Result<FixedSlice, Failure> {
        let map = self.doc.form.get(&form.name).ok_or_else(|| {
            unsupported(format!(
                "the file of {} has no [form.{}]",
                self.doc.r#type, form.name
            ))
        })?;
        let order = defaults::relations(form)?
            .into_iter()
            .find_map(|r| match r {
                Relation::Order { from, to, all_day } => Some(Order { from, to, all_day }),
                Relation::Parent { .. } => None,
            });
        let ctx = ContentCtx {
            zone: zone.id().to_owned(),
            label: label_of(form).map(|c| c.name.clone()),
            order,
            fields: Vec::new(),
        };
        let content = content::for_type(&self.doc.r#type);
        let key = form.key();
        let mut objects = Vec::new();
        for (n, row) in self.doc.record.iter().enumerate() {
            let iri = format!("urn:fs-sample:{key}:{}", n + 1);
            let made = record(form, map, row)?;
            objects.push(stored(
                &*content,
                &ctx,
                (&key, &self.doc.r#type),
                *window,
                None,
                (n, &iri),
                &made,
            )?);
        }
        let declared: ModuleForm = module_form(form, &*content, &ctx, &self.doc.r#type);
        Ok(FixedSlice {
            objects,
            declared,
            ctx,
            names: Names::new(),
        })
    }
}

/// The wishes with the types the package has a file for turned into wishes of that source (the file wins over the generator, whole);
/// the sources are put into `registry`. A wish that already names a source, or a type without a file, stays as it is.
///
/// # Errors
/// Whatever `PackageRecords::in_dir` says.
pub(crate) fn adopt(
    dir: Option<&Path>,
    sets: &[SetWish],
    mut registry: FixedRegistry,
) -> Result<(Vec<SetWish>, FixedRegistry), Failure> {
    let Some(dir) = dir else {
        return Ok((sets.to_vec(), registry));
    };
    let mut out = Vec::with_capacity(sets.len());
    for wish in sets {
        let mother = if wish.fixed.is_some() {
            None
        } else {
            PackageRecords::in_dir(dir, &wish.data_type)?
        };
        match mother {
            Some(m) => {
                out.push(SetWish::new(&wish.form, &wish.data_type, 0).fixed(m.name()));
                registry = registry.with(Box::new(m));
            }
            None => out.push(wish.clone()),
        }
    }
    Ok((out, registry))
}
