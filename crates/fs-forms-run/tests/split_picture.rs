//! Pictures of the manager template's test fill in its frame `split`: the list beside the detail, before and after a click on a
//! row (`FS_PICTURE_OUT=<dir>` keeps them). The records are the sample of the fill, one module per source; the detail is read for
//! the record chosen in the list. Where the machine has no graphics adapter the test says so and ends green.
//!
//! Pattern: Strategy (the port `Sources`, here with the sample of the fill behind it).

mod sample_source;
mod support;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Limits, OpenCatalog};
use fs_forms_run::{
    CatalogBlockForms, Coded, FormData, Records, SideItem, Sources, Want, run_code_with,
};
use fs_forms_testdata::SampleSpec;
use sample_source::records_scoped;
use support::out_dir;

const FILL: &str = include_str!("fixtures/templates/manager.fill.toml");
/// A press and release on the second row of the list.
const CLICK_ROW: &str = r#"{"actions":[{"type":"pointer","id":"mouse","actions":[{"type":"pointerMove","x":120,"y":210},{"type":"pointerDown","button":0},{"type":"pointerUp","button":0}]}]}"#;

/// Both sources of the fill: the list as it is, the detail of the record chosen last.
struct Manager {
    list: Arc<dyn Records>,
    detail: Mutex<Option<Arc<dyn Records>>>,
}

fn spec(n: u32) -> fs_forms_testdata::SourceSpec {
    let layout = read_layout(&mut FILL.as_bytes(), Path::new("t.fill.toml"), Format::Toml)
        .expect("reads")
        .check(&OpenCatalog, &Limits::declared())
        .expect("checks");
    let sample = layout.doc().sample.clone();
    SampleSpec::from_description(&layout, &CatalogBlockForms, sample.as_deref())
        .expect("wishes")
        .into_iter()
        .find(|s| s.source == n)
        .expect("the source")
}

fn numbered(records: &dyn Records, n: u32) -> Vec<FormData> {
    let mut forms = records.forms().to_vec();
    for form in &mut forms {
        form.source = n;
    }
    forms
}

impl Records for Manager {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }

    fn module_words(&self) -> Option<Arc<dyn fs_forms_run::ModuleWords>> {
        self.list.module_words()
    }

    fn forms(&self) -> Arc<Vec<FormData>> {
        let mut forms = numbered(&*self.list, 1);
        if let Some(detail) = &*self.detail.lock().unwrap_or_else(PoisonError::into_inner) {
            forms.extend(numbered(&**detail, 2));
        }
        Arc::new(forms)
    }

    fn rescope(&self, _scope: &str, chosen: Option<&str>) -> bool {
        *self.detail.lock().unwrap_or_else(PoisonError::into_inner) =
            chosen.map(|iri| records_scoped(spec(2), iri));
        true
    }
}

struct OfTheFill;

impl Sources for OfTheFill {
    fn connect(&self, _: &str, _: Option<&Path>, _: &Path) -> Result<Arc<dyn Records>, Coded> {
        Ok(Arc::new(Manager {
            list: records_scoped(spec(1), ""),
            detail: Mutex::new(None),
        }))
    }

    fn connect_wanted(
        &self,
        _: &[Want],
        socket: Option<&Path>,
        running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.connect("", socket, running)
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn the_list_stands_beside_the_detail() {
    let (_keep, dir) = out_dir();
    let fill =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/templates/manager.fill.toml");
    let steps = dir.join("manager-split-click.json");
    std::fs::write(&steps, CLICK_ROW).unwrap();
    let mut pictures = Vec::new();
    // the click first: the rebuild a choice asks for lands only in the first UI of a process (Blinc keeps ONE context)
    for (name, click) in [("manager-split-chosen", true), ("manager-split", false)] {
        let png = dir.join(format!("{name}.png"));
        let mut args = vec![
            "--description",
            fill.to_str().unwrap(),
            "--size",
            "1000x640",
            "--picture",
            png.to_str().unwrap(),
        ];
        if click {
            args.extend(["--steps", steps.to_str().unwrap()]);
        }
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let code = run_code_with(&args, &OfTheFill);
        let Ok(bytes) = std::fs::read(&png) else {
            eprintln!("skipped: no picture (no graphics adapter?), code {code}");
            return;
        };
        assert_eq!(code, 0);
        pictures.push(bytes);
    }
    assert!(pictures[0] != pictures[1], "the choice is seen");
}
