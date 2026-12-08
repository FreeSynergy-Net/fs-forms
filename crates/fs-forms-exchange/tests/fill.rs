//! Templates and fills: read, expand, check, export; every `fill-*` code.
use std::path::Path;

use fs_forms_exchange::{Format, read_layout, read_layout_with, read_template, write_layout};
use fs_forms_layout::{
    Coded, LayoutCode, LayoutDoc, Limits, OpenCatalog, SourceScope, TemplateRegistry,
};

/// A test template, not a content template of the product.
const TEMPLATE: &str = r#"schema = 4
kind = "template"
id = "probe"
version = "1.2.0"
exec = "fs-forms-run"
title = "{title}"

[[param]]
name = "title"
doc = "message key of the title"
[[param]]
name = "contract"
doc = "contract range"
[[param]]
name = "create"
doc = "create command"

[[source]]
elem = "source:1"
contract = "{contract}"
type = "Thing"
scope = "lanes:{selected-list}"

[[menu]]
elem = "menu:edit"
kind = "menu"
label = "menu-edit"

[[menu.entries]]
elem = "menu:new"
kind = "command"
source = 1
command = "{create}"

[[menu.entries]]
elem = "menu:old"
kind = "command"
source = 1
command = "delete"

[[page]]
elem = "page:main"
page = "main"
frame = "workbench"
navigation = "single"

[[page.place]]
elem = "block:main"
at = "main"
block = "grid"
source = 1

[[message]]
elem = "message:menu-edit/en"
key = "menu-edit"
lang = "en"
text = "Edit {$count}"
"#;

const FILL: &str = r#"schema = 4
kind = "fill"
uses = "probe@>=1.0, <2.0"
id = "things"
extends = "net.example.Things"

[param]
title = "things-title"
contract = "tasks@>=0.2, <0.3"
create = "add"

[[op]]
op = "remove"
kind = "menu"
elem = "menu:old"

[[op]]
op = "set"
kind = "block"
elem = "block:main"
field = "block"
value = "table"

[[message]]
elem = "message:menu-edit/en"
key = "menu-edit"
lang = "en"
text = "Change"

[[message]]
elem = "message:things-title/en"
key = "things-title"
lang = "en"
text = "Things"

[sample]
count = 3
"#;

fn registry(template: &str) -> TemplateRegistry {
    let t = read_template(
        &mut template.as_bytes(),
        Path::new("probe.toml"),
        Format::Toml,
    )
    .expect("template");
    TemplateRegistry::new(vec![t])
}

fn read(fill: &str, template: &str) -> Result<LayoutDoc, Vec<Coded<LayoutCode>>> {
    read_layout_with(
        &mut fill.as_bytes(),
        Path::new("things.fill.toml"),
        Format::Toml,
        &registry(template),
    )
}

fn codes(fill: &str, template: &str) -> Vec<(LayoutCode, String)> {
    read(fill, template)
        .expect_err("problems")
        .iter()
        .map(|c| (c.code, c.param("line").unwrap_or("-").to_owned()))
        .collect()
}

#[test]
fn a_fill_becomes_an_ordinary_description_that_checks_and_exports() {
    let doc = read(FILL, TEMPLATE).expect("expand");
    assert_eq!(doc.key.frontend, "things");
    assert_eq!(doc.key.extends, "net.example.Things");
    assert_eq!(doc.title_key, "things-title");
    assert_eq!(doc.sources[0].v.range, "tasks@>=0.2, <0.3");
    let scope = doc.sources[0].v.scope.as_ref().map(SourceScope::text);
    assert_eq!(scope, Some("lanes:{selected-list}"));
    let entries = &doc.menu[0].v.children;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].v.command, Some((1, "add".to_owned())));
    assert!(doc.sample.as_deref().is_some_and(|s| s.contains("count")));
    let layout = doc.check(&OpenCatalog, &Limits::default()).expect("check");
    let leaf = layout.doc().pages[0].v.leaves().next().expect("block");
    assert_eq!(leaf.v.block, "table");
    let texts: Vec<&str> = layout
        .doc()
        .messages
        .iter()
        .map(|m| m.v.message.as_str())
        .collect();
    assert_eq!(texts, ["Change", "Things"]);
    let mut out = Vec::new();
    write_layout(&layout, Format::Toml, false, &mut out).expect("write");
    let again = read_layout(&mut out.as_slice(), Path::new("x.toml"), Format::Toml)
        .expect("read")
        .check(&OpenCatalog, &Limits::default())
        .expect("check");
    let mut second = Vec::new();
    write_layout(&again, Format::Toml, false, &mut second).expect("write");
    assert_eq!(out, second);
}

