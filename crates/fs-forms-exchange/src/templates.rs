//! The templates this crate carries (embedded from its own tag, ADR 0096 point 2) and the expansion of a fill file.
//!
//! Pattern: Registry – one list of template files; a new template is a new file in `templates/` and one line here.

use std::path::Path;
use std::sync::OnceLock;

use fs_forms_layout::{
    Coded, LayoutCode, LayoutDoc, Template, TemplateRef, TemplateRegistry, Templates, expand,
};

use crate::fields::{Ctx, finish};
use crate::tree::Tree;
use crate::{Format, read_fill, read_template};

/// (file name, text) of template files.
type Files = &'static [(&'static str, &'static str)];

macro_rules! template_files {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../templates/", $name)))),*]
    };
}

/// Every embedded template.
const EMBEDDED: Files = template_files!("manager.toml", "shower.toml");

/// Pattern: Virtual Proxy – a registry that reads its files at the first `find`, so a description that is no fill never reads
/// them and a broken template cannot stop it.
pub(crate) struct Embedded {
    files: Files,
    read: OnceLock<Result<TemplateRegistry, Coded<LayoutCode>>>,
}

impl Embedded {
    const fn new(files: Files) -> Self {
        Self {
            files,
            read: OnceLock::new(),
        }
    }

    /// The templates of this crate, read once per process.
    pub(crate) fn of_this_crate() -> &'static Self {
        static OWN: Embedded = Embedded::new(EMBEDDED);
        &OWN
    }

    /// The registry of all files, or the first problem of a file that does not read.
    fn registry(&self) -> Result<&TemplateRegistry, Coded<LayoutCode>> {
        self.read
            .get_or_init(|| {
                self.files
                    .iter()
                    .map(|(name, text)| one(name, text))
                    .collect::<Result<_, _>>()
                    .map(TemplateRegistry::new)
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl Templates for Embedded {
    fn find(&self, r: &TemplateRef) -> Result<&Template, Coded<LayoutCode>> {
        self.registry()?.find(r)
    }
}

fn one(name: &str, text: &str) -> Result<Template, Coded<LayoutCode>> {
    read_template(&mut text.as_bytes(), Path::new(name), Format::Toml)
        .map_err(|mut all| all.swap_remove(0))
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
        LayoutCode::FillParamUnknown | LayoutCode::FillParamUnused => {
            c.param("param").unwrap_or_default().to_owned()
        }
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use fs_forms_layout::{LayoutCode, TemplateRef, Templates};

    use super::{EMBEDDED, Embedded, Files, one};
    use crate::{Format, read_layout_with};

    const BROKEN: Files = &[("broken.toml", "schema = 4\nkind = \"template\"\n")];

    const PLAIN: &str = "schema = 4\nid = \"a\"\nextends = \"x\"\nexec = \"e\"\ntitle = \"t\"\n";
    const FILL: &str = "schema = 4\nkind = \"fill\"\nuses = \"manager@>=1.0, <2.0\"\nid = \"a\"\nextends = \"x\"\n";

    #[test]
    fn a_broken_template_stops_fills_and_nothing_else() {
        let broken = Embedded::new(BROKEN);
        let read = |text: &str| {
            read_layout_with(
                &mut text.as_bytes(),
                Path::new("a.toml"),
                Format::Toml,
                &broken,
            )
        };
        read(PLAIN).expect("an ordinary description");
        assert!(broken.read.get().is_none(), "no template was read");
        let problems = read(FILL).expect_err("a fill needs the templates");
        assert_eq!(problems[0].code, LayoutCode::ImportInvalid);
        assert_eq!(problems[0].param("file"), Some("broken.toml"));
    }

    #[test]
    fn every_file_of_the_folder_is_listed_and_reads() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .expect("templates/")
            .map(|e| e.expect("entry").file_name().into_string().expect("name"))
            .collect();
        files.sort();
        let listed: Vec<&str> = EMBEDDED.iter().map(|(name, _)| *name).collect();
        assert_eq!(files, listed);
        for (name, text) in EMBEDDED {
            let template = one(name, text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_eq!(*name, format!("{}.toml", template.id()));
            let wanted =
                TemplateRef::parse(&format!("{}@>=1.0, <2.0", template.id())).expect("range");
            Embedded::of_this_crate().find(&wanted).expect("found");
        }
    }
}
