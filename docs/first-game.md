# Make your first game

You will make Star Fall: stars fall, and your ship catches them. It has sound, a title, tests, and a best score that stays on the memory card. You need to know a little programming, and nothing about the GameCube.

![A blue ship below falling yellow stars. The best score is at the top, and the score and the missed stars are at the bottom](pictures/first-game.png)

[Install Porpoise](../README.md#start) first. `porpoise doctor` tells you if something is missing.

## 1. Make a game and play it

`porpoise new` makes a folder with a small game that already works:

```bash
porpoise new star-fall
cd star-fall
porpoise dev
```

The first start can take a few minutes. Then a window opens with a blue ship and a star. The window belongs to [Dolphin](glossary.md#dolphin), a program that imitates a GameCube.

Fly to the star with the control stick of your controller, or with the arrow keys. A coin sounds, the score goes up, and the star jumps to another place. If the arrow keys do nothing, close the window and run `porpoise dev --keyboard`.

Leave the window open for the next steps.

## 2. Change the game while it runs

Open `src/lib.rs` in your editor. The game has one [scene](glossary.md#scene), `Play`. A scene is one screen of a game, such as a title or a level. Its fields hold its state, like those of a Livewire component. Unlike a component, a scene runs all the time:

- Porpoise calls `update` 60 times a second. It decides what happens.
- Porpoise calls `draw` for each image on the TV. It shows the result.

`stick()` returns how far the player pushes the control stick. In `src/lib.rs`, change `stick() * 5` to `stick() * 8`.

Save the file. About a second later the ship is faster, and your score is still there.

If the game shows "Does not compile", read the whole message in the terminal. Correct the line and save again.

## 3. Let the star fall

`vec2(0, 0)` is the top left corner of the screen, and `y` grows downwards. So a star falls when its `y` grows, and a `y` of -20 is above the screen. The [screen](drawing.md#draw-an-image) is 640 pixels wide and 480 high. `random(40, 600)` returns a whole number from 40 to 600.

In `src/lib.rs`, add this code below the line `self.ship.keep_on_screen();`:

```rust
        self.star.y += 3.0;
        if self.star.is_below_screen() {
            self.star = vec2(random(40, 600), -20);
        }
```

Reference: [`Vec2::is_below_screen`](api/numbers.md#vec2is_below_screen), [`vec2`](api/numbers.md#vec2), [`random`](api/numbers.md#random)

Save the file. The star falls off the screen, and then falls again from another place at the top.

Your game came with two tests, in `src/tests.rs`. Open a second terminal in the folder `star-fall` and run them:

```bash
porpoise test
```

```text
  star-fall
  ✓ moves the ship with the stick
  ✓ gives a point for a star

  2 passed in 0.5 s
```

The order and the time can differ. A test starts a scene, moves the controller and checks what is on the screen. The tests do not use Dolphin, so they are quick. Run them after each step.

## 4. Drop many stars

Many stars need a list, a `Vec<Vec2>`. In `src/lib.rs`, replace everything from `struct Play {` to the end of the file with this code:

```rust
struct Play {
    ship: Vec2,
    stars: Vec<Vec2>,
    score: i32,
    missed: i32,
}

impl Default for Play {
    fn default() -> Self {
        Play { ship: vec2(320, 400), stars: vec![], score: 0, missed: 0 }
    }
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 8;
        self.ship.keep_on_screen();

        if every(30) {
            self.stars.push(vec2(random(40, 600), -20));
        }
        for star in &mut self.stars {
            star.y += 3.0;
        }

        let caught = self.stars.remove_if(|star| star.near(self.ship, 28));
        if caught > 0 {
            self.score += caught;
            play(COIN);
        }
        self.missed += self.stars.remove_if(|star| star.is_below_screen());
    }

    fn draw(&self) {
        for star in &self.stars {
            draw(STAR, star);
        }
        draw(SHIP, self.ship);
        center!(430, "Score: {}   Missed: {}", self.score, self.missed);
    }
}
```

Reference: [`stick`](api/controllers.md#stick), [`Vec2::keep_on_screen`](api/numbers.md#vec2keep_on_screen), [`every`](api/scenes.md#every), [`random`](api/numbers.md#random), [`List::remove_if`](api/numbers.md#listremove_if), [`Vec2::near`](api/numbers.md#vec2near), [`play`](api/sound.md#play), [`Vec2::is_below_screen`](api/numbers.md#vec2is_below_screen), [`draw`](api/pictures.md#draw), [`center!`](api/words.md#center)

- `impl Default for Play` says how a new game starts. `Play::default()` makes one, as `new Play()` does in PHP or JavaScript.
- `&mut self` lets `update` change the fields. `&self` lets `draw` only read them.
- `|star| …` is a function without a name, as `star => …` is in JavaScript. [Rust for PHP and JavaScript developers](rust.md#rust-for-php-and-javascript-developers) explains more of these signs.
- `center!(430, …)` writes text in the middle of the line at `y` 430.
- `every(30)` is true in every 30th update, which is twice a second.
- `star.near(self.ship, 28)` is true when the star is less than 28 pixels from the ship.
- `remove_if` removes the stars for which the condition is true, and returns how many it removed.

The second test puts a star on the ship, so it needs the list too. In `src/tests.rs`, change `play.star = play.ship;` to `play.stars = vec![play.ship];`.

Save both files. The game starts again, because `Play` has other fields. Two stars fall each second. Run `porpoise test`: both tests pass.

## 5. Keep the best score

`save("best", 12)` writes a value to the memory card under a name. In Dolphin, the card is a folder on your computer. `load("best", 0)` reads it, and returns 0 if nothing was saved yet.

In `src/lib.rs`, add this code below the line `play(COIN);`:

```rust
            if self.score > load("best", 0) {
                save("best", self.score);
            }
```

Reference: [`load`](api/saving.md#load), [`save`](api/saving.md#save)

Then show the best score. In `src/lib.rs`, add this code below the line `draw(SHIP, self.ship);`:

```rust
        center!(40, "Best: {}", load("best", 0));
```

Reference: [`center!`](api/words.md#center)

At the end of `src/tests.rs`, add this code:

```rust
it!("keeps the best score", {
    let mut play = Play::default();
    play.stars = vec![play.ship];
    start(play);
    wait(1);

    restart(Play::default);
    see("Score: 0");
    see("Best: 1");
});
```

Reference: [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`wait`](api/testing.md#wait), [`restart`](api/testing.md#restart), [`see`](api/testing.md#see)

`restart` acts as if the player switched the console off and on again. Only saved values are left.

Save both files and catch some stars. Then close the window and run `porpoise dev` again. The score is 0, and your best score is still there. Run `porpoise test`: three tests pass.

## 6. Add a title and an end

The title is a second scene. `go` replaces the open scene with another one. At the end of `src/lib.rs`, add this code:

```rust
#[derive(Default)]
struct Title;

impl Scene for Title {
    fn update(&mut self) {
        if just_pressed(A) {
            go(Play::default());
        }
    }

    fn draw(&self) {
        title!(150, "Star Fall");
        center!(230, "Best: {}", load("best", 0));
        center!(300, "Press A to start");
    }
}
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`go`](api/scenes.md#go), [`draw`](api/pictures.md#draw), [`title!`](api/words.md#title), [`center!`](api/words.md#center), [`load`](api/saving.md#load)

A game starts with the first scene in `scenes!`. In `src/lib.rs`, change `scenes!(Play);` to `scenes!(Title, Play);`.

End the game after five missed stars. In `src/lib.rs`, add this code below the line `self.missed += self.stars.remove_if(|star| star.is_below_screen());`:

```rust
        if self.missed >= 5 {
            go(Title);
        }
```

At the end of `src/tests.rs`, add this code:

```rust
it!("starts with A", {
    start(Title);
    press(A);
    see("Score: 0");
});

it!("ends after five missed stars", {
    let mut play = Play::default();
    play.missed = 5;
    start(play);

    wait(1);
    see("Press A to start");
});
```

Reference: [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`press`](api/testing.md#press), [`see`](api/testing.md#see), [`wait`](api/testing.md#wait)

Save both files. The window still shows `Play`. Let five stars fall, and the title appears. Press A to play again. On the keyboard, A is the X key.

Run the tests:

```bash
porpoise test
```

```text
  star-fall
  ✓ moves the ship with the stick
  ✓ gives a point for a star
  ✓ keeps the best score
  ✓ starts with A
  ✓ ends after five missed stars

  5 passed in 0.5 s
```

## 7. Make the file for a console

`porpoise dev` plays a version with development tools in it. This command makes the smaller version for players:

```bash
porpoise release
```

It writes `out/star-fall.iso`, a disc image that [Swiss](glossary.md#swiss) and Dolphin can start, and `out/star-fall-release.dol`, the program alone. To play it in Dolphin, run `porpoise play`. For a real GameCube, see [On the console](console.md). Before you give the game to others, [choose its title, picture and disc ID](console.md#choose-what-launchers-show), and run `porpoise release` again.

## What next

- Add rocks and lives. [Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher) is a similar game that has both.
- Draw your own ship: change `assets/ship.png` while the game runs. The [assets page](assets.md) lists the files that you can use.
- Fix something that does not work: see [Fix problems](troubleshooting.md).
