//! The page text of the host must not be drawn over a dialog. Drawn through the host binary of the picture tests (`--picture` and
//! `--steps`: one full frame, as `fs-starter` draws it) on the people description P-F4: a right click on a contact row opens the row
//! menu, its line "Edit" (`person.update`) opens the edit dialog, filled from the row (the sample may be edited: `FS_SAMPLE_EDIT=1`).
//!
//! Tests: pixel test. Closed picture C (no input) and open picture D (dialog). Inside the dialog's box the dialog is opaque, so no
//! pixel of the page text of C (a pixel that is not the ground of C there) may come back unchanged in D (a handful by chance is allowed: the limit is 20). Without
//! `BLINC_MOTION_PROMOTION` the count is in the thousands, with it 0 (the host sets it as the first line of `main`:
//! the former `enable_motion_promotion` call). `FS_PICTURE_OUT=<dir>` keeps the pictures. Skipped without a graphics adapter.
//!
//! Mutant (red): the first line of `examples/sample_host.rs` `main` removed.
//!
//! Pattern: none (tests).

mod support;
mod unmarked;
use support::{Picture, draw_sample_env, out_dir};

/// The sample may be edited (the picture host of the row dialogs); nothing is written.
const ENV: &[(&str, &str)] = &[("FS_SAMPLE_EDIT", "1")];
const ROW: &str = "fs-people-1-urn:uuid:00000000-0000-7000-8000-000000000004";
/// The dialog box of the picture of 1300x760 (inside: no button line), read off the picture.
const BOX: (u32, u32, u32, u32) = (310, 80, 990, 650);

fn steps() -> String {
    let id = |e: &str| format!(r#"{{"element-6066-11e4-a52e-4f735466cecf":"{e}"}}"#);
    let click = |e: &str, button: u8| {
        format!(
            r#"{{"type":"pointerMove","origin":{},"x":0,"y":0}},{{"type":"pointerDown","button":{button}}},{{"type":"pointerUp","button":{button}}},{{"type":"pause","duration":600}}"#,
            id(e)
        )
    };
    format!(
        r#"{{"actions":[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{},{}]}}]}}"#,
        click(ROW, 2),
        click("fs-app-menu-entry-person.update", 0)
    )
}

fn lum(p: [u8; 3]) -> u32 {
    p.iter().map(|v| u32::from(*v)).sum::<u32>() / 3
}

fn at(p: &Picture, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * p.w + x) * 3) as usize;
    [p.rgb[i], p.rgb[i + 1], p.rgb[i + 2]]
}

#[test]
#[cfg_attr(
    windows,
    ignore = "wgpu Validation Error on windows-2022 without a GPU adapter"
)]
fn few_pixels_of_the_page_text_come_back_unchanged_inside_the_open_edit_dialog() {
    let (_keep, dir) = out_dir();
    let shipped = format!(
        "{}/../../forms/people/P-F4-kontakte.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = unmarked::contacts(&std::fs::read_to_string(shipped).unwrap());
    let desc = dir.join("P-F4-kontakte.toml");
    std::fs::write(&desc, text).unwrap();
    let desc = desc.to_str().unwrap().to_owned();
    let plan = dir.join("dialog-text-over-steps.json");
    std::fs::write(&plan, steps()).unwrap();
    let base = [
        "--description",
        desc.as_str(),
        "--sample-data",
        "--size",
        "1300x760",
    ];
    let Some(c) = draw_sample_env(
        &base,
        "light",
        &dir.join("dialog-text-over-closed.png"),
        ENV,
    ) else {
        return;
    };
    let mut with = base.to_vec();
    with.extend(["--steps", plan.to_str().unwrap()]);
    let d = draw_sample_env(&with, "light", &dir.join("dialog-text-over-open.png"), ENV).unwrap();
    assert_eq!((c.w, c.h), (d.w, d.h));
    let (x0, y0, x1, y1) = BOX;
    let ground = at(&c, x0, y0);
    let (mut same, mut total) = (0u32, 0u32);
    for y in y0..y1 {
        for x in x0..x1 {
            total += 1;
            let p = at(&c, x, y);
            // a strong pixel of the page text (far from the ground) that the dialog box shows unchanged
            if lum(p).abs_diff(lum(ground)) > 120 && p == at(&d, x, y) {
                same += 1;
            }
        }
    }
    eprintln!(
        "picture {}x{}; box {BOX:?}; unchanged page-text pixels {same} of {total}",
        d.w, d.h
    );
    // a pixel or two of the dialog may equal one of the page by chance (1 measured with the promotion on); text over the dialog is hundreds
    assert!(
        same < 20,
        "page text drawn over the dialog: {same} of {total} pixels in {BOX:?}"
    );
}
