//! Start other programs from the same disc, for a launcher. `porpoise samples` makes such a disc.
use crate::sys;
use alloc::string::String;

/// Ends this program and starts another one from the same disc.
///
/// `path` is the `.dol` file on the disc, such as `"programs/pinball/program.dol"`. Porpoise finishes the save first. This function returns only if the disc has no such file, or if the console did not start from a disc.
///
/// When the other program ends, the program that the disc started with runs again. The Reset button ends a program, and so does holding START and Z, unless the scene has its own [`Scene::reset`](crate::scene::Scene::reset).
///
/// While the next program loads, the TV shows the last frame, with an animation from `y` 330 to 422. Leave these lines empty.
pub fn start_program(path: &str) {
    super::save::finish();
    sys::start_program(path);
}

/// Returns the path of the program that ran before this one, or an empty text if there was none.
///
/// The path is the one that was given to [`start_program`].
pub fn last_program() -> String {
    sys::last_program()
}
