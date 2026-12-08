//! The CLICK path of "+ Add card": the board's own adapter (`FormEvents::new_card`, what the quick entry calls) over the write port
//! exactly as `draw_ctx` mounts it, the real `FormRecords` with the commands of planning 0.3.0 (`board` of `task.create` is bound to
//! the scope `boards`) and a spy as the module. No board is handed to a call by the test: only the page's choice is made.
//!
//! Pattern: none (tests).

use std::sync::Arc;

use fs_components_core::page_scope::PageScope;
use fs_components_kanban::{Answer, BoardEvents, FormEvents, FormSource, NewCard};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_module::CommandKind;

use super::{Ctx, draw_ctx, input_for};
use crate::SourceId;
use crate::after_write::AfterWrite;
use crate::command_params::param;
use crate::form_data::FormRecords;
use crate::place_info::PlaceInfo;
use crate::view::{ActionView, View};
use crate::write::fixture::{CREATE, FakeWriter, data, field};

const PLACE: &str = "block:board/main";
const BOARD_2: &str = "urn:uuid:board-2";

fn window(writer: &Arc<FakeWriter>, lang: &str) -> Ctx {
    let text = include_str!("../../tests/fixtures/b8/planning-0.3.0-commands.json");
    let mut declared =
        fs_module::read_commands(text, |_| CommandKind::Set).expect("planning commands");
    // the fake module names its fields itself: its `task.create` declares those names, as a real module does with its own
    let fields = ["title", "column"].map(|c| param(&field(&data(), c), false));
    for command in declared.iter_mut().filter(|c| c.key == CREATE) {
        command.params.extend(fields.clone());
    }
    let records = FormRecords {
        provider: "planning".into(),
        forms: vec![data()],
        writer: Some(writer.clone()),
        declared,
        ..FormRecords::default()
    };
    let view = View {
        actions: vec![ActionView {
            source: SourceId::UNSAID,
            trigger: "quick-add".into(),
            at: Some(PLACE.into()),
            command: CREATE.into(),
            open: None,
            confirm: false,
            label: String::new(),
            hint: String::new(),
        }],
        ..View::default()
    };
    let locale = Locale::from_posix(lang).expect("a locale");
    crate::window::ctx_of(
        &crate::words::words(&locale),
        &locale,
        &view,
        Arc::new(records),
        Arc::new(crate::style::StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(crate::clock::SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    )
}

/// Enter in the quick entry of the column `todo` of the mounted board.
fn add_card(ctx: &Ctx) -> Answer {
    let info = PlaceInfo::default();
    let drawn = draw_ctx(
        ctx,
        "board",
        (PLACE, SourceId::UNSAID),
        (StyleId::Craft.into(), false),
        &info,
    );
    let said = drawn.say.clone();
    let say = Arc::new(move |k: &str| said(k));
    let input = input_for(&*ctx.records, ("board", SourceId::UNSAID), &ctx.feeds);
    let source = Arc::new(FormSource::new(input, drawn.write.clone(), say.clone()));
    FormEvents::new(drawn.write.clone(), source, say).new_card(&NewCard::new(
        "todo",
        "Buy bread",
        false,
    ))
}

#[test]
fn add_card_creates_the_task_on_the_board_chosen_on_the_page() {
    let writer = Arc::new(FakeWriter::default());
    let ctx = window(&writer, "en");
    // two boards exist; the reader looks at the second one
    ctx.scope.choose("boards", Some("urn:uuid:board-1"));
    ctx.scope.choose("boards", Some(BOARD_2));
    assert_eq!(add_card(&ctx), Answer::Accepted);
    let calls = writer.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].command, CREATE);
    let sent = |name: &str| {
        calls[0]
            .args
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(sent("board"), [BOARD_2], "{:?}", calls[0].args);
    assert_eq!(sent(&field(&data(), "title")), ["Buy bread"]);
    assert_eq!(sent(&field(&data(), "column")), ["todo"]);
}

#[test]
fn add_card_with_nothing_chosen_says_one_sentence_and_sends_nothing() {
    for (lang, sentence) in [
        (
            "en",
            "Nothing is chosen for this yet: choose or create it on this page first",
        ),
        (
            "de",
            "Dafür ist noch nichts gewählt: wähle oder erstelle es zuerst auf dieser Seite",
        ),
    ] {
        let writer = Arc::new(FakeWriter::default());
        let ctx = window(&writer, lang);
        let answer = add_card(&ctx);
        assert!(
            writer.calls.lock().unwrap().is_empty(),
            "nothing may be sent"
        );
        match answer {
            Answer::Refused(reason) => {
                assert_eq!(reason.code, "context-unbound");
                assert_eq!(reason.said(), sentence);
            }
            other => panic!("{other:?}"),
        }
    }
}
