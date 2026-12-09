//! `--steps FILE`: the input of a picture run (the body of W3C `WebDriver` "Perform Actions") read before anything is built, and
//! played on the window before the picture is drawn.
//!
//! Pattern: Facade over `fs_components_app::replay` (the parser) and `AppWidget::play` (the player): the host holds no
//! table of actions. Every refusal is a message and exit code 2 (a wrong word of the person), never a panic, and the
//! picture is not written after a refused input.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use fs_components::blinc::layout::overlay_state::overlay_stack;

use fs_components_app::replay::{Code, Plan, parse};
use fs_components_app::{AppError, AppWidget};

/// Read and translate the file; the message says the file and the cause.
///
/// # Errors
/// The file cannot be read, or its body is not valid or not (yet) played: a message for exit code 2.
pub(crate) fn read(path: &Path) -> Result<Plan, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("--steps: cannot read {}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("--steps: {}: {e}", path.display()))
}

/// Play `plan` on the window and write the picture. `Err((message, code))`: a plan or element the window cannot play is
/// exit 2 (nothing is drawn); anything else (no graphics adapter, the picture cannot be written) is exit 1, as for `--picture`.
pub(crate) fn play(
    widget: &AppWidget,
    plan: &Plan,
    (width, height): (u32, u32),
    picture: &Path,
    usage: i32,
    failure: i32,
) -> Result<(), (String, i32)> {
    let _one = ONE_WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
    let played = widget.play(plan, width, height, picture);
    take_down();
    played.map_err(|e| match &e {
        AppError::Replay(r) if r.code != Code::Driver => (format!("--steps: {e}"), usage),
        _ => (e.to_string(), failure),
    })
}

/// One played window at a time, its taking down included.
static ONE_WINDOW: Mutex<()> = Mutex::new(());

/// The window is gone: what it left open goes with it. Blinc has ONE overlay stack per process, so a toast or dialog left there
/// would lie over the next window (and keep the records of this one alive).
fn take_down() {
    let stack = overlay_stack();
    let mut stack = stack.lock().unwrap_or_else(PoisonError::into_inner);
    stack.close_all();
    drop(stack.take_pending_close_callbacks());
}

#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod first_record_tests;
#[cfg(test)]
mod k1_tests;
#[cfg(test)]
mod k5_tests;
#[cfg(test)]
mod styles_tests;
#[cfg(test)]
mod tests;
