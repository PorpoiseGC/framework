//! Maps made of squares: levels, boards, puzzles.
use crate::math::*;
use alloc::vec::Vec;

/// A board of equal squares, with one value in each.
#[derive(Clone, Debug)]
pub struct Grid<T> {
    width: i32,
    height: i32,
    cells: Vec<T>,
}

impl Grid<char> {
    /// From a text file with one letter for each square. Short lines are filled up with spaces.
    pub fn from_text(text: &str) -> Grid<char> {
        let width = text.lines().map(|l| l.chars().count()).max().unwrap_or(0);
        let height = text.lines().count();
        Grid {
            width: width as i32,
            height: height as i32,
            cells: text.lines().flat_map(|l| l.chars().chain(core::iter::repeat(' ')).take(width)).collect(),
        }
    }
}
impl<T: Clone> Grid<T> {
    pub fn new(width: i32, height: i32, all: T) -> Grid<T> {
        Grid { width, height, cells: alloc::vec![all; (width * height) as usize] }
    }
}
impl<T> Grid<T> {
    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }
    #[inline]
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.width && y < self.height).then(|| (y * self.width + x) as usize)
    }
    /// The value of a square, or `None` outside the board.
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Option<&T> {
        self.index(x, y).map(|i| &self.cells[i])
    }
    #[inline]
    pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T> {
        self.index(x, y).map(|i| &mut self.cells[i])
    }
    /// Changes a square. Outside the board nothing happens.
    pub fn set(&mut self, x: i32, y: i32, value: T) {
        if let Some(cell) = self.get_mut(x, y) {
            *cell = value;
        }
    }
    /// Every square with its place: `for (x, y, cell) in board.each() { … }`.
    pub fn each(&self) -> impl Iterator<Item = (i32, i32, &T)> {
        self.cells.iter().enumerate().map(|(i, cell)| (i as i32 % self.width, i as i32 / self.width, cell))
    }
    /// Only the squares that can be on the screen, when the top left corner of the screen is at `view`.
    pub fn on_screen(&self, view: Point, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)> {
        let size = size.float();
        let first = move |v: f32| (v / size) as i32;
        let last = move |v: f32, most: i32| ((v / size) as i32 + 1).min(most);
        (first(view.y).max(0)..last(view.y + 480.0, self.height)).flat_map(move |y| {
            (first(view.x).max(0)..last(view.x + 640.0, self.width))
                .map(move |x| (x, y, &self.cells[(y * self.width + x) as usize]))
        })
    }
    /// Moves a box through the map and stops it at solid squares. `at` is its middle, `half` half its size. Says what it touched.
    pub fn slide(
        &self, at: &mut Point, speed: &mut Point, half: Point, size: impl Number, solid: impl Fn(&T) -> bool,
    ) -> Touch {
        let size = size.float();
        let mut touch = Touch::default();
        let cell = |v: f32| {
            let c = (v / size) as i32;
            if v < 0.0 { c - 1 } else { c }
        };
        let hits = |at: Point| {
            let (left, right, top, bottom) =
                (cell(at.x - half.x), cell(at.x + half.x - 0.01), cell(at.y - half.y), cell(at.y + half.y - 0.01));
            (top..=bottom).any(|y| (left..=right).any(|x| self.get(x, y).is_some_and(&solid)))
        };
        // In steps of less than a square, so nothing fast flies through a wall.
        let steps = (speed.x.abs().max(speed.y.abs()) / (size * 0.5)) as i32 + 1;
        let part = *speed * (1.0 / steps as f32);
        for _ in 0..steps {
            if !touch.left && !touch.right && part.x != 0.0 {
                let next = point(at.x + part.x, at.y);
                if hits(next) {
                    if part.x > 0.0 {
                        touch.right = true;
                        at.x = cell(next.x + half.x - 0.01) as f32 * size - half.x;
                    } else {
                        touch.left = true;
                        at.x = (cell(next.x - half.x) + 1) as f32 * size + half.x;
                    }
                    speed.x = 0.0;
                } else {
                    *at = next;
                }
            }
            if !touch.ground && !touch.ceiling && part.y != 0.0 {
                let next = point(at.x, at.y + part.y);
                if hits(next) {
                    if part.y > 0.0 {
                        touch.ground = true;
                        at.y = cell(next.y + half.y - 0.01) as f32 * size - half.y;
                    } else {
                        touch.ceiling = true;
                        at.y = (cell(next.y - half.y) + 1) as f32 * size + half.y;
                    }
                    speed.y = 0.0;
                } else {
                    *at = next;
                }
            }
        }
        touch
    }
}
/// Which sides of a box met a wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    pub left: bool,
    pub right: bool,
    pub ceiling: bool,
    pub ground: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    fn room() -> Grid<char> {
        Grid::from_text("####\n#  #\n#  #\n####")
    }

    it!("reads squares from text", {
        expect(room().width()).to_be(4);
        expect(room().get(0, 0)).to_be(Some(&'#'));
        expect(room().get(9, 9)).to_be(None);
    });
    it!("stops a falling box on the ground", {
        let (mut at, mut speed) = (point(48, 48), point(0, 100));
        let touch = room().slide(&mut at, &mut speed, point(10, 10), 32, |c| *c == '#');
        expect(touch.ground).to_be(true);
        expect(at.y).to_be_near(86);
        expect(speed.y).to_be(0.0);
    });
    it!("slides along a wall", {
        let (mut at, mut speed) = (point(80, 48), point(10, 5));
        let touch = room().slide(&mut at, &mut speed, point(10, 10), 32, |c| *c == '#');
        expect(touch.right).to_be(true);
        expect(at.x).to_be_near(86);
        expect(at.y).to_be_near(53);
    });
}