#[test]
fn all_parameter_problems_at_once_with_their_lines() {
    let fill = FILL
        .replace("create = \"add\"", "creat = \"add\"")
        .replace("title = \"things-title\"", "title = \"\"");
    assert_eq!(
        codes(&fill, TEMPLATE),
        [
            (LayoutCode::FillParamMissing, "7".to_owned()),
            (LayoutCode::FillParamMissing, "7".to_owned()),
            (LayoutCode::FillParamUnknown, "10".to_owned()),
        ]
    );
}

#[test]
fn an_unknown_or_too_old_template_is_named() {
    let unknown = FILL.replace("probe@", "other@");
    assert_eq!(
        codes(&unknown, TEMPLATE),
        [(LayoutCode::FillTemplateUnknown, "3".to_owned())]
    );
    let version = FILL.replace(">=1.0, <2.0", ">=2.0, <3.0");
    assert_eq!(
        codes(&version, TEMPLATE),
        [(LayoutCode::FillTemplateVersion, "3".to_owned())]
    );
    let embedded = read_layout(&mut FILL.as_bytes(), Path::new("f.toml"), Format::Toml);
    assert_eq!(
        embedded.expect_err("no such template")[0].code,
        LayoutCode::FillTemplateUnknown
    );
}

#[test]
fn an_undeclared_or_broken_word_is_a_problem_of_the_template() {
    let template = TEMPLATE
        .replace("type = \"Thing\"", "type = \"{kind}\"")
        .replace("exec = \"fs-forms-run\"", "exec = \"{open\""); // a place no op of the fill removes
    let got: Vec<LayoutCode> = codes(FILL, &template).iter().map(|c| c.0).collect();
    assert_eq!(
        got,
        [LayoutCode::FillWordUnknown, LayoutCode::FillWordUnknown]
    );
}

#[test]
fn an_op_that_does_not_act_is_never_silent() {
    let fill = FILL
        .replace("elem = \"menu:old\"", "elem = \"menu:gone\"")
        .replace("field = \"block\"", "field = \"style\"");
    let problems = read(&fill, TEMPLATE).expect_err("conflicts");
    let got: Vec<(LayoutCode, &str)> = problems
        .iter()
        .map(|c| (c.code, c.param("cause").unwrap_or("")))
        .collect();
    assert_eq!(
        got,
        [
            (LayoutCode::FillOpConflict, "target-removed"),
            (LayoutCode::FillOpConflict, "field-unknown"),
        ]
    );
}

#[test]
fn a_template_is_no_frontend_and_has_no_program_or_sample() {
    let alone = read_layout(&mut TEMPLATE.as_bytes(), Path::new("p.toml"), Format::Toml);
    assert_eq!(
        alone.expect_err("refused")[0].param("cause"),
        Some("template-alone")
    );
    let with_program =
        TEMPLATE.replace("exec =", "extends = \"x\"\nexec =") + "\n[sample]\ncount = 1\n";
    let problems = read_template(
        &mut with_program.as_bytes(),
        Path::new("p.toml"),
        Format::Toml,
    )
    .expect_err("refused");
    assert_eq!(problems.len(), 2);
    assert!(
        problems
            .iter()
            .all(|c| c.param("cause") == Some("key-unknown"))
    );
}
