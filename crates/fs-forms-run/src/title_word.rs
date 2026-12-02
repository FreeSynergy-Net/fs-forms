//! The variable `{$program}` of a window title: the name of the program the description is called for (`extends`,
//! `net.freesynergy.Tasks` -> `Tasks`). "Settings - {$program}" is ONE MF2 sentence of the description; no program name is written into it.
//!
//! Pattern: Template Method light (the host fills the one variable it knows; every other text stays as the description wrote it).

/// The last word of the `AppStream` id: the name of the program.
#[must_use]
pub fn program_name(extends: &str) -> &str {
    extends.rsplit('.').next().unwrap_or(extends)
}

/// `title` with `{$program}` replaced by the name of `extends`.
#[must_use]
pub fn fill_program(title: &str, extends: &str) -> String {
    title.replace("{$program}", program_name(extends))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variable_becomes_the_last_word_of_the_id() {
        assert_eq!(
            fill_program("Settings - {$program}", "net.freesynergy.Tasks"),
            "Settings - Tasks"
        );
        assert_eq!(
            fill_program("Settings", "net.freesynergy.Tasks"),
            "Settings"
        );
        assert_eq!(program_name("Tasks"), "Tasks");
    }
}
