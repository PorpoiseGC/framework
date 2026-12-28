# Your first game

You make a game where you catch falling stars. The finished one is in [star-catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher). You need to know a little programming, but nothing about the GameCube.

First [install what it needs](../README.md#start). Then:

```bash
porpoise new star-fall
```

```bash
cd star-fall
```

```bash
porpoise dev
```

Leave the window open. Each time you save `src/lib.rs`, the running game changes.

## A scene

A game is made of scenes: a title, the game itself, a pause menu. A scene is a `struct` with what it remembers, and two functions. `update` runs 60 times a second and decides what happens. `draw` shows it.

```rust
struct Play {
    ship: Point,
    stars: Vec<Point>,
    score: i32,
}

impl Default for Play {
    fn default() -> Self {
        Play { ship: point(320, 400), stars: vec![], score: 0 }
    }
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
        self.ship.keep_on_screen();
    }

    fn draw(&self) {
        draw(SHIP, self.ship);
    }
}
```

`Default` says how a new game starts. The screen is 640 wide and 480 high, and `point(0, 0)` is the top left. `SHIP` comes from `assets/ship.png`: put a picture in `assets`, and its name in capitals is there to draw. A TV can hide the outer edge, so keep words 30 or so away from it.

## Falling stars

Add this to `update`:

```rust,in=update
if every(30) {
    self.stars.push(point(random(20, 620), -20));
}
for star in &mut self.stars {
    star.y += 3.0;
}
self.stars.remove_if(|star| star.is_below_screen());
```

`every(30)` is true twice a second. `remove_if` takes out what you do not need any more, so the list never grows without end.

And this to `draw`:

```rust,in=draw
for star in &self.stars {
    draw(STAR, star);
}
text!(40, 30, "Stars {}", self.score);
```

## Catching them

`remove_if` says how many it took out, which is just what a score needs:

```rust,in=update
let caught = self.stars.remove_if(|star| star.near(self.ship, 28));
if caught > 0 {
    self.score += caught;
    play(COIN);
}
```

## Keeping the best score

`save` keeps a value on the memory card and `load` gets it back. The second word of `load` is what you get when nothing was saved yet. You do not wait for the card, and Porpoise tells the player when there is none.

```rust,in=update
if self.score > load("best", 0) {
    save("best", self.score);
}
```

## Another scene

Write a second `struct`, name it in `scenes!`, and go there with `go`:

```rust,scene
#[derive(Default)]
struct Title;

impl Scene for Title {
    fn update(&mut self) {
        if pressed(A) {
            go(Play::default());
        }
    }

    fn draw(&self) {
        title!(150, "STAR FALL");
        center!(230, "Best score {}", load("best", 0));
        center!(300, "Press A to start");
    }
}
```

## A test

A test starts a scene, presses buttons and looks at the screen. It runs on the Mac, so all of them together take about a second.

```rust,test
it!("gives a point for a star", {
    let mut play = Play::default();
    play.stars = vec![play.ship];
    start(play);

    wait(1);
    see("Stars 1");
    hear(COIN);
});
```

```bash
porpoise test
```

## On the console

```bash
porpoise release
```

This makes `out/star-fall-release.dol`, which Swiss or another loader can start. The command also says how many memory card blocks it would take.
