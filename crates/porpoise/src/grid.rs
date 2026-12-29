//! Maps made of squares: levels, boards, puzzles.
use crate::math::*;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

const NOT_QUITE: f32 = 0.01; // of a pixel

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
    /// A board with the same value in every square.
    pub fn new(width: i32, height: i32, all: T) -> Grid<T> {
        Grid { width, height, cells: alloc::vec![all; (width * height) as usize] }
    }
}
impl<T> Grid<T> {
    /// How many squares across.
    pub fn width(&self) -> i32 {
        self.width
    }
    /// How many squares down.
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
    /// The same, to change it.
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
    /// Every square with its place: `for (x, y, cell) in board.iter() { … }`.
    pub fn iter(&self) -> impl Iterator<Item = (i32, i32, &T)> {
        self.cells.iter().enumerate().map(|(i, cell)| (i as i32 % self.width, i as i32 / self.width, cell))
    }
    /// One row, from the left. Outside the board it is empty.
    pub fn row(&self, y: i32) -> &[T] {
        self.index(0, y).map_or(&[], |start| &self.cells[start..start + self.width as usize])
    }
    /// The squares that a box touches, with their places. `at` is its middle, `half` half its size.
    pub fn touching(&self, at: Vec2, half: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)> {
        let (columns, rows) = covered(at, half, size.float());
        rows.flat_map(move |y| columns.clone().filter_map(move |x| Some((x, y, self.get(x, y)?))))
    }
    /// Only the squares that can be on the screen, when the top left corner of the screen is at `view`.
    pub fn cells_on_screen(&self, view: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)> {
        let size = size.float();
        let first = move |v: f32| (v / size) as i32;
        let last = move |v: f32, most: i32| ((v / size) as i32 + 1).min(most);
        (first(view.y).max(0)..last(view.y + 480.0, self.height)).flat_map(move |y| {
            (first(view.x).max(0)..last(view.x + 640.0, self.width))
                .map(move |x| (x, y, &self.cells[(y * self.width + x) as usize]))
        })
    }
    /// Looks along a line, square by square, until one is solid. `None` when the line leaves the board first.
    pub fn raycast(
        &self, from: Vec2, direction: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
    ) -> Option<RayHit> {
        let size = size.float();
        let direction = direction.direction();
        let (mut x, mut y) = (square_at(from.x, size), square_at(from.y, size));
        let (mut across, mut down) = (Borders::new(from.x, direction.x, size), Borders::new(from.y, direction.y, size));
        let mut far = 0.0;
        while let Some(square) = self.get(x, y) {
            if solid(square) {
                return Some(RayHit { at: from + direction * far, cell: (x, y), distance: far });
            }
            if across.next < down.next {
                x += across.step;
                far = across.cross();
            } else if down.step != 0 {
                y += down.step;
                far = down.cross();
            } else {
                return None; // it goes nowhere
            }
        }
        None
    }
    /// Moves a box through the map and stops it at solid squares. `at` is its middle, `half` half its size. Says what it touched.
    #[track_caller]
    pub fn move_and_slide(
        &self, at: &mut Vec2, speed: &mut Vec2, half: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
    ) -> Contacts {
        let size = size.float();
        let mut touch = Contacts::default();
        if !can_slide(*at, *speed, half, size) {
            return touch;
        }
        let cell = |v: f32| square_at(v, size);
        let hits = |at: Vec2| self.touching(at, half, size).any(|(_, _, square)| solid(square));
        // In steps of less than a square, so nothing fast flies through a wall.
        let steps = (speed.x.abs().max(speed.y.abs()) / (size * 0.5)) as i32 + 1;
        let part = *speed * (1.0 / steps as f32);
        for _ in 0..steps {
            if !touch.left && !touch.right && part.x != 0.0 {
                let next = vec2(at.x + part.x, at.y);
                if hits(next) {
                    if part.x > 0.0 {
                        touch.right = true;
                        at.x = cell(next.x + half.x - NOT_QUITE) as f32 * size - half.x;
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
                let next = vec2(at.x, at.y + part.y);
                if hits(next) {
                    if part.y > 0.0 {
                        touch.ground = true;
                        at.y = cell(next.y + half.y - NOT_QUITE) as f32 * size - half.y;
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

/// Whether a box can be moved with these. A development build stops at a value that is no number or has no end, and names it.
#[track_caller]
fn can_slide(at: Vec2, speed: Vec2, half: Vec2, size: f32) -> bool {
    let values = [("at", at), ("speed", speed), ("half", half), ("size", vec2(size, size))];
    let wrong = values.iter().find(|(_, value)| !(value.x.is_finite() && value.y.is_finite()));
    if cfg!(debug_assertions)
        && let Some((name, Vec2 { x, y })) = wrong
    {
        panic!(
            "move_and_slide cannot move a box when its {name} is ({x}, {y}). Look for a division by 0 where {name} is made"
        );
    }
    wrong.is_none()
}

/// Where a look or a shot met something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub at: Vec2,
    pub cell: (i32, i32),
    /// How far it went.
    pub distance: f32,
}

/// One direction of a walk from square to square: how far it is to the next border, and from one border to the next.
struct Borders {
    step: i32,
    next: f32,
    apart: f32,
}

impl Borders {
    fn new(from: f32, direction: f32, size: f32) -> Borders {
        if direction == 0.0 {
            return Borders { step: 0, next: f32::INFINITY, apart: f32::INFINITY };
        }
        let inside = from - FloatExt::floor(from / size) * size;
        let left = if direction > 0.0 { size - inside } else { inside };
        Borders {
            step: if direction > 0.0 { 1 } else { -1 },
            next: left / direction.abs(),
            apart: size / direction.abs(),
        }
    }
    /// Goes on to the next border, and says how far that was.
    fn cross(&mut self) -> f32 {
        let far = self.next;
        self.next += self.apart;
        far
    }
}

/// Which square a place is in. Left of the board and above it that is below 0.
fn square_at(v: f32, size: f32) -> i32 {
    FloatExt::floor(v / size) as i32
}

/// The columns and rows that a box touches. One that only borders on a square does not touch it.
fn covered(at: Vec2, half: Vec2, size: f32) -> (RangeInclusive<i32>, RangeInclusive<i32>) {
    let (low, high) = (at - half, at + half - vec2(NOT_QUITE, NOT_QUITE));
    (square_at(low.x, size)..=square_at(high.x, size), square_at(low.y, size)..=square_at(high.y, size))
}

/// Which sides of a box met a wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contacts {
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
        expect(Grid::from_text("ab\nc").row(1)).to_be(&['c', ' '][..]);
        expect(room().row(4).len()).to_be(0);
    });
    it!("names the squares that are on the screen, also those that show only in part", {
        let board = Grid::new(100, 100, 0);
        let ends = |at: Vec2| {
            let cells: Vec<_> = board.cells_on_screen(at, 32).map(|(x, y, _)| (x, y)).collect();
            (cells[0], cells[cells.len() - 1], cells.len())
        };
        expect(ends(vec2(16, 48))).to_be(((0, 1), (20, 16), 21 * 16));
        expect(ends(vec2(96 * 32, 97 * 32))).to_be(((96, 97), (99, 99), 4 * 3));
        expect(ends(vec2(-600, -440))).to_be(((0, 0), (1, 1), 4));
    });
    it!("finds the squares that a box touches", {
        let room = Grid::from_text("ab\ncd");
        let found = |x: f32, y: f32| room.touching(vec2(x, y), vec2(8, 8), 16).map(|(_, _, c)| *c).collect::<String>();
        expect(found(8.0, 8.0)).to_be("a");
        expect(found(16.0, 16.0)).to_be("abcd");
        expect(found(-9.0, 8.0)).to_be("");
    });
    it!("looks along a line to the first wall", {
        let solid = |square: &char| *square == '#';
        let hit = room().raycast(vec2(48, 48), vec2(1, 0), 32, solid).unwrap();
        expect(hit.cell).to_be((3, 1));
        expect(hit.distance).to_be_close_to(48);
        let hit = room().raycast(vec2(80, 60), vec2(-1, 1), 32, solid).unwrap();
        expect(hit.cell).to_be((1, 3));
        expect(hit.at.y).to_be_close_to(96);
        expect(room().raycast(vec2(48, 48), vec2(0, -1), 32, |_| false)).to_be(None);
    });
    it!("stops a falling box on the ground", {
        let (mut at, mut speed) = (vec2(48, 48), vec2(0, 100));
        let touch = room().move_and_slide(&mut at, &mut speed, vec2(10, 10), 32, |c| *c == '#');
        expect(touch.ground).to_be(true);
        expect(at.y).to_be_close_to(86);
        expect(speed.y).to_be(0.0);
    });
    it!("slides along a wall", {
        let (mut at, mut speed) = (vec2(80, 48), vec2(10, 5));
        let touch = room().move_and_slide(&mut at, &mut speed, vec2(10, 10), 32, |c| *c == '#');
        expect(touch.right).to_be(true);
        expect(at.x).to_be_close_to(86);
        expect(at.y).to_be_close_to(53);
    });

    fn slide_in_room(at: Vec2, speed: Vec2) -> Vec2 {
        let (mut at, mut speed) = (at, speed);
        room().move_and_slide(&mut at, &mut speed, vec2(10, 10), 32, |c| *c == '#');
        at
    }

    it!("stops at a wall on each side of the room", {
        let slide = |x: i32, y: i32| {
            let (mut at, mut speed) = (vec2(64, 64), vec2(x, y));
            let touch = room().move_and_slide(&mut at, &mut speed, vec2(10, 10), 32, |c| *c == '#');
            (at, speed, touch)
        };
        let none = Contacts::default();
        let sides = [
            ((-100, 0), vec2(42, 64), Contacts { left: true, ..none }),
            ((100, 0), vec2(86, 64), Contacts { right: true, ..none }),
            ((0, -100), vec2(64, 42), Contacts { ceiling: true, ..none }),
            ((0, 100), vec2(64, 86), Contacts { ground: true, ..none }),
        ];
        for ((x, y), place, sides) in sides {
            expect(slide(x, y)).to_be((place, vec2(0, 0), sides));
        }
    });

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "speed is (NaN, 0)")]
    fn stops_at_a_speed_that_is_not_a_number() {
        slide_in_room(vec2(50, 50), vec2(f32::NAN, 0));
    }
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "speed is (0, inf)")]
    fn stops_at_a_speed_without_end() {
        slide_in_room(vec2(50, 50), vec2(0, f32::INFINITY));
    }
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "at is (50, NaN)")]
    fn stops_at_a_place_that_is_not_a_number() {
        slide_in_room(vec2(50, f32::NAN), vec2(1, 1));
    }
    // Only `cargo test --release` runs this one.
    #[cfg(not(debug_assertions))]
    it!("leaves a box where it is when its speed is not a number", {
        for speed in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            expect(slide_in_room(vec2(50, 50), vec2(speed, 1))).to_be(vec2(50, 50));
        }
    });
}
