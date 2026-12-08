//! A word of a template is required exactly when it is still there after the ops of the fill (MT-1b), on the embedded manager.
//!
//! Pattern: none (tests).

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};
use fs_forms_layout::{Coded, LayoutCode, LayoutDoc};

const HEAD: &str = r#"schema = 4
kind = "fill"
uses = "manager@>=1.0, <2.0"
id = "keepers"
extends = "net.example.Keepers"

[param]
title = "keepers-title"
contract = "person@>=0.0.1, <0.1.0"
type = "Profile"
list-block = "grid"
list-columns = "none"
create-command = "person.profile.create"
update-command = "person.profile.update"
"#;

const DELETE: &str = "delete-command = \"person.profile.delete\"\n";

const NO_MENU_DELETE: &str = r#"
[[op]]
op = "remove"
kind = "menu"
elem = "menu:edit.delete"
"#;

const NO_ACTION_DELETE: &str = r#"
[[op]]
op = "remove"
kind = "action"
elem = "action:delete"

[[op]]
op = "remove"
kind = "action"
elem = "action:toolbar.delete"
"#;

fn read(parts: &[&str]) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    let fill = parts.concat();
    read_layout(&mut fill.as_bytes(), Path::new("k.fill.toml"), Format::Toml)
}

fn problems(parts: &[&str]) -> Vec<(LayoutCode, String, String)> {
    read(parts)
        .expect_err("problems")
        .iter()
        .map(|c| {
            let of = |k| c.param(k).unwrap_or("-").to_owned();
            (c.code, of("param"), of("line"))
        })
        .collect()
}

#[test]
fn a_word_the_ops_took_away_needs_no_value() {
    let doc = read(&[HEAD, NO_MENU_DELETE, NO_ACTION_DELETE]).expect("expand");
    assert_eq!(doc.actions.len(), 4);
}

#[test]
fn a_value_for_a_word_that_is_gone_is_refused_with_its_line() {
    assert_eq!(
        problems(&[HEAD, DELETE, NO_MENU_DELETE, NO_ACTION_DELETE]),
        [(
            LayoutCode::FillParamUnused,
            "delete-command".to_owned(),
            "15".to_owned()
        )]
    );
}

#[test]
fn a_word_still_used_elsewhere_stays_required() {
    for one in [NO_MENU_DELETE, NO_ACTION_DELETE] {
        assert_eq!(
            problems(&[HEAD, one]),
            [(
                LayoutCode::FillParamMissing,
                "delete-command".to_owned(),
                "7".to_owned()
            )]
        );
    }
}
