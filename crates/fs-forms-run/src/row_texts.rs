//! A text channel of a row may carry a `Line`: all languages of a name a module gave (its own calendar). The row a component
//! draws holds one sentence; the languages stay here, so another reader or a switch of the language is told again.
//!
//! Pattern: Value Object (Tell, don't ask: the texts write themselves into the rows) – the components stay as they are.

use fs_components_core::form_read::FieldValue;
use fs_types::{BasicValue, Fallback, Line, Surroundings};

use crate::FormRow;

/// Which value of which record: the key of the row and the name of the channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowChannel {
    row: String,
    channel: String,
}

impl RowChannel {
    /// The channel `channel` of the row with the key `row`, as the module names both.
    #[must_use]
    pub fn new(row: &str, channel: &str) -> Self {
        Self {
            row: row.to_owned(),
            channel: channel.to_owned(),
        }
    }

    /// The key of the row.
    #[must_use]
    pub fn row(&self) -> &str {
        &self.row
    }

    /// The name of the channel.
    #[must_use]
    pub fn channel(&self) -> &str {
        &self.channel
    }

    fn write(&self, row: &mut FormRow, text: &str) {
        let held = row.values.iter_mut().find(|(c, _)| *c == self.channel);
        match held {
            Some((_, values)) => match values.first_mut() {
                Some(first) => text.clone_into(&mut first.text),
                None => values.push(FieldValue::new(&self.channel, text)),
            },
            None => row.values.push((
                self.channel.clone(),
                vec![FieldValue::new(&self.channel, text)],
            )),
        }
    }
}

/// The channel values of rows that are texts in several languages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowTexts(Vec<(RowChannel, Line)>);

impl RowTexts {
    /// With the text of one value; a second one for the same value replaces the first.
    #[must_use]
    pub fn with(mut self, at: RowChannel, line: Line) -> Self {
        self.0.retain(|(held, _)| *held != at);
        self.0.push((at, line));
        self
    }

    /// Writes into `rows` what this reader gets, and answers which values fell back to another language. A text with no
    /// language at all leaves the row as the module sent it; a row that is not there is nothing to write.
    pub fn tell(&self, rows: &mut [FormRow], around: &Surroundings) -> Vec<(RowChannel, Fallback)> {
        let mut fell_back = Vec::new();
        for (at, line) in &self.0 {
            let shown = line.show(around.languages());
            let (Some(text), Some(row)) =
                (shown.value(), rows.iter_mut().find(|r| r.key == at.row))
            else {
                continue;
            };
            at.write(row, &text.canonical());
            if let Some(fallback) = shown.fallback() {
                fell_back.push((at.clone(), fallback.clone()));
            }
        }
        fell_back
    }
}

#[cfg(test)]
mod tests {
    use fs_types::{BasicValue, CommonSets, Language, Line, Surroundings, Text};

    use super::{RowChannel, RowTexts};
    use crate::FormRow;
    use crate::form_texts::languages_of;

    fn line(words: &[(&str, &str)]) -> Line {
        let mut line = Line::default();
        for (tag, word) in words {
            line.set(
                Some(Language::parse(tag).unwrap()),
                Text::parse(word).unwrap(),
            );
        }
        line
    }

    fn around(lang: &str) -> Surroundings {
        Surroundings::new(languages_of(lang), CommonSets::default())
    }

    #[test]
    fn the_row_gets_the_readers_language_and_a_switch_tells_it_again() {
        let texts = RowTexts::default().with(
            RowChannel::new("own", "label"),
            line(&[("en", "Calendar"), ("de", "Kalender")]),
        );
        let mut rows = vec![
            FormRow::of("own", &[("label", "x"), ("color", "red")]),
            FormRow::of("mine", &[("label", "Arbeit")]),
        ];
        assert_eq!(texts.tell(&mut rows, &around("de")), Vec::new());
        assert_eq!(rows[0].get("label"), Some("Kalender"));
        assert_eq!(rows[0].get("color"), Some("red"));
        assert_eq!(rows[1].get("label"), Some("Arbeit"));
        texts.tell(&mut rows, &around("en"));
        assert_eq!(rows[0].get("label"), Some("Calendar"));
    }

    #[test]
    fn a_missing_channel_is_added_and_a_fallback_is_told() {
        let at = RowChannel::new("own", "label");
        let texts = RowTexts::default()
            .with(at.clone(), line(&[("en", "old")]))
            .with(at.clone(), line(&[("en", "Calendar")]));
        let mut rows = vec![FormRow::of("own", &[])];
        let fell = texts.tell(&mut rows, &around("de"));
        assert_eq!(rows[0].get("label"), Some("Calendar"));
        assert_eq!(fell.len(), 1);
        assert_eq!(fell[0].0, at);
        assert_eq!(fell[0].1.used().canonical(), "en");
    }

    #[test]
    fn an_empty_text_and_an_unknown_row_change_nothing() {
        let texts = RowTexts::default()
            .with(RowChannel::new("own", "label"), Line::default())
            .with(RowChannel::new("gone", "label"), line(&[("en", "x")]));
        let mut rows = vec![FormRow::of("own", &[("label", "as sent")])];
        texts.tell(&mut rows, &around("de"));
        assert_eq!(rows, [FormRow::of("own", &[("label", "as sent")])]);
    }
}
