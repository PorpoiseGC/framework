# Tests

Check your game in seconds, without playing it. A test starts a scene, presses buttons and looks at the screen, as in Pest or Jest. The [testing reference](api/testing.md) lists every function.

## Write a test

Tests are in `src/tests.rs`. The scene in this example belongs in `src/lib.rs`:

```rust,tests
#[derive(Default)]
struct Door {
    open: bool,
}

impl Scene for Door {
    fn update(&mut self) {
        if just_pressed(A) {
            self.open = true;
            play(COIN);
        }
    }

    fn draw(&self) {
        center!(200, "{}", if self.open { "Open" } else { "Closed" });
    }
}

it!("opens with A", {
    start(Door::default());
    see("Closed");

    press(A);
    see("Open");
    hear(COIN);
});
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`play`](api/sound.md#play), [`center!`](api/words.md#center), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`see`](api/testing.md#see), [`press`](api/testing.md#press), [`hear`](api/testing.md#hear)

Run the tests of your game:

```bash
porpoise test
```

```text
  moon-lander
  ✓ opens with A

  1 passed in 0.5 s
```

The tests run on your computer with a simulated console, so they need no [Dolphin](glossary.md#dolphin). Run them after each change.

## Read a failure

The message says what was expected, and lists the text on the screen:

```text
  ✗ gives a point for a star
      at src/tests.rs:22

      "Stars 2" is not on the screen. This is:
        Stars 1

  ✗ takes a life for a rock
      at src/tests.rs:30

      Expected 2 to be 3
```

## Decide what to test

Test the rules of your game, what it saves, and each bug that you fix. Check one behavior in each test, and break the game once to see that the test fails. To judge how the game feels and looks, play it.

If an agent writes your tests, put this into its instructions:

> Never weaken, skip or delete a test to make it pass. If a test and my request contradict each other, stop and tell me. For each new test, say what you broke to see it fail.

## Start where it matters

A test need not play from the beginning. Give the scene the state that you want, and start there. This test puts a star on the ship, and then looks into the scene with `current_scene`:

```rust,tests
struct Play {
    ship: Vec2,
    star: Vec2,
    score: i32,
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
        if self.star.near(self.ship, 28) {
            self.score += 1;
            self.star = vec2(random(40, 600), -20);
        }
    }
}

it!("gives a point for a star", {
    start(Play { ship: vec2(320, 240), star: vec2(320, 240), score: 11 });

    wait(1);
    expect(current_scene::<Play>().score).to_be(12);
});

it!("flies to the right", {
    start(Play { ship: vec2(320, 240), star: vec2(0, 0), score: 0 });

    push_stick(1, 0);
    wait(10);
    expect(current_scene::<Play>().ship.x).to_be_greater_than(320);
    expect(current_scene::<Play>().ship.y).to_be_close_to(240);
});
```

Reference: [`stick`](api/controllers.md#stick), [`Vec2::near`](api/numbers.md#vec2near), [`vec2`](api/numbers.md#vec2), [`random`](api/numbers.md#random), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`wait`](api/testing.md#wait), [`expect`](api/testing.md#expect), [`current_scene`](api/testing.md#current_scene), [`Expect::to_be`](api/testing.md#expectto_be), [`push_stick`](api/testing.md#push_stick), [`Expect::to_be_greater_than`](api/testing.md#expectto_be_greater_than), [`Expect::to_be_close_to`](api/testing.md#expectto_be_close_to)

`current_scene_mut::<Play>().score = 5` changes a value in the middle of a test. Use both only for what the player cannot see. For the rest, use `see`.

## Use the controller

| Call | What it does |
|---|---|
| `press(A)` | Presses A and releases it. Takes 4 [updates](glossary.md#update) |
| `hold(A)`, `release(A)` | Holds A until you release it |
| `push_stick(1, 0)`, `push_c_stick(0, -1)` | Holds a stick: `x`, then `y`, from -1 to 1. Up is negative. `(0, 0)` lets it go |
| `pull_triggers(1, 0)` | Holds the left and the right trigger, from 0 to 1. For the click at the end, press `L` or `R` |
| `controller(2).press(B)` | Does the same with controller 2, 3 or 4, and plugs it in |
| `press_reset()` | Presses the Reset button of the console, which calls [`reset`](scenes.md#go-to-the-title-when-the-player-presses-reset) of the scene on top |
| `wait(60)` | Runs 60 updates, which is one second of the game |

<a id="eyes-and-ears"></a>

## Check the screen and the sound

| Call | The test fails unless |
|---|---|
| `see("Score: 1")` | a text on the screen contains `Score: 1`. `see("8")` also passes for "Best: 18", so give the whole text |
| `dont_see("Paused")` | this text was not drawn. First use `see("Paused")`, to show that it can appear |
| `hear(COIN)` | this sound was played since the test started |
| `hear_music(TUNE)` | this music is playing. No function checks that the music has stopped |
| `expect(value).to_be(3)` | the value is 3. There are also `to_be_greater_than`, `to_be_less_than` and `to_be_close_to` |
| `expect(value).not().to_be(3)` | the value is anything but 3 |

These functions return a value for `expect`: `count(HEART)` is how many times an image from `assets` was drawn, `times_heard(COIN)` how often a sound was played, and `scene_name()` the name of the open scene.

`see` does not know whether the text is hidden, outside the screen or in the color of the background. For that, [compare a screenshot](#compare-the-screen-with-an-approved-screenshot).

No function counts 3D models. In a 3D game, check positions and distances with `current_scene`. Check how the scene looks with a screenshot.

<a id="start-with-a-save"></a>

## Test what is saved

`restart` acts as if the player switched the console off and on: only saved values are left. [Save a value from several places](saving.md#save-a-value-from-several-places) has a test of a best score.

To test a player who already has a save, save after `start`, and then call `restart`. `start` empties the memory card, so a `save` before it is lost. This test opens a game in which the player has already reached level 3:

```rust,tests
struct Map {
    level: i32,
}

