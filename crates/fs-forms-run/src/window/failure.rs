//! The window of a failure.
//!
//! Pattern: Factory (an error in, a composition out).

use crate::compose::{Composition, HostState, Node, ScreenTree};
use crate::error::HostError;
use crate::view::Coded;

/// The composition of a failure that is shown in the window instead of ending the host.
#[must_use]
pub fn failure(error: &HostError) -> Composition {
    let mut coded = Coded::new(format!("host-error-{}", error.code()));
    for (k, v) in error.params() {
        coded = coded.with(k, v);
    }
    Composition {
        state: HostState::Refused,
        screens: vec![ScreenTree {
            page: "error".to_owned(),
            frame: "workbench".to_owned(),
            nodes: vec![Node::Locked {
                place: None,
                codes: vec![coded],
            }],
        }],
        lacking: Vec::new(),
        notices: Vec::new(),
    }
}
