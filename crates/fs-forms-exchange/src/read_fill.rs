//! The two other kinds of a description file: `kind = "template"` (a frontend without program, with `version` and
//! `[[param]]`) and `kind = "fill"` (`uses`, `id`, `extends`, `[param]`, `[[op]]`, `[[text]]` or `[[message]]`, `[sample]`).
//!
//! Pattern: Adapter (tree to model) with a collecting error list.

use fs_forms_layout::{
    Coded, FORMAT_KNOWN, Fill, FrontendKey, LayoutCode, ParamDecl, ParamName, Template, TemplateId,
    TemplateRef, Version,
};

use crate::fields::{Ctx, Fields};
use crate::read::{body, sample};
use crate::read_op::ops;
use crate::read_text::messages;
use crate::tree::Tree;

/// `schema` and `kind`: both kinds exist only in the newest format.
fn head<'a>(root: &'a Tree, cx: &mut Ctx<'_>, kind: &str) -> Option<Fields<'a>> {
    let mut f = Fields::new(root, "schema", cx)?;
    let format = f.uint(cx, "schema").unwrap_or_else(|| {
        cx.bad("key-missing", "schema");
        FORMAT_KNOWN
    });
    if format != FORMAT_KNOWN {
        let code = if format < FORMAT_KNOWN {
            LayoutCode::FormatOld
        } else {
            LayoutCode::FormatNewer
        };
        cx.errs.push(
            Coded::new(code)
                .with("found", format)
                .with("known", FORMAT_KNOWN),
        );
        return None;
    }
    if f.str(cx, "kind").as_deref() != Some(kind) {
        cx.bad("type", "kind");
    }
    Some(f)
}

/// A template: `extends` and `[sample]` are unknown keys here (no program, no sample data).
pub(crate) fn template(root: &Tree, cx: &mut Ctx<'_>) -> Option<Template> {
    let mut f = head(root, cx, "template")?;
    let given = f.has_list("id");
    let id = f.req_str(cx, "id");
    if given && TemplateId::parse(&id).is_none() {
        cx.bad("id-invalid", "id");
    }
    let text = f.req_str(cx, "version");
    let version = Version::parse(&text);
    if version.is_err() {
        cx.bad("version-invalid", "version");
    }
    let params = params(&mut f, cx);
    let key = FrontendKey {
        extends: String::new(),
        frontend: id,
    };
    let doc = body(&mut f, cx, FORMAT_KNOWN, key);
    f.done(cx);
    Template::new(doc, version.ok()?, params)
}

fn params(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<ParamDecl> {
    let mut out: Vec<ParamDecl> = Vec::new();
    for t in f.list(cx, "param") {
        let Some(mut p) = Fields::new(t, "param", cx) else {
            continue;
        };
        let line = p.line();
        let given = p.has_list("name");
        let text = p.req_str(cx, "name");
        let doc = p.req_str(cx, "doc");
        p.done(cx);
        let Some(name) = ParamName::parse(&text) else {
            if given {
                cx.bad_at(line, "param-invalid", &text);
            }
            continue;
        };
        if name.is_host() {
            cx.bad_at(line, "param-reserved", &text);
        } else if out.iter().any(|d| d.name() == &name) {
            cx.bad_at(line, "key-twice", &text);
        }
        out.push(ParamDecl::new(name, doc));
    }
    out
}

/// A fill.
pub(crate) fn fill(root: &Tree, cx: &mut Ctx<'_>) -> Option<Fill> {
    let mut f = head(root, cx, "fill")?;
    let text = f.req_str(cx, "uses");
    let uses = TemplateRef::parse(&text);
    if uses.is_none() {
        cx.errs
            .push(Coded::new(LayoutCode::RangeInvalid).with("text", &text));
    }
    let key = FrontendKey {
        frontend: f.req_str(cx, "id"),
        extends: f.req_str(cx, "extends"),
    };
    let mut values: Vec<(&str, &str)> = Vec::new();
    if let Some((pairs, line)) = f.table(cx, "param") {
        for (name, v) in pairs {
            if let Tree::Str(value) = v {
                values.push((name, value));
            } else {
                cx.bad_at(line, "type", name);
            }
        }
    }
    let ops = ops(&mut f, cx);
    let messages = messages(&mut f, cx);
    let sample = sample(&mut f, cx);
    f.done(cx);
    let mut fill = Fill::new(uses?, key, ops, messages, sample);
    for (name, value) in values {
        fill.give(name, value);
    }
    Some(fill)
}