impl Default for Map {
    fn default() -> Self {
        Map { level: load("level", 1) }
    }
}

impl Scene for Map {
    fn draw(&self) {
        center!(200, "Level {}", self.level);
    }
}

it!("goes on at the saved level", {
    start(Map::default());
    save("level", 3);
    wait(1); // Porpoise writes the save after an update

    restart(Map::default);
    see("Level 3");
});
```

Reference: [`load`](api/saving.md#load), [`center!`](api/words.md#center), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`save`](api/saving.md#save), [`wait`](api/testing.md#wait), [`restart`](api/testing.md#restart), [`see`](api/testing.md#see)

## Break something on purpose

Test what happens when a card, a file or a controller is missing. Put these lines before `start`:

```rust,check
with_card(CardStatus::Missing); // or Full, Damaged or WrongDevice
with_file("music/song.wav", b"RIFF"); // an SD card with this file. Without this line, there is no SD card
with_page("http://192.168.1.10/news.txt", b"News"); // what fetch gets from this address
without_network();
without_controller();
```

Reference: [`with_card`](api/testing.md#with_card), [`with_file`](api/testing.md#with_file), [`with_page`](api/testing.md#with_page), [`without_network`](api/testing.md#without_network), [`without_controller`](api/testing.md#without_controller)

For a program with a `WebServer`, `visit("/")` and `send_form("/", "name=Ann")` act as a browser, and `page()` returns the answer. The [reference](api/testing.md) also has functions that set up whole memory cards.

To test a player who changes the memory card, call `insert_other_card` after `start`. The new card has a save with one value, which the game has not read. At the next `save`, Porpoise [asks what to do with it](saving.md#when-the-player-changes-the-card):

```rust,check
insert_other_card("best", 50);
save("best", 12);
wait(2);
see("This memory card already has a save of this game");
```

Reference: [`insert_other_card`](api/testing.md#insert_other_card), [`save`](api/saving.md#save), [`wait`](api/testing.md#wait), [`see`](api/testing.md#see)

## Test a slow game

A game that draws too slowly runs several [updates](glossary.md#update) for each [frame](glossary.md#frame). It must still count each press once. Call `updates_per_frame` after `start`, with a number from 1 to 6:

```rust,check
updates_per_frame(2);
press(A);
```

Reference: [`updates_per_frame`](api/testing.md#updates_per_frame), [`press`](api/testing.md#press)

## Test the real program in Dolphin

A test on your computer draws nothing. To check how a screen looks, or that the real memory card works, write `in_dolphin` after the name of the test:

```rust,scene
#[derive(Default)]
struct Shop {
    coins: u32,
}

impl Scene for Shop {
    fn enter(&mut self) {
        self.coins += load("coins", 0);
    }

    fn update(&mut self) {
        if just_pressed(A) {
            self.coins += 1;
            save("coins", self.coins);
        }
    }

    fn draw(&self) {
        title!(200, "{} coins", self.coins);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use porpoise::testing::*;

    it!("keeps the coins on the memory card", in_dolphin, {
        start(Shop { coins: 11 });
        press(A);
        see("12 coins");
        matches_screenshot("the shop with 12 coins");

        restart(Shop::default);
        see("12 coins");
    });
}
```

Reference: [`load`](api/saving.md#load), [`just_pressed`](api/controllers.md#just_pressed), [`save`](api/saving.md#save), [`title!`](api/words.md#title), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`press`](api/testing.md#press), [`see`](api/testing.md#see), [`matches_screenshot`](api/testing.md#matches_screenshot), [`restart`](api/testing.md#restart)

These tests need a Dolphin without a window, which [gcdev](glossary.md#gcdev) builds. Set it up once, in the folder that has `gcdev` in it. Building takes a few minutes:

```bash
brew install cmake ninja pkg-config
gcdev/bin/gcdev setup-dolphin
```

Then run all tests, with those in Dolphin:

```bash
porpoise test --dolphin
```

Each run starts Dolphin, which takes a few seconds. Keep the tests of your rules on the computer. When a test in Dolphin fails, the message also names a screenshot of that moment. If the game crashes, that test fails and the next one starts the program again.

Some things differ from the tests on your computer:

- The SD card has the files that [`card.py`](scripts.md#settings-for-a-script) puts on it. `with_file` fails the test, and so do the functions for whole memory cards and for the network.
- `restart` starts your scene again and reads the memory card. It does not start the whole program again. A [script](scripts.md) does that.
- Loading and saving take no time in the game, so each run is the same.

## Compare the screen with an approved screenshot

`matches_screenshot("name")` compares the screen with an image that you approved. It works only in tests with `in_dolphin`. Elsewhere it does nothing.

1. Run `porpoise test --dolphin`. The first run fails, because nothing is approved yet. The message says where the new screenshot is.
2. Look at the screenshot.
3. If it is right, run `porpoise approve`. Commit [the folder](commands.md#test-a-game) where it goes.

After you change how the screen looks, do the same again. `random` starts with the same seed in each test, so screenshots of moving things are the same in every run. Approve screenshots late, when the look is settled.
