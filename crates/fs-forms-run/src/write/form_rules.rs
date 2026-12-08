//! What the form of a module answers about itself: the definition in the catalog, the field a channel is bound to, the command of a
//! channel, the arguments of a gesture, the record's name and what the person may do.
//!
//! Pattern: Value Object - [`FormData`] answers every question from its own declaration, rows and `may`; part of `FormData`.

use fs_interfaces::forms::{Art, Form, catalog};

use crate::form_data::{FormData, FormRow};
use crate::view::Coded;

impl FormData {
    /// The form the module declares, in the catalog: the same name and the same `major.minor` (the highest patch). Two versions of
    /// one form are in the catalog (`1.0.0` and `1.1.0`); the one the module keeps decides what a command writes.
    pub(crate) fn definition(&self) -> Option<&'static Form> {
        let (name, major, minor) = (
            &self.declared.form.name,
            u64::from(self.declared.form.major),
            u64::from(self.declared.form.minor),
        );
        catalog()
            .iter()
            .filter(|f| f.name == *name && f.version.major == major && f.version.minor == minor)
            .max_by_key(|f| f.version.patch)
    }

    /// The field of the module a channel is bound to (first entry of its `map`), `None` = not bound.
    pub(crate) fn bound_field(&self, channel: &str) -> Option<&str> {
        self.declared
            .map
            .iter()
            .find(|(c, _)| c == channel)
            .and_then(|(_, f)| f.first())
            .map(String::as_str)
    }

    /// The key of the command a channel of the form is bound to (`move` -> `card.move`), only for a channel of art `command`.
    #[must_use]
    pub fn command_key(&self, channel: &str) -> Option<&str> {
        let ch = self.definition()?.channel(channel)?;
        ch.arts.contains(&Art::Command).then_some(())?;
        self.bound_field(channel)
    }

    /// Whether the command of `channel` writes at least one channel of the form (the column `writes` of the catalog).
    pub(crate) fn writes(&self, channel: &str) -> bool {
        self.definition()
            .and_then(|f| f.channel(channel))
            .and_then(|c| c.writes.as_ref())
            .is_some_and(|w| !w.is_empty())
    }

    /// The arguments of the call of `channel` for the gesture `values` (channel name and text), by the rule in the head of
    /// [`super`].
    ///
    /// # Errors
    /// `form-write-missing{channel}` when a channel the gesture must deliver has no value; `form-write-unmapped{channel}` when a
    /// channel to be written is not bound to a field of the module (the call is then not possible at all).
    pub fn args_of(
        &self,
        channel: &str,
        record: Option<&FormRow>,
        values: &[(String, String)],
    ) -> Result<Vec<(String, String)>, Coded> {
        let writes = self
            .definition()
            .and_then(|f| f.channel(channel))
            .and_then(|c| c.writes.as_ref())
            .ok_or_else(|| Coded::new("form-write-unmapped").with("channel", channel))?;
        let mut out = Vec::new();
        for w in writes {
            // a channel the gesture names is the gesture's alone: its text goes as it is, an EMPTY text of a text channel too (`lane`: the lane is taken away);
            // only a channel it never names (the board sends no `after` at the top, no `lane` for a move by key) takes the context of the record.
            // A required channel without text is no value.
            let value = match values.iter().find(|(c, _)| *c == w.channel) {
                Some((_, v)) => Some(v.as_str())
                    .filter(|v| !v.is_empty() || (!w.required && self.takes_empty(&w.channel))),
                None => record.and_then(|r| r.get(&w.channel)),
            };
            let Some(value) = value else {
                if w.required {
                    return Err(Coded::new("form-write-missing").with("channel", w.channel.clone()));
                }
                continue;
            };
            let field = self.bound_field(&w.channel).ok_or_else(|| {
                Coded::new("form-write-unmapped").with("channel", w.channel.clone())
            })?;
            out.push((field.to_owned(), value.to_owned()));
        }
        Ok(out)
    }

    /// Whether an empty text is a value of the channel: a channel of art text takes it (`lane`: the lane is taken away); an empty
    /// reference is no reference (a place `after`/`before` without a neighbour).
    fn takes_empty(&self, channel: &str) -> bool {
        self.definition()
            .and_then(|f| f.channel(channel))
            .is_some_and(|c| c.arts == [Art::Text])
    }

    /// The field of the module that names a record of the form: the LAST required channel of art text (`label` of rows, tiles and
    /// the single record, `title` of the cards; the ones before it only place the record), by the `map` of the module. `None` = the
    /// form has none, or the module maps none.
    #[must_use]
    pub fn naming_field(&self) -> Option<String> {
        let form = self.definition()?;
        let channel = form
            .channels
            .iter()
            .rfind(|c| c.required && c.arts == [Art::Text])?;
        self.bound_field(&channel.name).map(str::to_owned)
    }

    /// Whether the call of `channel` on `record` may be tried now, by the conditions of the schnitt: (ii) the channel is a command
    /// of the form and bound to a key by the module, (iii) the key is in the command set of the module, (iv) the module says the
    /// person may (`may` of the record, or of the page for a call without a record). Condition (i), that the description has an
    /// `[[action]]` with this key, is asked by the caller that knows the description. A missing statement is `false`.
    ///
    /// Without a record the page says (create); a command that acts on a record (move) is "may be tried" when ONE record allows
    /// it: the question of the whole board (review v3-sw2) is answered so, the exact answer is asked per record when the gesture
    /// has one.
    #[must_use]
    pub fn allows(&self, channel: &str, record: Option<&str>) -> bool {
        self.command_key(channel)
            .is_some_and(|key| self.allows_command(key, record, channel == "create"))
    }

    /// The same question for a command KEY without a channel (a gesture slot without arguments: `activate`, `menu`): the key is in
    /// the command set of the module and the module says the person may, on the record (or on the page for no record; `creates` =
    /// a call that only the page may open, a row's `may` never does).
    #[must_use]
    pub fn allows_command(&self, key: &str, record: Option<&str>, creates: bool) -> bool {
        if !self.commands.iter().any(|c| c == key) {
            return false;
        }
        let says = |may: &[String]| may.iter().any(|m| m == key);
        match record {
            Some(r) => self
                .rows
                .iter()
                .find(|row| row.key == r)
                .is_some_and(|row| says(&row.may)),
            None => says(&self.may) || (!creates && self.rows.iter().any(|row| says(&row.may))),
        }
    }
}
