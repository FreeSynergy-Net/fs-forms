//! A question that names a form with its version (`rows@1.0.0`, as a parameter source does) reaches the part that serves the form,
//! also when the window holds several parts and no source is said.
//!
//! Pattern: none (tests; two parts, each a Test Double that notes what it was asked).

use std::sync::{Arc, Mutex};

use crate::composite::{CompositeRecords, RecordsPart};
use crate::form_at::{FormAt, SourceId};
use crate::form_data::{FormData, FormRow};
use crate::records::{Records, SideItem};
use crate::view::Coded;
use crate::write::fixture::data;

/// Serves one form (`name`) and answers every page with one row, noting the form it was asked for.
struct Serving {
    forms: Arc<Vec<FormData>>,
    asked: Mutex<Vec<String>>,
}

impl Serving {
    fn new(name: &str) -> Arc<Self> {
        let mut d = data();
        d.declared.form.name = name.to_owned();
        (d.declared.form.major, d.declared.form.minor) = (1, 0);
        Arc::new(Self {
            forms: Arc::new(vec![d]),
            asked: Mutex::default(),
        })
    }
}

impl Records for Serving {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.forms)
    }
    fn page(&self, at: FormAt<'_>, _scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        self.asked.lock().unwrap().push(at.form.to_owned());
        Ok(Some(vec![FormRow::of("r", &[])]))
    }
}

fn window() -> (CompositeRecords, Arc<Serving>, Arc<Serving>) {
    let (rows, cards) = (Serving::new("rows"), Serving::new("cards"));
    let composite = CompositeRecords::new(vec![
        RecordsPart::new([SourceId::from_layout(1)], rows.clone()),
        RecordsPart::new([SourceId::from_layout(2)], cards.clone()),
    ])
    .expect("two parts");
    (composite, rows, cards)
}

#[test]
fn a_form_with_its_version_and_no_source_said_reaches_the_part_that_serves_it() {
    let (composite, rows, cards) = window();

    let page = composite.page(FormAt::unsaid("rows@1.0.0"), "x");

    assert!(matches!(page, Ok(Some(_))), "{page:?}");
    assert_eq!(rows.asked.lock().unwrap().len(), 1);
    assert!(cards.asked.lock().unwrap().is_empty());
}

#[test]
fn a_bare_name_still_reaches_its_part_and_another_version_reaches_nobody() {
    let (composite, rows, _) = window();

    assert!(matches!(
        composite.page(FormAt::unsaid("rows"), "x"),
        Ok(Some(_))
    ));
    assert!(composite.page(FormAt::unsaid("rows@9.0.0"), "x").is_err());
    assert_eq!(rows.asked.lock().unwrap().len(), 1);
}
