//! The id of `--scope` arrives at the host that connects the sources: what [`super::open`] hands over, not what the want could do.
//!
//! Pattern: Test Spy (a `Sources` that keeps the wants it is asked for).

use std::sync::Mutex;

use super::*;
use crate::words::words;

struct Seen(Mutex<Vec<Want>>);

impl Sources for Seen {
    fn connect(
        &self,
        _range: &str,
        _socket: Option<&Path>,
        _running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        Ok(Arc::new(NoRecords))
    }
    fn connect_wanted(
        &self,
        wants: &[Want],
        _socket: Option<&Path>,
        _running: &Path,
    ) -> Result<Arc<dyn Records>, Coded> {
        self.0.lock().expect("lock").extend_from_slice(wants);
        Ok(Arc::new(NoRecords))
    }
}

#[test]
fn the_id_of_scope_reaches_the_source_that_asks_for_it() {
    let want = Want {
        n: 1,
        range: "text@>=0.1, <0.2".into(),
        data_type: "Document".into(),
        scope: String::new(),
        forms: Vec::new(),
        follows: None,
        template: Some(crate::feed::OPENED.into()),
    };
    let view = View {
        sources: vec![want.range.clone()],
        wants: vec![want],
        ..View::default()
    };
    let c = Config {
        scope: fs_types::BasicValue::parse("urn:uuid:1").ok(),
        ..Config::default()
    };
    let seen = Seen(Mutex::new(Vec::new()));
    let texts = words(&fs_components_words::Locale::english());
    let _ = open(&c, &view, &Described::none(), &texts, Path::new("x"), &seen);
    let got = seen.0.lock().expect("lock");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].scope, "urn:uuid:1");
    assert!(!got[0].reads_nothing());
}
