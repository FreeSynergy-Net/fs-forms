//! Which file answers `(extends, frontend)`: the program folder, with the frontend places before it.
//!
//! The places are asked in order, the program folder last. `scaffold.toml` is the program's and is read from its folder only; the
//! relative path it names is looked up in every place and the first place that HAS the file decides (a broken file there is said,
//! the program's copy is not taken instead). In the `forms/` folders a file hides the file of the same name in a later place and a
//! frontend id hides the same id in a later place. Nothing found anywhere is one answer, `layout-missing`, that names every place.
//!
//! Pattern: Composite (several layout places, one answer) - deviation: the places are folders, not a tree.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use fs_forms_exchange::scaffold_layout;
use fs_forms_layout::{Layout, Limits};

use super::file_io::{
    describe, inside, link_inside, missing, read_file, read_small, refused_link, unreadable,
};
use crate::error::HostError;

/// Whether something is at `path`. Only "not found" is no: a place that cannot be looked at is said, never skipped.
fn present(path: &Path) -> Result<bool, HostError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(unreadable(path, vec!["layout-read-failed".to_owned()])),
    }
}

/// `layout-missing` naming everything that was looked at (one path stays as it is).
fn missing_in(looked: &[PathBuf]) -> HostError {
    if let [one] = looked {
        return missing(one);
    }
    let all: Vec<String> = looked.iter().map(|p| p.display().to_string()).collect();
    HostError::DescriptionMissing {
        path: format!("[{}]", all.join(", ")),
    }
}

/// The folder of a place that holds its descriptions: `forms/` when there is one, else the place itself.
fn forms_dir(place: &Path) -> Result<PathBuf, HostError> {
    link_inside(place, Path::new("forms"))?;
    let forms = place.join("forms");
    Ok(if forms.is_dir() {
        forms
    } else {
        place.to_path_buf()
    })
}

fn descriptions_in(dir: &Path) -> Result<Vec<PathBuf>, HostError> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        // the blueprint is not a description
        if path.file_name().is_some_and(|n| n == "scaffold.toml") {
            continue;
        }
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        match entry.file_type() {
            Ok(t) if t.is_symlink() => return Err(refused_link(&path)),
            Ok(t) if t.is_file() => files.push(path),
            _ => {}
        }
    }
    files.sort();
    Ok(files)
}

/// The descriptions of all places, each with the number of its place (lower wins); a file name seen before is left out.
fn all_descriptions(root: &Path, front: &[PathBuf]) -> Result<Vec<(usize, PathBuf)>, HostError> {
    let mut out: Vec<(usize, PathBuf)> = Vec::new();
    let places = front.iter().map(PathBuf::as_path).chain([root]);
    for (rank, place) in places.enumerate() {
        // the program folder was looked at by the caller; a frontend place may be absent (no frontend package installed)
        let added = rank < front.len();
        if added && !present(place)? {
            continue;
        }
        let dir = forms_dir(place)?;
        if added && fs::read_dir(&dir).is_err() {
            return Err(unreadable(&dir, vec!["layout-read-failed".to_owned()]));
        }
        for file in descriptions_in(&dir)? {
            if !out.iter().any(|(_, f)| f.file_name() == file.file_name()) {
                out.push((rank, file));
            }
        }
    }
    Ok(out)
}

/// Whether the layout is the one asked for (an empty word asks for nothing).
fn asked_for(layout: &Layout, extends: &str, frontend: &str) -> bool {
    let key = &layout.doc().key;
    (extends.is_empty() || key.extends == extends)
        && (frontend.is_empty() || key.frontend == frontend)
}

/// The file the blueprint of the program names: in the first place that has it. With no frontend place the path in the program
/// folder is answered whether it is there or not (reading it says so).
fn named_file(root: &Path, front: &[PathBuf], rel: &str) -> Result<PathBuf, HostError> {
    let places = front.iter().map(PathBuf::as_path).chain([root]);
    let mut looked = Vec::new();
    for place in places {
        link_inside(place, Path::new(rel))?;
        let file = place.join(rel);
        if front.is_empty() || present(&file)? {
            return Ok(file);
        }
        looked.push(file);
    }
    Err(missing_in(&looked))
}

