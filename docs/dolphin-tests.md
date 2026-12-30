# Tests in Dolphin

An ordinary [test](testing.md) runs on the Mac, on a pretend console. Write `in_dolphin` after its sentence, and it plays the real program: the graphics chip draws, the mixer mixes, and the memory card saves.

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
            play(COIN);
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
        hear(COIN);
        matches_screenshot("the shop with 12 coins");

        restart(Shop::default);
        see("12 coins");
    });
}
```

```bash
porpoise test star-catcher --dolphin
```

Everything from ordinary tests works here too: `start` with the values you want, `current_scene::<Shop>().coins`, `expect`, all four controllers. The test is a part of the program and runs inside it, so it can look at everything.

## When to use it

Keep most tests on the Mac. They take about a second together, and need no Dolphin. Use `in_dolphin` for what only the real program can show:

- what it looks like
- that it really saves, and reads files from an SD card
- a scene that is heavy, or that uses `unsafe` code

All tests of a program share one start of Dolphin, which takes 2 to 5 seconds. It plays as fast as the Mac can, not as fast as on a TV.

## Pictures that must stay the same

`matches_screenshot("name")` compares the screen with a picture that you approved. The first time there is none, so the test fails and says where the new picture is. Look at it, and then:

```bash
porpoise approve star-catcher
```

It goes into the program's folder `looks`. Commit it. After a change that you meant, do the same again.

The game stands still between two waits, and the dice of `random` always start the same. So a picture is the same each time, also with things that move.

## When one fails

It reads like any other test, with a picture of the screen at that moment:

```text
✗ keeps the best score on a real memory card
    at games/star-catcher/src/tests.rs:90
    "Best score 13" is not on the screen. This is:
      STAR CATCHER
      Best score 12
      Press A to start
    The screen: games/star-catcher/.gcdev/runs/in-dolphin-1/02-failure.png
```

If the game itself breaks, that test fails, and the next one begins fresh.

## Films

Every test in Dolphin is also the script for a film:

```bash
porpoise film star-catcher "best score"
```

It has sound, the words of the test below the picture, and the button that is pressed at the right. `caption("A rock hits the ship")` in the test changes the words. On the Mac and in an ordinary run, `caption` does nothing.

| | |
|---|---|
| `--clean` | only the picture, for a film that you cut yourself |
| `--before main` | two films side by side: the code of that commit, and yours |

A film waits a moment before each button, so that people can follow. The game does not run meanwhile, so the test does the same as always. Music from a file may have a gap there.

`--before` plays the test of today with the old code. The commit must be one that already has `in_dolphin`.

## What is different from the Mac

- `with_card(CardStatus::Missing)` works. A pretend file, `with_file`, does not: the SD card is real here, and has what the program's `card.py` puts on it. The network is not there. A test that asks for these fails, and says so.
- Reading and saving take no time in the game, as on the Mac. Porpoise waits for the card between two updates.
- `restart` starts your scene again and reads the card. It does not start the whole program again; a [script](scripts.md) does that.
- `porpoise check` also plays these tests in a Dolphin that is stricter, more like a console.
- They have not run on a real console yet.
