//! Tests: the template is valid with the host word only, an unknown word is no template, `scoped` puts the chosen IRI in (and nothing
//! while nothing is chosen, and the new IRI after a change of the choice), a plain `follows` want is unchanged.
//!
//! Pattern: none (tests). Mutants (by hand, red): `fill` returning the template unchanged -> `scoped_puts_the_choice_into_the_template`; `reads_nothing` always `false` -> `reads_nothing_tells_a_template_without_scope_from_all`.

use super::{fill, is_valid, slip};
use crate::feed::Want;
use crate::page_scope::HostScope;
use fs_components_core::page_scope::PageScope;

const A: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";
const B: &str = "urn:uuid:22222222-2222-2222-2222-222222222222";

fn want(template: Option<&str>) -> Want {
    Want {
        n: 1,
        range: "planning@>=0.0.1, <0.1.0".into(),
        data_type: "Lane".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: Some("boards".into()),
        template: template.map(str::to_owned),
    }
}

#[test]
fn only_the_host_word_makes_a_template() {
    assert!(is_valid("lanes:column:{selected-list}"));
    assert!(!is_valid("lanes:column"), "no word: no template");
    assert!(!is_valid("lanes:{board}:{selected-list}"));
    assert_eq!(
        slip("lanes:{board}:{selected-list}").as_deref(),
        Some("{board}")
    );
    assert_eq!(
        slip("a:{open").as_deref(),
        Some("a:{open"),
        "broken: the raw text"
    );
    assert_eq!(slip("a:}").as_deref(), Some("a:}"));
    assert_eq!(slip("lanes:column"), None, "no braces: no slip");
}

#[test]
fn scoped_puts_the_choice_into_the_template() {
    let s = HostScope::new();
    let w = want(Some("lanes:column:{selected-list}"));
    assert_eq!(
        w.scoped(&*s).scope,
        "",
        "nothing chosen: the source reads nothing"
    );
    s.choose("boards", Some(A));
    assert_eq!(w.scoped(&*s).scope, format!("lanes:column:{A}"));
    s.choose("boards", Some(B));
    assert_eq!(
        w.scoped(&*s).scope,
        format!("lanes:column:{B}"),
        "the choice changed"
    );
    s.choose("boards", None);
    assert_eq!(w.scoped(&*s).scope, "");
    assert_eq!(fill("x:{selected-list}", "i"), "x:i");
}

#[test]
fn a_plain_follower_still_gets_the_bare_iri() {
    let s = HostScope::new();
    s.choose("boards", Some(A));
    assert_eq!(want(None).scoped(&*s).scope, A);
}

#[test]
fn reads_nothing_tells_a_template_without_scope_from_all() {
    let s = HostScope::new();
    let tpl = want(Some("lanes:column:{selected-list}"));
    assert!(tpl.scoped(&*s).reads_nothing(), "template, nothing chosen");
    s.choose("boards", Some(A));
    assert!(!tpl.scoped(&*s).reads_nothing(), "template, chosen");
    // a slip carries its raw text, never follows, so it never gets a scope
    let mut slip = want(Some("lanes:{board}"));
    slip.follows = None;
    s.choose("boards", Some(A));
    assert!(slip.scoped(&*s).reads_nothing(), "unknown word");
    // `scope = "all"` and the plain `selected-list`: scope "" is "all" there
    let mut all = want(None);
    all.follows = None;
    assert!(
        !all.scoped(&*s).reads_nothing(),
        "scope = all reads everything"
    );
    assert!(
        !want(None).scoped(&*HostScope::new()).reads_nothing(),
        "plain selected-list, nothing chosen"
    );
}
