//! The words a description gives to the heads of its tables: `[[message]] key = "channel-label"` names the first column,
//! `key = "field-<name>"` the column of the field `<name>`. The host hands them to the components under the keys the components
//! ask (`channel.label`, `field.<name>`), so no head is a word of the generator or of the host.
//!
//! Pattern: Adapter (the messages of a description in, the sentences of the word chain out). Departure from the menu words: the
//! description has no `label =` per column, the key IS the address (the same rule as the dash for the dot in a command).

use fs_forms_layout::Layout;

use crate::form_data::FormData;

/// The prefixes a head word may have, with the key a component asks for them (`channel-label` is asked as `channel.label`).
const PREFIXES: [&str; 2] = ["channel", "field"];

/// The key a component asks for a message key of a head, `None` when the message is no head word.
fn asked(key: &str) -> Option<String> {
    PREFIXES.iter().find_map(|p| {
        key.strip_prefix(p)
            .and_then(|rest| rest.strip_prefix('-'))
            .filter(|name| !name.is_empty())
            .map(|name| format!("{p}.{name}"))
    })
}

/// The sentences of the heads of `layout` in `lang`, else in English (a key with neither says nothing: the name stays, never a guess).
pub(crate) fn of(layout: &Layout, lang: &str) -> Vec<(String, String)> {
    let messages = &layout.doc().messages;
    let mut keys: Vec<&str> = messages
        .iter()
        .map(|m| m.v.key.as_str())
        .filter(|k| asked(k).is_some())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .filter_map(|key| {
            let find = |l: &str| {
                messages
                    .iter()
                    .find(|m| m.v.key == key && m.v.lang == l)
                    .map(|m| m.v.message.clone())
                    // an empty sentence says nothing: the head stays the name, never blank
                    .filter(|t| !t.trim().is_empty())
            };
            Some((asked(key)?, find(lang).or_else(|| find("en"))?))
        })
        .collect()
}

/// The head words that name no channel and no field of any form the records offer (a slip such as `channel-lable`): said by the host in its
/// log, never silently dropped. No forms at all (records not connected yet) = nothing can be said.
pub(crate) fn unknown(heads: &[(String, String)], forms: &[FormData]) -> Vec<String> {
    if forms.is_empty() {
        return Vec::new();
    }
    let named = |kind: &str, name: &str| {
        forms.iter().any(|f| {
            f.declared.map.iter().any(|(channel, fields)| {
                if kind == "channel" {
                    channel == name
                } else {
                    fields.iter().any(|x| x == name)
                }
            })
        })
    };
    heads
        .iter()
        .filter(|(key, _)| {
            key.split_once('.')
                .is_some_and(|(kind, name)| !named(kind, name))
        })
        .map(|(key, _)| key.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use fs_types::{BasicType, FieldDescription, TypeDescription};

    use super::{asked, unknown};
    use crate::form_data::input_of;
    use crate::write::fixture::data;

    #[test]
    fn only_a_channel_or_field_key_with_a_name_is_a_head_word() {
        assert_eq!(asked("channel-label").as_deref(), Some("channel.label"));
        assert_eq!(asked("field-created").as_deref(), Some("field.created"));
        assert_eq!(asked("field-last-seen").as_deref(), Some("field.last-seen"));
        for no in [
            "channel-",
            "field",
            "fields-x",
            "item-list-title",
            "channelx-y",
        ] {
            assert_eq!(asked(no), None, "{no}");
        }
    }

    fn no_words() -> Vec<String> {
        Vec::new()
    }

    fn pair(k: &str) -> Vec<(String, String)> {
        vec![(k.to_owned(), "x".to_owned())]
    }

    #[test]
    fn a_head_word_that_names_no_channel_or_field_of_the_forms_is_said() {
        let d = data();
        let (channel, field) = {
            let (c, f) = &d.declared.map[0];
            (c.clone(), f.first().cloned().unwrap_or_default())
        };
        assert_eq!(
            unknown(
                &pair(&format!("channel.{channel}")),
                std::slice::from_ref(&d)
            ),
            no_words()
        );
        if !field.is_empty() {
            assert_eq!(
                unknown(&pair(&format!("field.{field}")), std::slice::from_ref(&d)),
                no_words()
            );
        }
        assert_eq!(
            unknown(&pair("channel.lable"), std::slice::from_ref(&d)),
            ["channel.lable"]
        );
        assert_eq!(
            unknown(&pair("field.nothing-like-it"), std::slice::from_ref(&d)),
            ["field.nothing-like-it"]
        );
        // no forms (records not connected): nothing can be said
        assert_eq!(unknown(&pair("channel.lable"), &[]), no_words());
    }

    #[test]
    fn a_field_is_asked_by_the_word_id_of_the_module_else_as_field_name() {
        let mut d = data();
        let name = d.declared.map[0]
            .1
            .first()
            .cloned()
            .expect("a field is mapped");
        let channel = d.declared.map[0].0.clone();
        let label_of = |d: &crate::FormData| {
            input_of(d)
                .channels
                .iter()
                .find(|c| c.name == channel)
                .and_then(|c| c.fields.iter().find(|f| f.name == name))
                .map(|f| f.label.clone())
        };
        assert_eq!(label_of(&d), Some(format!("field.{name}")));
        let mut field = FieldDescription::new(&name, BasicType::Text);
        field.label = "thing.word".to_owned();
        d = d.with_type_description(TypeDescription::new("T", "p", "s", "t.word").field(field));
        assert_eq!(label_of(&d), Some("thing.word".to_owned()));
    }
}
