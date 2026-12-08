//! The templates this crate carries (embedded from its own tag, ADR 0096 point 2) and the expansion of a fill file.
//!
//! Pattern: Registry – one list of template files; a new template is a new file and one line here.

use std::path::Path;

use fs_forms_layout::{Coded, LayoutCode, LayoutDoc, TemplateRegistry, Templates, expand};

use crate::fields::{Ctx, finish};
use crate::tree::Tree;
use crate::{Format, read_fill, read_template};

/// (file name, text) of every embedded template.
const EMBEDDED: &[(&str, &str)] = &[];

/// The registry of the embedded templates.
///
/// # Errors
/// The problems of an embedded file that does not read.
pub fn embedded_templates() -> Result<TemplateRegistry, Vec<Coded<LayoutCode>>> {
    EMBEDDED
        .iter()
        .map(|(name, text)| read_template(&mut text.as_bytes(), Path::new(name), Format::Toml))
        .collect::<Result<_, _>>()
        .map(TemplateRegistry::new)
}

/// Reads a fill, finds its template and expands it.
pub(crate) fn expand_fill(
    tree: &Tree,
    cx: &mut Ctx<'_>,
    templates: &dyn Templates,
) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    let fill = read_fill::fill(tree, cx);
    let errs = std::mem::take(&mut cx.errs);
    let fill = finish(
        fill,
        Ctx {
            src: cx.src,
            file: cx.file,
            errs,
        },
    )?;
    templates
        .find(&fill.uses)
        .map_err(|c| vec![c])
        .and_then(|t| expand(t, &fill))
        .map_err(|all| all.into_iter().map(|c| with_line(c, cx)).collect())
}

/// The model knows no lines of `uses` and of `[param]`: they are looked up in the file.
fn with_line(mut c: Coded<LayoutCode>, cx: &Ctx<'_>) -> Coded<LayoutCode> {
    let needle = match c.code {
        LayoutCode::FillTemplateUnknown | LayoutCode::FillTemplateVersion => "uses".to_owned(),
        LayoutCode::FillParamMissing => "[param]".to_owned(),
        LayoutCode::FillParamUnknown => c.param("param").unwrap_or_default().to_owned(),
        _ => return c,
    };
    let line = cx.line_of(&needle).to_string();
    for (k, v) in &mut c.params {
        if k == "line" {
            v.clone_from(&line);
        }
    }
    c
}
