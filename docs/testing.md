# Tests

A test starts a scene, presses buttons and looks at the screen, as a player would. If you know Pest or Jest, you can read it already.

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
    dont_see("Closed");
    hear(COIN);
});
```

```bash
porpoise test star-catcher
```

```text
  star-catcher
  ✓ starts on the title and plays when A is pressed
  ✓ gives a point for a star
  ✓ takes a life for a rock
  ✓ flies where the stick points and never off the screen
  ✓ ends without lives and keeps the best score
  ✓ tells the player when nothing can be kept

  6 passed in 0.5 s
```

There is no emulator in this. The game runs on the Mac with a pretend console around it, which has a screen, a speaker, controllers, cards and a network. That is why all tests of a game take about a second, and why you can run them after every change.

The name of a test is a sentence, so the list of tests says what the game does.

## When one fails

The message says what was wrong in the words of the test, and shows the screen:

```text
  ✗ gives a point for a star
      at games/star-catcher/src/tests.rs:22

      "Stars 2" is not on the screen. This is:
        Stars 1

  ✗ takes a life for a rock
      at games/star-catcher/src/tests.rs:30

      Expected 2 to be 3
```

## The player's hands

| | |
|---|---|
| `press(A)`, `hold(A)`, `release(A)` | a button |
| `push_stick(1, 0)`, `push_c_stick(0, -1)`, `pull_triggers(1, 0)` | up is negative |
| `controller(2).press(B)` | the same for the other three; also `plug_in`, `unplug` and `is_rumbling` |
| `wait(60)` | a second goes by, without you waiting for it |

## Eyes and ears

| | |
|---|---|
| `see("words")`, `dont_see("words")` | what is on the screen |
| `scene_name()` | the name of the scene on top |
| `count(HEART)` | how often a picture is there |
| `hear(COIN)`, `times_heard(COIN)` | sounds |
| `hear_music(TUNE)`, `streamed()` | the music, and every sample of a stream |
| `screen()` | all words on the screen, one line each |
| `started_program()` | which program was started with `start_program`; `with_last_program("…")` before `start` pretends that one ran before |
| `card_operations()` | what the program asked `porpoise::cards` to do |

## Expect

For everything that cannot be seen or heard:

```rust,tests
#[derive(Default)]
struct Play {
    ship: Vec2,
    lives: i32,
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
    }
    fn draw(&self) {}
}

it!("flies to the right", {
    start(Play { ship: vec2(320, 240), lives: 3 });

    push_stick(1, 0);
    wait(10);

    expect(current_scene::<Play>().ship.x).to_be_greater_than(320); // looks into the scene on top
    expect(current_scene::<Play>().ship.y).to_be_close_to(240);
    expect(current_scene::<Play>().lives).to_be(3);
    expect(scene_name()).not().to_be("GameOver");
});
```

`current_scene_mut::<Play>().lives = 1` changes something in the middle of a test.

`to_be`, `to_be_close_to`, `to_be_greater_than` and `to_be_less_than` are there, and `not()` turns the next one around. They can follow each other: `expect(x).to_be_greater_than(0).to_be_less_than(10)`.

## Begin in the middle

A test does not have to play up to the interesting moment. Make the scene as you want it, and start there:

```rust,ignore
it!("takes a life for a rock", {
    let mut play = Play::default();
    play.rocks = vec![play.ship]; // a rock, right where the ship is
    start(play);

    wait(1);
    expect(current_scene::<Play>().lives).to_be(2);
    hear(CRASH);
});
```

## Switch the console off

`restart` switches it off and on again. What was saved is still there, and everything else is gone.

```rust,tests
struct Title;

impl Scene for Title {
    fn update(&mut self) {
        if just_pressed(A) {
            save("best", 12);
        }
    }
    fn draw(&self) {
        center!(200, "Best score {}", load("best", 0));
    }
}

it!("keeps the best score", {
    start(Title);
    see("Best score 0");
    press(A);

    restart(|| Title);
    see("Best score 12");
});
```

## Break something on purpose

What rarely happens on your desk happens to players. Each of these is one line. Put it in before `start`:

```rust,check
with_card(porpoise::testing::CardStatus::Full); // the card for `save`: also Missing, Damaged and WrongDevice
with_file("music/song.wav", b"RIFF"); // an SD card; without any file there is no card
with_card_files(Slot::A, 59, 55, &[("DKITHB", "kites", 4, "Paper Kites")]); // a memory card with 59 blocks, for porpoise::cards
with_card_work_failing(FileError::StorageFull); // copies and deletes go wrong
with_page("http://192.168.1.10/news.txt", b"News"); // the network
insert_other_card("best", 50); // after `start`: another card, with a save that the game has not read
without_network();
without_controller();
```

## Play as if the game were slow

A game that draws too slowly does two or three updates between two frames, and a press must still count once. `updates_per_frame(2)`, after `start`, plays the rest of the test like that:

```rust,check
updates_per_frame(2);
press(A);
```

## Programs with a page

`visit("/")` opens a page of your `WebServer`, `send_form("/say", "words=Hello")` sends a form, and `page()` is the answer.

```rust,tests
struct Greeter {
    site: porpoise::net::WebServer,
}

impl Scene for Greeter {
    fn update(&mut self) {
        if let Some(request) = self.site.next_request() {
            let name = request.field("name").unwrap_or("stranger".to_string());
            request.send_html(&format!("<h1>Hello {}</h1>", porpoise::net::escape_html(&name)));
        }
    }
    fn draw(&self) {}
}

it!("greets whoever visits", {
    start(Greeter { site: porpoise::net::WebServer::open(80) });

    send_form("/", "name=Ann");
    wait(2);
    expect(page().contains("Hello Ann")).to_be(true);
});
```

## Next

A test on the Mac cannot say whether the picture is pretty, or whether the graphics chip agrees. For that, a test can [play the real program in Dolphin](dolphin-tests.md).

Look it up: [Testing](api/testing.md).
