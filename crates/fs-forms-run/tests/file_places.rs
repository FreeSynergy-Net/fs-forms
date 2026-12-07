//! Several layout places (frontend package beside the program folder): the frontend place wins, `layout =` is looked up in each,
//! "none found" is one coded answer, and nothing a description names leads out of a place. Real files under the target.
//! Mutants (run, all red): the program folder asked first; `inside` not asked; `link_inside` not called for the named file; a
//! frontend id not hidden by an earlier place; the places not handed to the window path.

use std::fs;
use std::path::{Path, PathBuf};

use fs_forms_run::{FileLink, LayoutLink, NoSources, run_code_in};

const BOARD: &str = include_str!("fixtures/board.toml");
const SCAFFOLD: &str = "[[frontend]]\nstandard = \"board\"\nlayout = \"forms/board.toml\"\n";

struct World {
    base: PathBuf,
    program: PathBuf,
    front: PathBuf,
}

/// A program folder with its blueprint (no layout yet) and an empty frontend place.
fn world(name: &str) -> World {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("file-places")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let program = base.join("programs/tasks");
    let front = base.join("frontends/tasks");
    fs::create_dir_all(program.join("forms")).unwrap();
    fs::create_dir_all(front.join("forms")).unwrap();
    fs::write(program.join("scaffold.toml"), SCAFFOLD).unwrap();
    World {
        base,
        program,
        front,
    }
}

fn put(place: &Path, name: &str, text: &str) {
    fs::write(place.join("forms").join(name), text).unwrap();
}

fn with_id(id: &str) -> String {
    BOARD.replacen("id = \"board\"", &format!("id = \"{id}\""), 1)
}

fn link(w: &World) -> FileLink {
    FileLink::new(&w.program, "en").with_frontend_places([w.front.clone()])
}

fn file(link: &FileLink, frontend: &str) -> PathBuf {
    link.load("", frontend).unwrap().file
}

#[test]
fn the_frontend_place_wins_and_without_it_the_program_folder_answers() {
    let w = world("wins");
    put(&w.program, "board.toml", BOARD);
    let rel = PathBuf::from("forms/board.toml");
    assert_eq!(file(&link(&w), ""), rel, "an empty place holds nothing");
    put(&w.front, "board.toml", BOARD);
    for asked in ["", "board"] {
        assert_eq!(file(&link(&w), asked), w.front.join("forms/board.toml"));
    }
    assert_eq!(file(&FileLink::new(&w.program, "en"), ""), rel);
}

#[test]
fn the_layout_the_blueprint_names_is_found_in_the_frontend_place_alone() {
    let w = world("front-only");
    put(&w.front, "board.toml", BOARD);
    // another frontend stays in the program package: it must not stand in for the missing one
    put(&w.program, "list.toml", &with_id("list"));
    let read = link(&w).load("net.freesynergy.Tasks", "").unwrap();
    assert_eq!(read.view.frontend, "board");
    assert_eq!(read.file, w.front.join("forms/board.toml"));
    assert_eq!(file(&link(&w), "list"), PathBuf::from("forms/list.toml"));
    assert_eq!(link(&w).available("").unwrap(), ["board", "list"]);
}

#[test]
fn nothing_in_any_place_is_one_coded_answer_that_names_them() {
    let w = world("none");
    put(&w.program, "list.toml", &with_id("list"));
    let gone = w.base.join("frontends/not-installed");
    let link = FileLink::new(&w.program, "en").with_frontend_places([gone.clone()]);
    for asked in ["", "board"] {
        let e = link.resolve("", asked).unwrap_err();
        assert_eq!(e.code(), "layout-missing", "{e}");
        let text = e.to_string();
        assert!(text.contains(&gone.display().to_string()), "{text}");
        assert!(text.contains(&w.program.display().to_string()), "{text}");
    }
    // no blueprint and no description at all: the same code
    fs::remove_file(w.program.join("scaffold.toml")).unwrap();
    fs::remove_file(w.program.join("forms/list.toml")).unwrap();
    let e = link.resolve("", "").unwrap_err();
    assert_eq!(e.code(), "layout-missing", "{e}");
}

