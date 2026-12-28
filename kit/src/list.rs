//! Lists.

/// What game code often wants from a list.
pub trait List<T> {
    /// Takes out everything that fits the question, and says how many that were.
    fn remove_if(&mut self, question: impl FnMut(&T) -> bool) -> i32;
}
impl<T> List<T> for alloc::vec::Vec<T> {
    fn remove_if(&mut self, mut question: impl FnMut(&T) -> bool) -> i32 {
        let before = self.len();
        self.retain(|one| !question(one));
        (before - self.len()) as i32
    }
}
