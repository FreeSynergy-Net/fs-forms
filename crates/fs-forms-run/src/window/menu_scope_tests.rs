//! The menu bar of a window asks the scope of the page that is shown, never a scope of its own that nobody chooses in; every page of the
//! window has its own scope.
//!
//! Pattern: none (tests). Mutants (by hand, red): the bar keeps `ctx.scope` (the scope of the window) -> `the_menu_bar_reads_the_choice_of_the_page`
//! fails; `screens_of` gives every page the scope of the window -> `every_page_has_its_own_scope` fails.

use std::sync::Arc;

use fs_components_app::AppWidget;
use fs_components_core::page_scope::PageScope;
use fs_components_widgets::states;
use fs_components_words::{Locale, Localized};

use super::{ctx_of, menu_click};
use crate::after_write::AfterWrite;
use crate::clock::SystemClock;
use crate::compose::{Composition, HostState, ScreenTree};
use crate::records::NoRecords;
use crate::view::View;
use crate::words::words;

const BOARD: &str = "urn:uuid:11111111-1111-1111-1111-111111111111";

fn comp(pages: &[&str]) -> Composition {
    Composition {
        state: HostState::Ready,
        screens: pages
            .iter()
            .map(|p| ScreenTree {
                page: (*p).to_owned(),
                frame: String::new(),
                nodes: Vec::new(),
            })
            .collect(),
        lacking: Vec::new(),
        notices: Vec::new(),
    }
}

fn window(
    pages: &[&str],
) -> (
    super::Ctx,
    AppWidget,
    Vec<(String, Arc<crate::page_scope::HostScope>)>,
) {
    let locale = Locale::english();
    let ctx = ctx_of(
        &words(&locale),
        &locale,
        &View::default(),
        Arc::new(NoRecords),
        Arc::new(crate::style::StyleCell::default()),
        (
            AfterWrite::default(),
            Arc::new(SystemClock),
            Arc::new(fs_components_mf2::NoDates),
        ),
    );
    let labels = states::Labels::for_locale(&locale);
    let (screens, scopes) =
        crate::screens::screens_of(&words(&locale), &comp(pages), &ctx, &labels, "Window");
    (
        ctx,
        AppWidget::new("Window", screens).expect("widget"),
        scopes,
    )
}

#[test]
fn every_page_has_its_own_scope() {
    let (ctx, _, scopes) = window(&["board", "list"]);
    assert_eq!(scopes.len(), 2);
    scopes[0].1.choose("boards", Some(BOARD));
    assert_eq!(
        scopes[1].1.chosen("boards"),
        None,
        "the other page chose nothing"
    );
    assert_eq!(ctx.scope.chosen("boards"), None, "nor did the window");
}

#[test]
fn the_menu_bar_reads_the_choice_of_the_page() {
    let (ctx, widget, scopes) = window(&["board", "list"]);
    let click = menu_click(&ctx, &widget, scopes.clone());
    assert_eq!(click.scope.chosen("boards"), None);
    // the reader chooses in the page in front (the `select` writes into the scope of its page)
    scopes[0].1.choose("boards", Some(BOARD));
    assert_eq!(click.scope.chosen("boards").as_deref(), Some(BOARD));
    // the other page is shown: the bar reads that one, which chose nothing
    assert!(widget.select("list"));
    assert_eq!(click.scope.chosen("boards"), None);
}