#[test]
fn a_broken_file_of_the_winning_place_is_said_not_replaced() {
    let w = world("broken");
    put(&w.program, "board.toml", BOARD);
    put(&w.front, "board.toml", "schema = ");
    for asked in ["", "board"] {
        let e = link(&w).resolve("", asked).unwrap_err();
        assert_eq!(e.code(), "layout-unreadable", "{e}");
        assert!(e.to_string().contains("frontends"), "{e}");
    }
    fs::remove_file(w.program.join("scaffold.toml")).unwrap();
    let e = link(&w).resolve("", "board").unwrap_err();
    assert_eq!(e.code(), "layout-unreadable", "{e}");
}

#[test]
fn an_id_of_an_earlier_place_hides_it_and_two_in_one_place_stay_ambiguous() {
    let w = world("ids");
    fs::remove_file(w.program.join("scaffold.toml")).unwrap();
    put(&w.program, "old-name.toml", BOARD);
    put(&w.front, "board.toml", BOARD);
    assert_eq!(file(&link(&w), "board"), w.front.join("forms/board.toml"));
    let second = w.base.join("frontends/second");
    fs::create_dir_all(second.join("forms")).unwrap();
    put(&second, "other.toml", BOARD);
    let both =
        FileLink::new(&w.program, "en").with_frontend_places([second.clone(), w.front.clone()]);
    assert_eq!(
        file(&both, "board"),
        second.join("forms/other.toml"),
        "first wins"
    );
    put(&w.front, "again.toml", BOARD);
    let e = link(&w).resolve("", "board").unwrap_err();
    assert_eq!(e.code(), "frontend-ambiguous", "{e}");
}

#[test]
fn a_layout_path_that_leaves_the_place_is_refused() {
    let w = world("outside");
    // a real, readable description beside the places: only the check keeps it out
    let loot = w.base.join("frontends/loot.toml");
    fs::write(&loot, BOARD).unwrap();
    let absolute = loot.display().to_string().replace('\\', "/");
    for rel in ["../loot.toml", "forms/../../loot.toml", absolute.as_str()] {
        let text = format!("[frontend]\nlayout = \"{rel}\"\n");
        fs::write(w.program.join("scaffold.toml"), text).unwrap();
        let e = link(&w).resolve("", "").unwrap_err();
        assert!(e.to_string().contains("layout-path-outside"), "{rel}: {e}");
    }
}

#[cfg(unix)]
#[test]
fn no_link_inside_a_frontend_place_is_followed() {
    use std::os::unix::fs::symlink;
    let refused = |e: fs_forms_run::HostError| {
        assert!(e.to_string().contains("layout-link-refused"), "{e}");
    };
    let w = world("link-file");
    let loot = w.base.join("loot.toml");
    fs::write(&loot, BOARD).unwrap();
    symlink(&loot, w.front.join("forms/board.toml")).unwrap();
    put(&w.program, "board.toml", BOARD);
    for asked in ["", "board"] {
        refused(link(&w).resolve("", asked).unwrap_err());
    }
    // the same without a blueprint: the scan of `forms/` refuses it too
    fs::remove_file(w.program.join("scaffold.toml")).unwrap();
    refused(link(&w).resolve("", "board").unwrap_err());
    refused(link(&w).available("").unwrap_err());

    let w = world("link-dir");
    let elsewhere = w.base.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("board.toml"), BOARD).unwrap();
    fs::remove_dir(w.front.join("forms")).unwrap();
    symlink(&elsewhere, w.front.join("forms")).unwrap();
    refused(link(&w).resolve("", "").unwrap_err());
    fs::remove_file(w.program.join("scaffold.toml")).unwrap();
    refused(link(&w).resolve("", "board").unwrap_err());
}

#[test]
fn the_window_path_reads_the_places_the_host_gives() {
    let w = world("run");
    put(&w.front, "board.toml", BOARD);
    let args = [
        "--description".to_owned(),
        w.program.display().to_string(),
        "--check".to_owned(),
    ];
    let given = std::slice::from_ref(&w.front);
    assert_eq!(run_code_in(&args, &NoSources, given), 0);
    assert_eq!(run_code_in(&args, &NoSources, &[]), 1);
}
