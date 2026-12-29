//! Starting other programs from the disc, for a launcher. `porpoise disc` makes one.
use crate::sys;
use alloc::string::String;

/// Ends this program and starts another one, such as "programs/pinball/program.dol". That one comes back here when it ends, or when START and Z are held in it. It only returns when there is no such program.
pub fn start_program(path: &str) {
    super::save::finish();
    sys::start_program(path);
}

/// The program that ran before this one, or nothing.
pub fn last_program() -> String {
    sys::last_program()
}
