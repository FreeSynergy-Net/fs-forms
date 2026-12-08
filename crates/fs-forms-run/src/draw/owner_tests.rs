//! What a component makes while it is mounted or fed lives on after the build that did it is thrown away (Blinc 3.4: a build that
//! changes nothing is disposed at once; review blinc34 M1).
//!
//! Pattern: none (tests; a view that makes a signal in `mount` and in `refresh`, a real `BuildScope`). Mutant (by hand, red): `Owner::detached`
//! out of `ViewFor::mount` or out of `refresh_kept`.

use crate::SourceId;
use std::sync::{Arc, Mutex, PoisonError};

use fs_components::blinc::core::owner::BuildScope;
use fs_components::blinc::core::reactive::{Signal, signal};
use fs_components::blinc::layout::div::{Div, div};
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{BlincFormView, BlincMounted, DrawCtx, FormView, Mounted};
use fs_components_styles::StyleId;

use super::place_tests::ctx;
use super::{ViewFor, draw_ctx, input_for, refresh_kept};
use crate::place_info::PlaceInfo;
use crate::records::NoRecords;

type Made = Arc<Mutex<Vec<Signal<u8>>>>;

fn make(made: &Made) {
    made.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(signal(7));
}

struct Probe(Made);

impl FormView for Probe {
    fn widget(&self) -> &'static str {
        "probe"
    }
}

impl BlincFormView for Probe {
    fn mount(&self, _input: FormInput, _ctx: DrawCtx) -> Box<dyn BlincMounted> {
        make(&self.0);
        Box::new(Probe(self.0.clone()))
    }
}

impl Mounted for Probe {
    fn refresh(&self, _input: FormInput) {
        make(&self.0);
    }
}

impl BlincMounted for Probe {
    fn build(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}

#[test]
fn signals_of_mount_and_refresh_outlive_a_discarded_build() {
    let made = Made::default();
    let view = ViewFor::Own(Box::new(Probe(made.clone())));
    let given = draw_ctx(
        &ctx(),
        "select",
        ("", SourceId::UNSAID),
        (StyleId::Craft.into(), false),
        &PlaceInfo::default(),
    );
    let mut scope = BuildScope::new();
    let pass = scope.begin();
    // the control: what is made plainly during the build dies with it
    let plain = signal(1u8);
    let mounted = view.mount(
        input_for(&NoRecords, ("select", SourceId::UNSAID), &[]),
        given,
    );
    refresh_kept(
        &*mounted,
        input_for(&NoRecords, ("select", SourceId::UNSAID), &[]),
    );
    scope.discard(pass);
    assert_eq!(plain.try_get(), None, "the build was disposed");
    let made = made.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|s| s.try_get() == Some(7)));
}
