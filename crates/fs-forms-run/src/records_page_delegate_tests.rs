//! `delegate_gestures!` forwards `page`: a wrapper over records answers the rows the records inside read for the form and the scope.
//! Without it the starter's `HeldRecords` would answer the default (`form-source-unknown`) and a parameter with a `source` stays free text.
//!
//! Pattern: none (tests; a Test Double stands for the records). Mutant (by hand, red): the `page` arm removed from the macro -> the
//! wrapper answers the default, the first test fails.

use crate::FormAt;
use std::sync::{Arc, Mutex};

use crate::form_data::FormRow;
use crate::records::{Records, SideItem};
use crate::view::Coded;

type Asked = Mutex<Vec<(String, String)>>;

/// Records that answer one row for every page and note what they were asked.
#[derive(Default)]
struct PageFake {
    asked: Asked,
}

impl Records for PageFake {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn page(&self, form_at: FormAt<'_>, scope: &str) -> Result<Option<Vec<FormRow>>, Coded> {
        let form = form_at.form;
        self.asked
            .lock()
            .unwrap()
            .push((form.to_owned(), scope.to_owned()));
        Ok(Some(vec![FormRow::of("todo", &[("label", "To do")])]))
    }
}

struct Wrapper {
    inner: Arc<PageFake>,
}

impl Records for Wrapper {
    fn side(&self) -> Vec<SideItem> {
        self.inner.side()
    }
    crate::delegate_gestures!(me => me.inner);
}

#[test]
fn a_wrapper_with_the_macro_forwards_page_to_the_records_inside() {
    let fake = Arc::new(PageFake::default());
    let wrapper = Wrapper {
        inner: Arc::clone(&fake),
    };

    let rows = wrapper
        .page(FormAt::unsaid("rows@1.0.0"), "lanes:column:b1")
        .expect("no refusal")
        .expect("rows");

    assert_eq!(rows.len(), 1, "the rows of the records inside come back");
    assert_eq!(
        *fake.asked.lock().unwrap(),
        vec![("rows@1.0.0".to_owned(), "lanes:column:b1".to_owned())],
        "the records inside were asked for this form and scope"
    );
}

#[test]
fn records_without_page_answer_the_default_so_the_test_above_proves_the_forwarding() {
    struct Plain;
    impl Records for Plain {
        fn side(&self) -> Vec<SideItem> {
            Vec::new()
        }
    }
    let refused = Plain.page(FormAt::unsaid("rows@1.0.0"), "s").unwrap_err();
    assert_eq!(refused.code, "form-source-unknown");
}
