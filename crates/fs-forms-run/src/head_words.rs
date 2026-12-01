//! The words a description gives to the heads of its tables: `[[message]] key = "channel-label"` names the first column,
//! `key = "field-<name>"` the column of the field `<name>`. The host hands them to the components under the keys the components
//! ask (`channel.label`, `field.<name>`), so no head is a word of the generator or of the host.
//!
//! Pattern: Adapter (the messages of a description in, the sentences of the word chain out). Departure from the menu words: the
//! description has no `label =` per column, the key IS the address (the same rule as the dash for the dot in a command).

use fs_forms_layout::Layout;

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
            };
            Some((asked(key)?, find(lang).or_else(|| find("en"))?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn only_a_channel_or_field_key_with_a_name_is_a_head_word() {
        assert_eq!(asked("channel-label").as_deref(), Some("channel.label"));
        assert_eq!(asked("field-created").as_deref(), Some("field.created"));
        assert_eq!(asked("field-last-seen").as_deref(), Some("field.last-seen"));
        for no in [
            "channel-",
            "field",
            "fields-x",
            "vault-list-title",
            "channelx-y",
        ] {
            assert_eq!(asked(no), None, "{no}");
        }
    }
}