/// The layout a path leads to; `extends` and `frontend` (may be empty) pick one of several files or refuse the one file.
pub(super) fn locate(
    root: &Path,
    front: &[PathBuf],
    limits: &Limits,
    extends: &str,
    frontend: &str,
) -> Result<(PathBuf, Layout), HostError> {
    if root.is_file() {
        let layout = read_file(root, limits)?;
        return if asked_for(&layout, extends, frontend) {
            Ok((root.to_path_buf(), layout))
        } else {
            Err(missing(root))
        };
    }
    if !root.is_dir() {
        return Err(missing(root));
    }
    let scaffold = root.join("scaffold.toml");
    link_inside(root, Path::new("scaffold.toml"))?;
    if let Some(text) = read_small(&scaffold)? {
        let named = scaffold_layout(&text, frontend)
            .map_err(|c| unreadable(&scaffold, vec![describe(&c)]))?;
        if let Some(rel) = named {
            if !inside(&rel) {
                return Err(unreadable(
                    &scaffold,
                    vec![format!("layout-path-outside path={rel}")],
                ));
            }
            let file = named_file(root, front, &rel)?;
            let layout = read_file(&file, limits)?;
            // the blueprint names the standard: it wins only when it is what was asked for (empty asks for the standard)
            if asked_for(&layout, extends, frontend) {
                return Ok((file, layout));
            }
        }
    }
    let mut found: Vec<(usize, PathBuf, Layout)> = Vec::new();
    // with a frontend asked for, only the chosen description counts: a neighbour that cannot be read does not lock it (its error is
    // said only when nothing else was found, it may have been the one asked for); without one every description is read
    let mut broken: Option<HostError> = None;
    for (rank, file) in all_descriptions(root, front)? {
        match read_file(&file, limits) {
            Ok(layout) if asked_for(&layout, extends, frontend) => {
                // the same frontend in an earlier place hides this one; two in ONE place stay two (ambiguous)
                let hidden = found
                    .iter()
                    .any(|(r, _, l)| *r < rank && l.doc().key == layout.doc().key);
                if !hidden {
                    found.push((rank, file, layout));
                }
            }
            Ok(_) => {}
            Err(e) if frontend.is_empty() => return Err(e),
            Err(e) => broken = broken.or(Some(e)),
        }
    }
    match found.len() {
        1 => {
            let (_, file, layout) = found.remove(0);
            Ok((file, layout))
        }
        0 if !frontend.is_empty() => Err(broken.unwrap_or(HostError::FrontendUnknown {
            id: frontend.to_owned(),
            available: available(root, front, limits, extends)?,
        })),
        _ if !frontend.is_empty() => Err(HostError::FrontendAmbiguous {
            id: frontend.to_owned(),
            files: found
                .iter()
                .map(|(_, f, _)| {
                    let rel = f.strip_prefix(root).unwrap_or(f);
                    rel.to_string_lossy().replace('\\', "/")
                })
                .collect(),
        }),
        0 => {
            let mut looked = front.to_vec();
            looked.push(forms_dir(root)?);
            Err(missing_in(&looked))
        }
        _ => {
            let mut candidates: Vec<String> = found
                .iter()
                .map(|(_, _, l)| l.doc().key.frontend.clone())
                .collect();
            candidates.sort();
            candidates.dedup();
            Err(HostError::LayoutAmbiguous {
                extends: extends.to_owned(),
                candidates,
            })
        }
    }
}

/// The ids of all frontends the places describe, sorted (what `frontend-unknown` offers).
pub(super) fn available(
    root: &Path,
    front: &[PathBuf],
    limits: &Limits,
    extends: &str,
) -> Result<Vec<String>, HostError> {
    if root.is_file() {
        let layout = read_file(root, limits)?;
        return Ok(if asked_for(&layout, extends, "") {
            vec![layout.doc().key.frontend.clone()]
        } else {
            Vec::new()
        });
    }
    let mut ids: Vec<String> = Vec::new();
    // a description that cannot be read names no frontend (it is said where it is read, never hides the others)
    for (_, file) in all_descriptions(root, front)? {
        if let Some(layout) = read_file(&file, limits)
            .ok()
            .filter(|l| asked_for(l, extends, ""))
        {
            ids.push(layout.doc().key.frontend.clone());
        }
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}
