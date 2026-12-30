//! Change a list.

/// An extra method for every `Vec`.
pub trait List<T> {
    /// Removes every item for which `question` returns `true`. Returns how many it removed.
    ///
    /// # Examples
    /// ```ignore
    /// let mut stars = vec![vec2(100, 530), vec2(200, 100)];
    /// let missed = stars.remove_if(|star| star.is_below_screen()); // 1
    /// ```
    fn remove_if(&mut self, question: impl FnMut(&T) -> bool) -> i32;
}
impl<T> List<T> for alloc::vec::Vec<T> {
    fn remove_if(&mut self, mut question: impl FnMut(&T) -> bool) -> i32 {
        let before = self.len();
        self.retain(|one| !question(one));
        (before - self.len()) as i32
    }
}
