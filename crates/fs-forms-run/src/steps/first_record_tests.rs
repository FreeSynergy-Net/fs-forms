//! The manager window after the FIRST record: what stood on the empty page is gone with its text and its clicks. The first click is
//! "New" of the toolbar and makes the record; the second is on the first row of the new list, where the old button stayed behind: it
//! must call nothing. Where the machine has no graphics adapter the test says so and ends green.
//! `FS_PICTURE_OUT=<dir>` keeps the picture.
//!
//! Pattern: none (tests). Mutant (by hand, red): the parts of a column without their names (`page::named`) -> two calls;
//! `steps::play` without `take_down` -> other windows of this process take no input.

use std::sync::Arc;

use fs_components_app::replay::parse;
use fs_forms_bind::{Basic, FormRef, ModuleForm};

use super::play;
use crate::file::FileLink;
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::link::LayoutLink;
use crate::write::fixture::FakeWriter;

const MAKE: &str = "person.profile.create";

fn list(rows: Vec<FormRow>) -> FormData {
    let declared = ModuleForm {
        data_type: "Profile".into(),
        form: FormRef {
            name: "rows".into(),
            major: 1,
            minor: 0,
        },
        map: vec![
            ("label".into(), vec!["label".into()]),
            ("columns".into(), vec!["phones".into()]),
        ],
        fields: vec![
            ("label".into(), Basic::Text),
            ("phones".into(), Basic::Text),
        ],
    };
    let mut data = FormData::read_only(declared, rows);
    data.source = 1;
    data.data_type = "Profile".into();
    data.may.push(MAKE.to_owned());
    data.commands.push(MAKE.to_owned());
    data
}

/// One window of the description: "New", then the first row of the list; the calls it made, `None` without a graphics adapter.
fn first_record_of_a_window(picture: &str) -> Option<usize> {
    let keep = tempfile::tempdir().unwrap();
    let dir = std::env::var_os("FS_PICTURE_OUT")
        .map_or_else(|| keep.path().to_path_buf(), std::path::PathBuf::from);
    let path = format!(
        "{}/tests/fixtures/templates/manager.fill.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let view = FileLink::new(path, "en").resolve("", "").unwrap();
    let writer = Arc::new(FakeWriter::default());
    let row = FormRow::of(
        "urn:uuid:1",
        &[("label", "K3 Testperson"), ("columns", "+49 30 1")],
    );
    writer.after.lock().unwrap().push(list(vec![row]));
    let records = FormRecords {
        provider: "person".into(),
        forms: vec![list(Vec::new())],
        writer: Some(writer.clone()),
        ..FormRecords::default()
    };
    let locale = crate::words::session_locale();
    let texts = crate::words::words(&locale);
    let comp = crate::compose::compose(&view, &crate::blocks::Blocks);
    let w = crate::window::app_styled(
        &texts,
        &locale,
        &view,
        &comp,
        Arc::new(records),
        Arc::new(crate::style::StyleCell::default()),
    )
    .unwrap();
    // "New" below the empty state, then the first row of the list that took its place
    let click = |x: u32, y: u32| {
        format!(
            r#"{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y}}},{{"type":"pointerDown","button":0}},{{"type":"pointerUp","button":0}},{{"type":"pause","duration":900}}"#
        )
    };
    let plan = parse(&format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{},{}]}}]}}"#,
        click(112, 267),
        click(112, 169),
    ))
    .unwrap();
    match play(&w, &plan, (1400, 900), &dir.join(picture), 2, 1) {
        Ok(()) => Some(writer.calls.lock().unwrap().len()),
        Err((message, _)) if message.to_lowercase().contains("adapter") => {
            eprintln!("skipped: no graphics adapter ({message})");
            None
        }
        Err((message, code)) => panic!("{message} ({code})"),
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn after_the_first_record_nothing_of_the_empty_page_takes_a_click() {
    if let Some(calls) = first_record_of_a_window("first-record.png") {
        assert_eq!(calls, 1);
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn a_second_window_of_the_same_description_takes_its_input_like_the_first() {
    for picture in ["window-one.png", "window-two.png"] {
        if let Some(calls) = first_record_of_a_window(picture) {
            assert_eq!(calls, 1, "{picture}");
        }
    }
}
