//! Calculate something large while the game goes on.
use crate::sys;
use alloc::{boxed::Box, sync::Arc};
use core::{
    cell::UnsafeCell,
    sync::atomic::{AtomicBool, Ordering},
};

/// The result of [`spawn`]. Keep it in a field of your scene, and call [`take`](Task::take) in every update.
///
/// `Task::default()` waits for nothing. If you drop it, the work goes on and its result is lost.
pub struct Task<T> {
    shared: Option<Arc<Shared<T>>>,
}

struct Shared<T> {
    value: UnsafeCell<Option<T>>,
    is_ready: AtomicBool,
}
// The thread writes the value before it sets `is_ready`, and the game reads it only after that.
unsafe impl<T: Send> Send for Shared<T> {}
unsafe impl<T: Send> Sync for Shared<T> {}

/// Starts work that takes longer than a frame, such as making a level. It runs while the game waits for the TV and for the graphics chip, so it does not slow the game down.
///
/// The work can only calculate. It must not draw, play sounds, read the controllers, or call anything else of Porpoise except its math. Give it a copy of what it needs, and `move` it in.
///
/// # Panics
/// If the work panics, the game stops with that message at its next update. An allocation that fails is a panic too, so make large results in parts.
///
/// # Examples
/// ```ignore
/// use porpoise::task::spawn;
///
/// let mut sum = spawn(|| (0..1_000_000).sum::<u64>()); // in enter
/// if let Some(sum) = sum.take() {
///     log!("the sum is {sum}"); // in a later update
/// }
/// ```
pub fn spawn<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    let shared = Arc::new(Shared { value: UnsafeCell::new(None), is_ready: AtomicBool::new(false) });
    let there = shared.clone();
    sys::background(Box::new(move || {
        let value = work();
        unsafe { *there.value.get() = Some(value) };
        there.is_ready.store(true, Ordering::Release);
    }));
    Task { shared: Some(shared) }
}

impl<T> Task<T> {
    /// Returns the result once: `None` while the work goes on, and again after you took the result.
    pub fn take(&mut self) -> Option<T> {
        self.shared.as_ref().filter(|shared| shared.is_ready.load(Ordering::Acquire))?;
        let shared = self.shared.take()?;
        unsafe { (*shared.value.get()).take() }
    }
    /// Returns `true` until you take the result, also when the result is ready.
    pub fn is_busy(&self) -> bool {
        self.shared.is_some()
    }
}

/// Waits for nothing, so that a scene can use `#[derive(Default)]`.
impl<T> Default for Task<T> {
    fn default() -> Task<T> {
        Task { shared: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    it!("gives the result of the work once", {
        let mut sum = spawn(|| (1..=100).sum::<i32>());
        expect(sum.is_busy()).to_be(true);
        let result = loop {
            if let Some(result) = sum.take() {
                break result;
            }
        };
        expect(result).to_be(5050);
        expect((sum.is_busy(), sum.take())).to_be((false, None));
    });
}
