//! Where a host looks for the records a package brings: `sample/` beside the description, for the three ways to name a description.

use std::fs;
use std::path::{Path, PathBuf};

use fs_forms_run::package_dir;

fn root(name: &str, with_sample: bool) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("package-dir")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("forms")).unwrap();
    fs::write(d.join("forms/one.toml"), "").unwrap();
    if with_sample {
        fs::create_dir_all(d.join("sample")).unwrap();
    }
    d
}

#[test]
fn a_folder_finds_its_sample() {
    let d = root("folder", true);
    assert_eq!(package_dir(&d), Some(d.join("sample")));
}

#[test]
fn a_file_in_forms_finds_the_sample_of_the_package() {
    let d = root("file", true);
    assert_eq!(
        package_dir(&d.join("forms/one.toml")),
        Some(d.join("sample"))
    );
}

#[test]
fn a_file_beside_a_sample_folder_finds_it() {
    let d = root("beside", true);
    fs::write(d.join("one.toml"), "").unwrap();
    assert_eq!(package_dir(&d.join("one.toml")), Some(d.join("sample")));
}

#[test]
fn no_sample_folder_is_none() {
    let d = root("none", false);
    assert_eq!(package_dir(&d), None);
    assert_eq!(package_dir(&d.join("forms/one.toml")), None);
}
