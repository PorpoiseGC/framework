# Tests

## On the Mac, in a second

A test starts a scene, presses buttons and looks at the screen, as a player would. `./kit.sh test NAME` runs them.

```rust,tests
#[derive(Default)]
struct Door {
    open: bool,
}

impl Scene for Door {
    fn update(&mut self) {
        if pressed(A) {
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
    dont_see("Closed");
    hear(COIN);
    expect(the::<Door>().open).to_be(true); // looks into the scene on top
});
```

| Hands | |
|---|---|
| `press(A)`, `hold(A)`, `release(A)` | a button |
| `push_stick(1, 0)`, `push_c_stick(0, -1)`, `pull_triggers(1, 0)` | up is negative |
| `controller(2).press(B)` | the same for the other three; `plug_in`, `unplug`, `shakes` |
| `wait(60)` | a second |

| Eyes and ears | |
|---|---|
| `see("words")`, `dont_see("words")`, `scene()` | what is on the screen, and which scene |
| `count(SHIP)` | how often a picture is there; `kit::sys::console` has every place and model |
| `hear(COIN)`, `times_heard(COIN)`, `hear_music(TUNE)`, `streamed()` | sounds |
| `expect(x).to_be(3)`, `to_be_near`, `to_be_above`, `to_be_below` | anything else |

What the console has in it goes in before `start`:

```rust,check
with_file("music/song.wav", b"RIFF"); // an SD card
with_card_files(Slot::A, 59, 55, &[("DKITHB", "kites", 4, "Paper Kites")]); // a memory card, for kit::cards
with_card_work_failing(NoFile::Full); // copies and deletes go wrong
with_card(kit::testing::Card::Full); // the card for `save`
with_page("http://192.168.1.10/news.txt", b"News"); // the network
without_network();
without_controller();
```

`visit("/")` opens a page of a `Site`, `send_form("/say", "words=Hello")` sends a form, and `page()` is the answer. `restart(Title::default)` switches the console off and on again, so that you can see what was saved.

## In Dolphin, with pictures

A script in `flows` plays the real program. `./kit.sh flow NAME` runs all of them and saves the pictures. Look at them: a script does not see a wrong colour.

```python
"""From the title to the first coin."""
LIMIT = 60      # seconds, when 90 is not right
DOLPHIN = {'SIDevice1': '6'}    # a second controller


def flow(gc):
    gc.see('Press A')               # waits until these words are on the screen
    gc.press('A')
    gc.wait_scene('Play')           # waits for the scene with this name
    gc.push(1, 0, 40)               # the stick, for so many pictures; down is positive
    gc.player(2).press('START')
    gc.play_for(1)                  # a second
    gc.step('A coin')               # a line in the report
    gc.shot('coin')                 # a picture
```

Also: `hold`, `release`, `stick(x, y, 'C')`, `trigger('L', .5)`, `dont_see`, `frames_(5)`, and `wait_log('words')` for a line that the program wrote with `log!`. A game whose files come from an SD card has a `card.py` with a function `files()`, and its card is made by itself; `games/music-player` is an example.

## Pictures that must stay the same

A game that runs on never shows the same picture twice. With `still`, it holds after every press, and the same presses always lead to the same picture. This is a whole script, `flows/looks.py`:

```python
ARGS = {'still': '90', 'seed': '1'}     # how many updates run before it holds, and the dice

def flow(gc):
    gc.look('title')                    # compared with the approved picture
    gc.tap('A'); gc.look('play')
    gc.lean(1, 0); gc.look('later')     # the stick to the right, for 90 updates
    gc.pull('R')                        # a trigger
```

The first run has nothing to compare with, and fails. Look at its pictures, then `./kit.sh approve NAME` keeps them as the right ones. Do the same after a change that you meant.

## Mistakes that Dolphin forgives

`./kit.sh check NAME` plays the scripts with approved pictures once more, in a Dolphin that behaves more like a console. It takes a little longer than usual, and it shows two kinds of mistakes:

- The processor writes to its own fast memory first, and the graphics chip does not look there. A picture or mesh that was made while the game runs must be written out before the chip reads it. The kit does that for you. Your own code with `unsafe`, or a C library, may forget it.
- Memory that nobody has used yet is full of zeros in Dolphin, and full of anything on a console.

Both make the picture differ from the approved one, or stop the game. It does not find everything: how fast a real console is, and how real cards and discs behave, only a real console shows.

## What a picture costs

`./kit.sh perf NAME` measures a scene against the budgets in the game's `gcdev.toml`. `--flow play` measures while a script plays, for 2700 pictures or as many as `--frames` says. The script must be shorter than that.
