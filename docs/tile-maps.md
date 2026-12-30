# Tile maps

Write a level as a text file, draw it, and let a player walk and jump in it. The [grid reference](api/grids.md) lists every function.

## Write a level

Each character is one square, which is also called a tile or a cell. You choose what the characters mean. Here `#` is ground and `o` is a coin:

```text
................
..o..o..........
.####...o.......
.......###......
...........o.o..
................
################
```

Save this text as `assets/level.txt`. The file is then `LEVEL` in your code. `Grid::from_text` makes a grid from it, and `cells_on_screen` returns the squares to draw:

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

Reference: [`Grid::from_text`](api/grids.md#gridfrom_text), [`Grid::cells_on_screen`](api/grids.md#gridcells_on_screen), [`vec2`](api/numbers.md#vec2), [`rectangle`](api/shapes.md#rectangle), [`draw`](api/pictures.md#draw)

![Brown blocks as ground and platforms, with stars where the letter o was](pictures/level.png)

`x` and `y` count squares from the top left, from 0. The example multiplies them by 40, the size of a square in pixels. In a game, keep the `Grid` in a field of your scene, so that the text is read only once.

<a id="walk-jump-and-collect"></a>

## Stop at walls, jump and collect

`move_and_slide` moves a box by its speed and stops it at solid squares. This scene has a player who walks, jumps and collects coins, and a camera that follows:

```rust,scene
const SIZE: i32 = 32;
const HALF: Vec2 = Vec2 { x: 12.0, y: 14.0 };

struct Walker {
    level: Grid<char>,
    position: Vec2,
    speed: Vec2,
    on_ground: bool,
}

impl Default for Walker {
    fn default() -> Self {
        Walker { level: Grid::from_text(LEVEL), position: vec2(80, 40), speed: vec2(0, 0), on_ground: false }
    }
}

impl Walker {
    fn camera(&self) -> Vec2 {
        vec2((self.position.x - 320.0).max(0.0), 0)
    }
}

impl Scene for Walker {
    fn update(&mut self) {
        self.speed.x = stick().x * 4.0;
        self.speed.y = (self.speed.y + 0.5).min(12.0); // gravity
        if self.on_ground && just_pressed(A) {
            self.speed.y = -11.0; // jump
        }

        let solid = |square: &char| *square == '#';
        let contacts = self.level.move_and_slide(&mut self.position, &mut self.speed, HALF, SIZE, solid);
        self.on_ground = contacts.ground;

        let touched = self.level.touching(self.position, HALF, SIZE);
        let coins: Vec<_> = touched.filter(|(_, _, square)| **square == 'o').map(|(x, y, _)| (x, y)).collect();
        for (x, y) in coins {
            self.level.set(x, y, '.');
            play(COIN);
        }
    }

    fn draw(&self) {
        scroll(self.camera());
        for (x, y, square) in self.level.cells_on_screen(self.camera(), SIZE) {
            match square {
                '#' => rectangle(x * SIZE, y * SIZE, SIZE, SIZE, BROWN),
                'o' => draw(STAR, vec2(x * SIZE + SIZE / 2, y * SIZE + SIZE / 2)),
                _ => {}
            }
        }
        draw(SHIP, self.position);
        scroll((0, 0));
    }
}
```

Reference: [`Grid::from_text`](api/grids.md#gridfrom_text), [`stick`](api/controllers.md#stick), [`just_pressed`](api/controllers.md#just_pressed), [`Grid::move_and_slide`](api/grids.md#gridmove_and_slide), [`Grid::touching`](api/grids.md#gridtouching), [`Grid::set`](api/grids.md#gridset), [`play`](api/sound.md#play), [`draw`](api/pictures.md#draw), [`scroll`](api/shapes.md#scroll), [`Grid::cells_on_screen`](api/grids.md#gridcells_on_screen), [`rectangle`](api/shapes.md#rectangle)

- **The box:** `position` is its center. `HALF` is half its width and half its height, so this box is 24 by 28 pixels.
- **The result:** `contacts` has `left`, `right`, `ceiling` and `ground`, and each is true when that side hit a solid square. The speed in that direction is then 0.
- **The edge of the level:** there are no walls outside the grid. Put solid squares around the level, or the player falls out.
- **The coins:** `touching` returns the squares under the box. The example collects them in a list first, because Rust does not let you change the grid while you read from it.

`cells_on_screen` returns only the squares in an area of 640 by 480 pixels, so a large level costs no more than a small one. After `wide_screen(true)`, it leaves out the squares at the right edge. Use `iter()` there.

## Find what a shot hits

`raycast` follows a line until it meets a solid square. Use it for a shot, or to ask whether an enemy can see the player:

```rust
let level = Grid::from_text(LEVEL);
let right = vec2(1, 0);
if let Some(hit) = level.raycast(ship, right, 32, |square| *square == '#') {
    log!("a wall after {} pixels, at {:?}", hit.distance, hit.cell);
}
```

Reference: [`Grid::from_text`](api/grids.md#gridfrom_text), [`Grid::raycast`](api/grids.md#gridraycast), [`log!`](api/scenes.md#log)

`raycast` returns `None` when the line leaves the grid first, or starts outside it.

## Make a board

A grid can hold any type, not only characters. This board for a puzzle has 10 columns and 20 rows of colors:

```rust
let mut board = Grid::new(10, 20, NIGHT);
board.set(4, 19, RED);
let is_full = board.row(19).iter().all(|color| *color != NIGHT);
```

Reference: [`Grid::new`](api/grids.md#gridnew), [`Grid::set`](api/grids.md#gridset), [`Grid::row`](api/grids.md#gridrow)

Outside the grid, `get` returns `None` and `set` does nothing. `get_mut` returns a square that you can change.
