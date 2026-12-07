//! `{$program}` in the title of a window started without `--extends`: the name comes from the loaded description.
//!
//! Pattern: Specification (the title of one loaded file).

use fs_forms_run::FileLink;

#[test]
fn the_title_names_the_program_the_description_extends() {
    let text = include_str!("../../../forms/settings/S-F1-liste.toml").replacen(
        "title = \"settings-title\"",
        "title = \"settings-title-program\"",
        1,
    );
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("title-start.toml");
    std::fs::write(&file, text).expect("write");
    let view = FileLink::new(&file, "en".to_owned())
        .load("", "settings")
        .expect("loads")
        .view;
    assert_eq!(view.title, "Settings \u{2013} Settings");
}
