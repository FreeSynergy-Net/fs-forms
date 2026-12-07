//! Tests: the delete question of the REAL words of a module (`texts/en.mf2`, `texts/de.mf2` of fs-module-event at 5370845b, copied
//! unchanged into `event_texts/`) through the way the window builds it (`SayChain` over the host words and the module words, like
//! `window::ctx_of`), not a fake `say`. The question with the title of the record in both languages, a title with special characters,
//! and no title at all: then the question of the module without the title, never the bare word of the command.
//!
//! Pattern: none (tests). Mutants (by hand, red): `question_text` giving `None` for a missing title (the bare word comes back);
//! the variable not replaced; a replaced `{$name}` left in the text.

use crate::{FormAt, SourceId};

use std::collections::HashMap;
use std::sync::Arc;

use fs_components_core::form_write::{FormWrite, Gesture};
use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Locale, Words};

use super::WriteGate;
use super::record_params_tests::{ASK, commands, gate};
use crate::module_words::{SayChain, SayWith};
use crate::write::fixture::{FakeWriter, REMOVE, first};

const EN: &str = include_str!("event_texts/en.mf2");
const DE: &str = include_str!("event_texts/de.mf2");

fn say_in(tag: &str) -> Arc<dyn SayWith> {
    let locale = Locale::parse(tag).expect("a locale");
    let sources = [
        Source {
            language: "en",
            text: EN,
        },
        Source {
            language: "de",
            text: DE,
        },
    ];
    let module: Arc<dyn Words> = Arc::new(Mf2Texts::new(&sources, &locale));
    let chain = SayChain::new(HashMap::new(), Some(module));
    Arc::new(chain)
}

/// The test module declares `x.ask.delete`; the real words call the same question `event.ask.delete`.
struct Remap(Arc<dyn SayWith>);

impl SayWith for Remap {
    fn say_with(&self, key: &str, args: &fs_components_words::Args) -> String {
        self.0
            .say_with(if key == ASK { "event.ask.delete" } else { key }, args)
    }
}

fn gate_in(tag: &str) -> WriteGate {
    let mut g = gate(&Arc::new(FakeWriter::default()), commands());
    // the real module words use the id of the declaration of the test module
    let said = say_in(tag);
    g.say = Arc::new(Remap(said));
    g
}

fn message(g: &WriteGate) -> String {
    g.ask_of(Gesture::menu_entry(REMOVE), Some(&first()))
        .unwrap()
        .expect("a delete asks")
        .confirm
        .expect("a confirmation")
        .message
}

#[test]
fn the_real_words_make_the_question_with_the_title_in_english_and_german() {
    let title = fill_title(&gate_in("en"));
    assert_ne!(title, "");
    assert_eq!(
        message(&gate_in("en")),
        format!("Delete the appointment \u{201c}{title}\u{201d}?")
    );
    assert_eq!(
        message(&gate_in("de")),
        format!("Termin \u{201e}{title}\u{201c} wirklich l\u{f6}schen?")
    );
}

/// The title the records name the first record with.
fn fill_title(g: &WriteGate) -> String {
    let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
    let field = g
        .records
        .naming_field(FormAt::unsaid(&g.form))
        .expect("a naming field");
    let name = g
        .records
        .prefill(FormAt::unsaid(&g.form), &first(), &field)
        .remove(0);
    assert!(g.question_text(decl.as_ref(), Some(&first())).is_some());
    name
}

#[test]
fn without_a_title_the_question_of_the_module_is_shown_not_the_bare_word() {
    for (tag, start) in [("en", "Delete the appointment"), ("de", "Termin")] {
        let g = gate_in(tag);
        let decl = g.records.command_decl(SourceId::UNSAID, REMOVE);
        let m = g.question_text(decl.as_ref(), None).expect("the question");
        assert!(!m.contains("{$"), "no raw placeholder: {m}");
        assert!(m.starts_with(start), "{m}");
        assert!(
            !m.contains('\u{201c}') || tag == "de",
            "no empty quotes: {m}"
        );
        assert!(
            !m.contains("\u{201e}\u{201c}") && !m.contains("\u{201c}\u{201d}"),
            "{m}"
        );
    }
}

#[test]
fn a_title_with_special_characters_comes_through_as_it_is() {
    let said = say_in("en");
    let title = "A \u{201c}b\u{201d} {$x} \\ \u{fc}\u{1f600}";
    let args = fs_components_words::Args::new().text("name", title);
    assert_eq!(
        said.say_with("event.ask.delete", &args),
        format!("Delete the appointment \u{201c}{title}\u{201d}?")
    );
}
