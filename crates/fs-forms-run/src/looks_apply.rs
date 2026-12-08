//! The looks the command line names, put into effect before the window is made.
//!
//! Pattern: Facade over the process-wide choices of `fs-components` (style, scheme, icon set).

use fs_components_core::icon_set::use_icon_set;
use fs_components_core::icon_theme::default_base_dirs;
use fs_components_styles::{ChosenStyle, StyleId, default_registry, icon_base_dirs};

use crate::args::Config;
use crate::looks::Looks;

/// Chooses what `c` names and gives the style of the program. `described` is the style word of the description: the theme of the
/// window is the one its blocks are drawn with. What does not work is said on stderr, never in silence.
pub(crate) fn apply(c: &Config, described: Option<&str>) -> ChosenStyle {
    let looks = Looks::of_machine();
    let found = c.style.as_ref().and_then(|name| looks.style(name));
    if let Some(found) = &found {
        for note in &found.notes {
            eprintln!("fs-forms-run: {note}");
        }
    }
    let program = found.map_or_else(|| StyleId::Admin.into(), |f| f.style);
    let shown = crate::style::described(&looks, described).unwrap_or(program);
    // the preset keeps the theme the window always had; every other style brings its own. Set either way: the choice is
    // process-wide and must not stay from an earlier run in the same process
    if shown == ChosenStyle::from(StyleId::Admin) {
        fs_components_render::use_style(None);
    } else {
        fs_components_render::use_style_of(shown.style());
    }
    fs_components_render::use_color_scheme(c.color_scheme);
    if let Some(set) = &c.icon_set {
        let mut bases = icon_base_dirs();
        bases.extend(default_base_dirs());
        if let Err(e) = use_icon_set(&default_registry(), &bases, &set.name) {
            eprintln!("fs-forms-run: icon set not used: {e:?}");
        }
    }
    if let Some(set) = &c.sound_set {
        eprintln!(
            "fs-forms-run: sound set {} chosen; this host plays no sound yet",
            set.name
        );
    }
    program
}
