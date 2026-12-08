//! The words of the model, read back what is written.
//!
//! Pattern: Test Case (round trips of the 1:1 text forms).

use super::*;
use crate::ids::{ElemId, ElemKind, ElemRef};
use crate::overlay::Position;

#[test]
fn a_menu_kind_splits_into_the_pair_and_back() {
    let help = MenuKind::Standard(MenuStandard::Help);
    let program = MenuKind::Standard(MenuStandard::Program);
    assert_eq!(help.split(), ("standard", Some("help")));
    assert_eq!(program.split(), ("standard", Some("program")));
    assert_eq!(MenuKind::Separator.split(), ("separator", None));
    assert_eq!(MenuKind::from_split("standard", "help"), Some(help));
    assert_eq!(MenuKind::from_split("standard", "program"), Some(program));
    assert_eq!(MenuKind::from_split("view", "help"), Some(MenuKind::View));
    assert_eq!(MenuKind::from_split("standard", ""), None);
    assert_eq!(MenuKind::from_split("nothing", ""), None);
}

#[test]
fn a_person_scope_keeps_its_owner() {
    let who = Reference("urn:person:a".to_owned());
    let person = OverlayScope::Person(who.clone());
    assert_eq!((person.word(), person.owner()), ("person", Some(&who)));
    assert_eq!(OverlayScope::Instance.owner(), None);
    let read = OverlayScope::from_word(person.word(), || Ok::<_, ()>(who.clone()));
    assert_eq!(read, Ok(Some(person)));
    let instance = OverlayScope::from_word("instance", || Err(()));
    assert_eq!(instance, Ok(Some(OverlayScope::Instance)));
}

struct Named;
impl BindTexts for Named {
    type Error = ();
    fn path(&self) -> Result<String, ()> {
        Ok("p".to_owned())
    }
    fn role(&self) -> Result<String, ()> {
        Ok("r".to_owned())
    }
    fn name(&self) -> Result<String, ()> {
        Ok("n".to_owned())
    }
}

#[test]
fn every_binding_source_is_read_from_its_own_word() {
    let n = || "n".to_owned();
    let all = [
        BindFrom::Records,
        BindFrom::Field {
            path: "p".to_owned(),
            role: "r".to_owned(),
        },
        BindFrom::Grouping(n()),
        BindFrom::Order(n()),
        BindFrom::Command(n()),
        BindFrom::Lock,
        BindFrom::Condition,
    ];
    for from in all {
        let named = matches!(from.word(), "grouping" | "order" | "command");
        assert_eq!(from.name(), named.then_some("n"));
        assert_eq!(from.field(), (from.word() == "field").then_some(("p", "r")));
        assert_eq!(BindFrom::from_word(from.word(), &Named), Ok(Some(from)));
    }
    assert_eq!(BindFrom::from_word("nothing", &Named), Ok(None));
}

#[test]
fn every_op_names_itself() {
    let elem = ElemId::parse("a").expect("id");
    let target = ElemRef {
        kind: ElemKind::Menu,
        elem: elem.clone(),
    };
    let moved = OpKind::Move {
        target: target.clone(),
        anchor: elem.clone(),
        position: Position::After,
    };
    let inserted = OpKind::Insert {
        kind: ElemKind::Menu,
        new_elem: elem.clone(),
        anchor: elem,
        position: Position::After,
    };
    assert_eq!(moved.name().word(), "move");
    assert_eq!(inserted.name().word(), "insert");
    assert_eq!(OpKind::Remove { target }.name().word(), "remove");
}
