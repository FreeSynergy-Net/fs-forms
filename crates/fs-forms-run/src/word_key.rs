//! The word key of a command: the one rule "command -> key of its words".
//!
//! Pattern: none (a pure function; nearest: Value Object) – the key is a small value derived from the command, in ONE place, so
//! every reader (menus, actions, the write gate, the tests) names the words the same way.
//! (Deviation: a plain function, not a type; there is nothing to hold, only a rule.)

/// The key of the words of a command: the dots become dashes (`board.create` -> `board-create`).
#[must_use]
pub fn word_key(command: &str) -> String {
    command.replace('.', "-")
}

#[cfg(test)]
mod tests {
    use super::word_key;

    #[test]
    fn the_dots_become_dashes() {
        assert_eq!(word_key("board.create"), "board-create");
        assert_eq!(word_key("a.b.c"), "a-b-c");
    }

    #[test]
    fn a_command_without_a_dot_stays_and_nothing_is_added() {
        assert_eq!(word_key("create"), "create");
        assert_eq!(word_key(""), "");
    }
}
