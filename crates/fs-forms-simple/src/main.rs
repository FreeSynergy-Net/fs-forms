//! `fs-forms-simple`: the standard frontend as a process (ADR 0094 draft). Pattern: Facade; everything is in the library.

use std::process::ExitCode;

fn main() -> ExitCode {
    // SAFETY: the first line of `main`; no thread of this program exists yet (Blinc has the motion promotion off by default: without it the text of the page is drawn over a dialog).
    unsafe { fs_components_app::enable_motion_promotion() };
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|w| w.to_string_lossy().into_owned())
        .collect();
    fs_forms_simple::run(&args)
}
