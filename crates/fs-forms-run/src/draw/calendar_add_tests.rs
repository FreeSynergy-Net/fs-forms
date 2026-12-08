//! The CLICK path of "new appointment": the month description as it is shipped, its blocks mounted as the page draws them (the
//! calendar `select` first), then a double click on a day (`WriteEvents::quick_add`, what the grid calls), the dialog, its answer
//! and a spy as the module. The test chooses no calendar: the page does.
//!
//! Pattern: none (tests).

use std::sync::{Arc, Mutex};

use fs_components_calendar_grid::write_events::WriteEvents;
use fs_components_calendar_grid::{Day, GridEvents, Slot};
use fs_components_core::ask::{AskField, AskItem};
use fs_components_core::form_write::{WriteArg, WriteValue};
use fs_components_core::overlays::{AskRequest, Overlays};
use fs_components_core::page_scope::PageScope;
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_module::CommandKind;

use super::{Ctx, draw_ctx, mount};
use crate::after_write::AfterWrite;
use crate::form_data::{FormData, FormRecords, FormRow};
use crate::write::fixture::FakeWriter;
use crate::{FileLink, SourceId};

mod empty_month;
mod month_fits;

const PLACE: &str = "block:month/main";
const WORK: &str = "urn:uuid:calendar-work";

fn form(source: u32, name: &str, kind: &str, map: &[(&str, &str)]) -> FormData {
    let declared = ModuleForm {
        form: FormRef {
            name: name.into(),
            major: 1,
            minor: u8::from(name == "bars-in-time").into(),
        },
        data_type: kind.into(),
        map: map
            .iter()
            .map(|(c, f)| ((*c).to_owned(), vec![(*f).to_owned()]))
            .collect(),
        fields: map
            .iter()
            .map(|(_, f)| ((*f).to_owned(), Basic::Text))
            .collect(),
    };
    let mut data = FormData::read_only(declared, Vec::new());
    data.source = source;
    data.data_type = kind.into();
    data
}

/// The events (none yet) and two calendars, as `catalog/forms.json` of the module `event` declares them.
pub(super) fn records(writer: &Arc<FakeWriter>) -> FormRecords {
    let mut events = form(
        1,
        "bars-in-time",
        "Event",
        &[
            ("items", "Event"),
            ("start", "start"),
            ("end", "end"),
            ("label", "title"),
            ("create", "event.create"),
        ],
    );
    events.commands = vec!["event.create".into(), "calendar.create".into()];
    events.may = vec!["event.create".into()];
    let mut calendars = form(
        2,
        "rows",
        "Calendar",
        &[("items", "Calendar"), ("label", "name")],
    );
    calendars.rows = vec![
        FormRow::of(WORK, &[("name", "Work")]),
        FormRow::of("urn:uuid:calendar-home", &[("name", "Home")]),
    ];
    let text = include_str!("../../tests/fixtures/b8/event-0.1.2-commands.json");
    FormRecords {
        provider: "event".into(),
        forms: vec![events, calendars],
        writer: Some(writer.clone()),
        declared: fs_module::read_commands(text, |_| CommandKind::Set).expect("event commands"),
        ..FormRecords::default()
    }
}

#[derive(Default)]
struct Asked(Mutex<Vec<AskRequest>>);

impl Overlays for Asked {
    fn ask(&self, request: AskRequest) {
        self.0.lock().unwrap().push(request);
    }

    fn open_menu(&self, _: fs_components_core::overlays::MenuRequest) {}

    fn toast(&self, _: &str, _: bool) {}
}

/// What the dialog sends: every field with a value or a start value, hidden ones too, and the title the reader typed.
fn answer(items: &[AskItem]) -> Vec<WriteArg> {
    fn walk(item: &AskItem, out: &mut Vec<WriteArg>) {
        match item {
            AskItem::Field(AskField {
                name,
                values,
                default,
                ..
            }) => {
                let chosen = if values.is_empty() { default } else { values };
                out.extend(chosen.iter().map(|value| WriteArg {
                    name: name.clone(),
                    value: value.clone(),
                }));
            }
            AskItem::Group(group) => group.items.iter().for_each(|i| walk(i, out)),
        }
    }
    let mut out = vec![WriteArg {
        name: "title".into(),
        value: WriteValue::Text("Dentist".into()),
    }];
    for item in items {
        walk(item, &mut out);
    }
    out
}

