# Levels

A level can be a text file. Each letter is a square, and you see the level while you write it.

```text
................
..o..o..........
.####...o.......
.......###......
...........o.o..
................
################
```

Save it as `assets/level.txt`, and it is `LEVEL`.

```rust,draw,show=level,asset=level.txt
let level = Grid::from_text(LEVEL);
for (x, y, square) in level.cells_on_screen(vec2(0, 0), 40) {
    match square {
        '#' => rectangle(x * 40, y * 40, 38, 38, BROWN),
        'o' => draw(STAR, vec2(x * 40 + 20, y * 40 + 20)),
        _ => {}
    }
}
```

![Brown blocks as ground and platforms, with stars where the letter o was](pictures/level.png)

`cells_on_screen` only gives the squares that can be seen, so a level can be as large as you like. Keep the `Grid` in the scene and read the text once.

## Walk, jump and stop at walls

`move_and_slide` moves a box through the level and stops it at solid squares. You say what is solid, and it says which sides touched.

```rust,scene
struct Walker {
    level: Grid<char>,
    at: Vec2,
    speed: Vec2,
    on_ground: bool,
}

impl Scene for Walker {
    fn update(&mut self) {
        self.speed.x = stick().x * 4.0;
        self.speed.y = (self.speed.y + 0.5).min(12.0); // falls
        if self.on_ground && just_pressed(A) {
            self.speed.y = -11.0; // jumps
        }

        let half = vec2(12, 14); // half as wide and as high as the hero
        let touch = self.level.move_and_slide(&mut self.at, &mut self.speed, half, 32, |square| *square == '#');
        self.on_ground = touch.ground;

        let coins: Vec<_> = self.level.touching(self.at, half, 32).filter(|(_, _, square)| **square == 'o').map(|(x, y, _)| (x, y)).collect();
        for (x, y) in coins {
            self.level.set(x, y, '.');
            play(COIN);
        }
    }

    fn draw(&self) {
        draw(SHIP, self.at);
    }
}
```

## What is in the way

A shot, or an enemy that looks for you, follows a line until something is solid:

```rust
let level = Grid::from_text(LEVEL);
if let Some(hit) = level.raycast(vec2(20, 20), vec2(1, 0), 32, |square| *square == '#') {
    log!("a wall, {} away, at {:?}", hit.distance, hit.cell);
}
```

## Boards and puzzles

A grid can hold anything, not only letters.

```rust
let mut board = Grid::new(10, 20, NIGHT);
board.set(4, 0, RED);
let is_full = board.row(19).iter().all(|color| *color != NIGHT);
if board.get(4, 1).is_none() {
    log!("outside the board");
}
```

`get` and `set` are safe outside the board: there is nothing there, and nothing happens. `get_mut` gives a square to change in place.

Look it up: [Grids](api/grids.md).
