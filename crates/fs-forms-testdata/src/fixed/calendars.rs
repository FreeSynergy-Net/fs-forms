//! `calendars.sample`: the calendars of the fixed sample of the contract `events` as records of type `Calendar` (the choice of a calendar).
//!
//! Pattern: Object Mother behind a Registry (the Adapter holds no data: names and ids are those of `fs_events::sample()`, so the key of a
//! record is the calendar the events of `events.sample` point at). A calendar in the trash is not offered; calendars have no time of
//! their own, so there is no fixed "now".

use fs_events::ids::calendar_iri;
use fs_events::sample::sample;
use fs_interfaces::forms::Form;
use fs_types::{BasicValue, Zone};

use super::{FixedSlice, FixedSource, Names};
use crate::assemble::{label_of, module_form, stored};
use crate::content::{self, ContentCtx};
use crate::error::{Failure, SampleCode, fail};
use crate::spec::Span;
use crate::value::{Moment, Record, Value};

/// The adapter on the calendars of the fixed sample of the contract `events`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CalendarsSample;

impl FixedSource for CalendarsSample {
    #[allow(clippy::unnecessary_literal_bound)] // the port says `&str`
    fn name(&self) -> &str {
        "calendars.sample"
    }

    #[allow(clippy::unnecessary_literal_bound)] // the port says `&str`
    fn data_type(&self) -> &str {
        "Calendar"
    }

    fn now(&self, _zone: &Zone) -> Result<Option<Moment>, Failure> {
        Ok(None)
    }

    fn fill(&self, form: &Form, window: &Span, zone: &Zone) -> Result<FixedSlice, Failure> {
        let label = label_of(form).map(|c| c.name.clone()).ok_or_else(|| {
            fail(
                SampleCode::Unsupported,
                "what",
                format!("{} has no channel that names a record", form.key()),
            )
        })?;
        let ctx = ContentCtx {
            zone: zone.id().to_owned(),
            label: Some(label.clone()),
            order: None,
            fields: Vec::new(),
        };
        let content = content::for_type("Calendar");
        let form_key = form.key();
        let mut objects = Vec::new();
        let calendars = sample().calendars;
        for (n, calendar) in calendars.iter().filter(|c| c.trash.is_none()).enumerate() {
            let record = Record::from([(label.clone(), Value::Text(calendar.name.clone()))]);
            let key = calendar_iri(calendar.id).canonical();
            let kind = (form_key.as_str(), "Calendar");
            objects.push(stored(
                &*content,
                &ctx,
                kind,
                *window,
                None,
                (n, &key),
                &record,
            )?);
        }
        Ok(FixedSlice {
            objects,
            declared: module_form(form, &*content, &ctx, "Calendar"),
            ctx,
            names: Names::new(),
        })
    }
}
