//! A look is chosen by the name of an installed theme: no list in the host.

use fs_components_styles::{FolderRegistry, Origin};
use fs_forms_run::{Command, Config, Looks, parse_with};

/// Looks over folders of the test only: a style `paper`, an icon set `ink`.
fn looks(root: &std::path::Path) -> Looks {
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(path, text).expect("file");
    };
    write("styles/paper/paper.css", ":root { --background: #fbf7ee; }");
    write("icons/ink/index.theme", "[Icon Theme]\nName=ink\n");
    let folder = || Box::new(FolderRegistry::new(root, Origin::User));
    Looks::of(folder(), folder())
}

fn window(looks: &Looks, words: &[&str]) -> Result<Config, String> {
    let mut all = vec!["--description".to_owned(), "forms".to_owned()];
    all.extend(words.iter().map(|w| (*w).to_owned()));
    match parse_with(&all, looks)? {
        Command::Window(c) => Ok(c),
        other => Err(format!("{other:?}")),
    }
}

#[test]
fn an_installed_theme_is_a_style_and_is_read_from_its_file() {
    let dir = tempfile::tempdir().expect("dir");
    let looks = looks(dir.path());
    let c = window(&looks, &["--style", "paper", "--icon-set", "ink"]).expect("installed");
    let name = c.style.expect("a name");
    assert_eq!(name.as_str(), "paper");
    assert_eq!(c.icon_set.expect("a set").name, "ink");
    let found = looks.style(&name).expect("read");
    let ground = found.style.style().light.ground;
    assert_eq!((ground.r, ground.g, ground.b), (0xfb, 0xf7, 0xee));
    // a theme that sets one token lies on the default one, and says so
    assert_ne!(found.notes, [] as [fs_components_styles::StackNote; 0]);
    // kept once: the same style every time
    assert_eq!(looks.style(&name).expect("again").style, found.style);
}

#[test]
fn a_name_that_is_not_installed_lists_what_there_is() {
    let dir = tempfile::tempdir().expect("dir");
    let looks = looks(dir.path());
    let said = window(&looks, &["--style", "papper"]).expect_err("unknown");
    for name in ["admin", "craft", "paper", "papper"] {
        assert!(said.contains(name), "{said}");
    }
    let said = window(&looks, &["--icon-set", "nib"]).expect_err("unknown");
    assert!(said.contains("ink"), "{said}");
    assert!(window(&looks, &["--sound-set", "none"]).is_err());
    assert!(window(&looks, &["--color-scheme", "grey"]).is_err());
    assert!(window(&looks, &["--color-scheme", "dark"]).is_ok());
}

#[test]
fn the_help_has_every_word_the_starter_may_hand_on() {
    for word in ["--style", "--color-scheme", "--icon-set", "--sound-set"] {
        assert!(fs_forms_run::HELP.contains(word), "{word}");
    }
}
