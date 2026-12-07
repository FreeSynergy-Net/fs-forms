//! `page` (the rows of a form for a scope, the choices of a parameter with a `source`) passes through the hub: a read, so it goes from the
//! grip over the shared cache to the records of the module. Without it a window over the hub keeps `column` as free text.
//!
//! Test: example-based. Mutant (by hand, red): `Shared::page` or `Inner::page` removed -> the default `form-source-unknown` comes back.

use fs_forms_run::FormAt;
use std::sync::Arc;

use fs_forms_run::{
    Coded, FakeModule, FormRow, HoldCounts, Module, RecordHub, RecordKey, Records, SideItem,
};

struct Pages;

impl Records for Pages {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn page(&self, form_at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        let form = form_at.form;
        assert_eq!((form, scope), ("rows@1.0.0", "lanes:column:b1"));
        Ok(Some(vec![FormRow::of("todo", &[("label", "To do")])]))
    }
}

#[test]
fn the_page_of_the_records_reaches_the_view_through_the_hub() {
    let module: Arc<dyn Module> = FakeModule::new(
        Arc::new(HoldCounts::default()),
        Box::new(|_| Arc::new(Pages) as Arc<dyn Records>),
    );
    let hub = RecordHub::new();
    let key = RecordKey {
        range: "net.freesynergy.Tasks".into(),
        scope: Some("urn:a".into()),
    };
    let grip = hub.attach(&key, &module).expect("attached");

    for (name, records) in [("grip", grip.records()), ("cache", grip.cache())] {
        let rows = records
            .page(FormAt::unsaid("rows@1.0.0"), "lanes:column:b1")
            .unwrap_or_else(|e| panic!("{name}: {}", e.code))
            .expect("rows");
        assert_eq!(rows.len(), 1, "{name}");
    }
}