fn window(writer: &Arc<FakeWriter>, frontend: &str) -> (Ctx, crate::compose::Composition) {
    window_over(records(writer), frontend)
}

pub(super) fn window_over(
    records: FormRecords,
    frontend: &str,
) -> (Ctx, crate::compose::Composition) {
    let dir = format!("{}/../../forms/calendar", env!("CARGO_MANIFEST_DIR"));
    // an unsaid program: the id the description extends is not what this path is about
    let loaded = FileLink::new(dir, "en")
        .load("", frontend)
        .expect("the description");
    let locale = Locale::from_posix("en").expect("a locale");
    let ctx = crate::window::ctx_of(
        &crate::words::words(&locale),
        &locale,
        &loaded.view,
        Arc::new(records),
        Arc::new(crate::style::StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    );
    (ctx, crate::compose::compose(&loaded.view, &crate::Blocks))
}

#[test]
fn a_double_click_on_a_day_creates_the_appointment_in_the_calendar_the_page_shows() {
    let writer = Arc::new(FakeWriter::default());
    let (ctx, comp) = window(&writer, "calendar-month");
    let texts = crate::words::words(&ctx.locale);
    // the page draws its blocks: the select makes the choice at its start
    for part in crate::parts::parts_with(
        &texts,
        &comp.screens[0].nodes,
        &crate::panel::Panels::default(),
    ) {
        if let crate::parts::Part::Block {
            block: name,
            elem,
            info,
            source,
            ..
        } = &part
            && name == "select"
        {
            assert!(mount(&ctx, name, (elem, *source), info).is_some());
        }
    }
    assert_eq!(ctx.scope.chosen("calendars").as_deref(), Some(WORK));

    let info = crate::place_info::PlaceInfo::default();
    let mut drawn = draw_ctx(
        &ctx,
        "calendar-grid",
        (PLACE, SourceId::from_layout(1)),
        (StyleId::Craft.into(), false),
        &info,
    );
    let asked = Arc::new(Asked::default());
    drawn.overlays = asked.clone();
    WriteEvents::new(&drawn).quick_add(Slot {
        day: Day::new(2026, 12, 8).expect("a day"),
        minute: None,
    });
    let asked = asked.0.lock().unwrap();
    let request = asked.first().expect("the dialog opens");
    (request.on_submit)(answer(&request.ask.items)).expect("accepted");
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].command, "event.create");
    let sent: Vec<&str> = calls[0]
        .args
        .iter()
        .filter(|(n, _)| n == "calendar")
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(sent, [WORK], "{:?}", calls[0].args);
}

/// With a calendar and no appointment the page IS empty, keeps the calendar choice and offers the first appointment.
#[test]
fn every_calendar_page_without_an_appointment_offers_the_first_one() {
    for (frontend, page) in [
        ("calendar-month", "month"),
        ("calendar-week", "week"),
        ("calendar-agenda", "agenda"),
        ("calendar-gantt", "gantt"),
    ] {
        let writer = Arc::new(FakeWriter::default());
        let (ctx, comp) = window(&writer, frontend);
        let texts = crate::words::words(&ctx.locale);
        let parts = crate::parts::parts_with(
            &texts,
            &comp.screens[0].nodes,
            &crate::panel::Panels::default(),
        );
        let has = |s| crate::unfinished::has_rows(&*ctx.records, s);
        let shown = crate::empty_page::shown(&parts, &ctx.actions, &has);
        let has_block = |want: &str| {
            shown
                .iter()
                .any(|p| matches!(p, crate::parts::Part::Block { block, .. } if block == want))
        };
        assert!(has_block("empty-state"), "{frontend}");
        assert!(has_block("select"), "{frontend}: the choice stays");
        let elem = format!("block:{page}/empty");
        let offers = crate::create_ask::offers(&ctx, "bars-in-time", &elem);
        let said: Vec<_> = offers
            .iter()
            .map(|o| (o.name.as_str(), o.needs.as_deref(), o.unaskable))
            .collect();
        assert_eq!(
            said,
            [("event-create", Some("calendars"), false)],
            "{frontend}"
        );
    }
}
