//! Template plus fill gives an ordinary description. Pure: no store, no catalog; the result goes through the same
//! [`LayoutDoc::check`] as every description.
//!
//! Pattern: Prototype – the template is copied, the words are filled in, the ops of the fill change the copy.

use crate::apply::mutate;
use crate::codes::LayoutCode;
use crate::doc::{Item, LayoutDoc};
use crate::elems::{find, get};
use crate::expand_words::fill_words;
use crate::overlay::{Cause, OpKind, Value};
use crate::shim::Coded;
use crate::template::{Fill, Template};

type Problems = Vec<Coded<LayoutCode>>;

/// Copies the template and fills it: words, then the texts of the fill, then its ops in order. The `expect` of a `set` op is
/// taken from the copy (a fill never states it).
///
/// # Errors
/// All problems at once: `fill-param-missing` (no or an empty value), `fill-param-unknown`, `fill-word-unknown`,
/// `fill-op-conflict` (the op does not act; `insert` and `move` do not act yet), `import-invalid` cause `scope-invalid`.
pub fn expand(t: &Template, f: &Fill) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    let mut out: Problems = Vec::new();
    check_values(t, f, &mut out);
    let mut doc = t.doc.clone();
    fill_words(&mut doc, t, f, &mut out);
    doc.key = f.key.clone();
    doc.sample.clone_from(&f.sample);
    // a template text of the same key and language gives way; twice inside the fill stays for the check
    doc.messages.retain(|x| {
        !f.messages
            .iter()
            .any(|m| (&m.v.key, &m.v.lang) == (&x.v.key, &x.v.lang))
    });
    doc.messages.extend(f.messages.iter().cloned());
    for (n, op) in (1u32..).zip(&f.ops) {
        if let Err(cause) = run(&mut doc, op) {
            out.push(
                Coded::new(LayoutCode::FillOpConflict)
                    .with("op", n)
                    .with("cause", cause.as_str())
                    .with("line", op.line),
            );
        }
    }
    if out.is_empty() { Ok(doc) } else { Err(out) }
}

fn check_values(t: &Template, f: &Fill, out: &mut Problems) {
    for p in &t.params {
        if f.values.get(&p.name).is_none_or(String::is_empty) {
            out.push(
                Coded::new(LayoutCode::FillParamMissing)
                    .with("param", &p.name)
                    .with("line", 0),
            );
        }
    }
    for name in f.values.keys() {
        if !t.params.iter().any(|p| &p.name == name) {
            out.push(
                Coded::new(LayoutCode::FillParamUnknown)
                    .with("param", name)
                    .with("line", 0),
            );
        }
    }
}

/// One op with the existing applier of overlays; no person, no lock.
fn run(doc: &mut LayoutDoc, op: &Item<OpKind>) -> Result<(), Cause> {
    let mut kind = op.v.clone();
    if let OpKind::Set {
        target,
        field,
        expect,
        ..
    } = &mut kind
    {
        let node = find(doc, target).ok_or(Cause::TargetRemoved)?;
        *expect = get(&node, *field).unwrap_or(Value::None);
    }
    mutate(doc, &kind, false)
}
