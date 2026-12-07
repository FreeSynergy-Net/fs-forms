//! The words of a placement: a component asks the host for a word by a fixed key (`select.what`: the kind of record a select lists,
//! "New board", "No board yet"). The placement may say the word itself with its option `what` (a message key of the description, or the
//! word as it is: `say` gives an id nobody says back as itself); without it the word comes from the texts of the module as before.
//! A refusal a component has no word of its own for (`<component>.refused.<code>`, or the bare `<code>`, comes back as itself) gets
//! the host's sentence for the code (`reason.<code>`). Every other key goes through unchanged.
//!
//! Pattern: Decorator (over the `say` of the window; one key answered from the placement, an unsaid refusal from the host).

use std::sync::Arc;

use fs_components_core::form_view::PlaceInfo;

use crate::module_words::SayWith;

/// The key the select asks for.
const SELECT_WHAT: &str = "select.what";
/// The option of the placement that answers it.
const WHAT: &str = "what";

/// The `say` of a placement.
pub(crate) fn says(
    say: Arc<dyn SayWith>,
    info: &PlaceInfo,
) -> Arc<dyn Fn(&str) -> String + Send + Sync> {
    let what = info.option(WHAT).map(str::to_owned);
    Arc::new(move |key: &str| match (&what, key) {
        (Some(word), SELECT_WHAT) => say.say(word),
        _ => refusal(&*say, key),
    })
}

/// The sentence of `key`; for an unsaid `<component>.refused.<code>` or bare `<code>` the host's sentence of the code, else the key.
fn refusal(say: &dyn SayWith, key: &str) -> String {
    let said = say.say(key);
    if said != key {
        return said;
    }
    let code = key.split_once(".refused.").map_or(key, |(_, code)| code);
    let reason = format!("reason.{code}");
    let host = say.say(&reason);
    if host == reason { said } else { host }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fs_components_core::form_view::PlaceInfo;

    use super::says;
    use crate::module_words::SayWith;

    fn say() -> Arc<dyn SayWith> {
        Arc::new(|k: &str| match k {
            "select.what" => "Thing".to_owned(),
            "board-what" => "Board".to_owned(),
            other => other.to_owned(),
        })
    }

    fn info(what: Option<&str>) -> PlaceInfo {
        let mut i = PlaceInfo::default();
        if let Some(w) = what {
            i.options.insert("what".to_owned(), w.to_owned());
        }
        i
    }

    #[test]
    fn the_place_word_answers_select_what_by_its_message_key() {
        assert_eq!(
            says(say(), &info(Some("board-what")))("select.what"),
            "Board"
        );
    }

    #[test]
    fn a_word_nobody_says_is_the_word_itself() {
        assert_eq!(says(say(), &info(Some("Board")))("select.what"), "Board");
    }

    #[test]
    fn without_the_option_the_module_texts_answer() {
        assert_eq!(says(say(), &info(None))("select.what"), "Thing");
    }

    #[test]
    fn a_bare_refusal_code_gets_the_sentence_of_the_host() {
        let say: Arc<dyn SayWith> = Arc::new(|k: &str| match k {
            "reason.locked" => "Not here".to_owned(),
            other => other.to_owned(),
        });
        assert_eq!(says(say, &info(None))("locked"), "Not here");
    }

    #[test]
    fn other_keys_are_not_touched() {
        assert_eq!(says(say(), &info(Some("Board")))("other"), "other");
    }
}
