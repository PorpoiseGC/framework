# Write a test for Porpoise

Choose the right kind of test for a change to Porpoise, and make sure that it can fail. For the tests of a game, read [Testing](../testing.md).

```rust,tests
#[derive(Default)]
struct Door {
    open: bool,
}

impl Scene for Door {
    fn update(&mut self) {
        self.open |= just_pressed(A);
    }

    fn draw(&self) {
        center!(200, "{}", if self.open { "Open" } else { "Closed" });
    }
}

it!("opens the door with A", {
    start(Door::default());
    see("Closed");

    press(A);

    see("Open");
    dont_see("Closed");
});
```

Reference: [`just_pressed`](../api/controllers.md#just_pressed), [`center!`](../api/words.md#center), [`it!`](../api/testing.md#it), [`start`](../api/testing.md#start), [`see`](../api/testing.md#see), [`press`](../api/testing.md#press), [`dont_see`](../api/testing.md#dont_see)

## What needs a test

Write a test in the same change for what a game or a player relies on: a public function, what the player sees, hears or saves, a file format, and an error message.

For a bug, first write a test that fails for the reported reason. Name it after the correct behavior. Then fix the bug.

Do not test a constant, a function that only passes its arguments on, or what the compiler already guarantees. Delete a test only when its behavior is gone on purpose, or when another test finds the same mistakes. Give the reason in the commit message.

Every released version of Porpoise wrote saves that later versions must load. Never change the files in `storage/saves`, `checks/card-check/saves` or `tool/old-saves`.

## Choose the fastest kind

Use the first row that can show the mistake:

| Kind | Use it for |
|---|---|
| A function on the Mac | rules, calculations, converters, file formats |
| A scene on the Mac | what a player does and reads, and a missing card, controller or network |
| `check_stream.c`, `check_views.py`, `check_test_command.py` | sound, messages about views, and `porpoise test --only` |
| A test or script in [Dolphin](../glossary.md#dolphin) | colors, positions and what covers what |
| `checks/card-check`, `checks/console-check` | the engine: memory card, disc, Reset, real timing |
| A real console | what Dolphin does not copy, by hand before a release |

[Check a change](checks.md) has the commands.

## Write the test

- **Use `it!` and a sentence.** One test checks one behavior. `porpoise-build` and `porpoise-macros` cannot use `it!`, so they have `#[test]`.
- **Check results, not fields.** Use `see`, `hear` or a public function. Use `current_scene` only for what is not on the screen, such as a position.
- **Write the expected value out.** A test that repeats the calculation repeats its mistake.
- **Keep what matters in the test.** The reader should not need another file to see why a value is right.
- **Show that something can appear before you check that it is gone.** `dont_see` also passes when the text has a typing mistake.
- **Test at 1, 2 and 3 updates for each [frame](../glossary.md#frame)** when you count time, such as a repeat or a rumble. [`updates_per_frame`](../api/testing.md#updates_per_frame) sets the number.
- **Try many random seeds** when the sentence says "never" or "always".
- **Wait for a condition.** Never sleep, and never read the Mac's clock. In a script, wait for a text on the screen.
- **Compare a screenshot only for what text cannot show.** Set `pause_after` and `seed`, and look at each new image before you approve it.

## Rules that a script checks

`python3 tool/check_tests.py` is part of [the fast checks](checks.md#run-the-fast-checks). It fails when:

- a test uses `#[test]` in a package that can use `it!`
- a test checks nothing, so that it fails only when the code panics
- a test sleeps or reads the Mac's clock
- a script compares screenshots without `pause_after` in `ARGS`, or without `seed` in a game that uses chance

Before a review, list the tests that are gone, the checks that changed, and the approved screenshots that are different:

```bash
python3 tool/check_tests.py --since main
```

The script does not know why they changed. Give the reasons in the pull request.

## See the test fail

Break the behavior, run the test and read its message. The message must say what is wrong without a debugger. Then undo the break. Say in the pull request what you broke.

## Keep the tests honest

When a test fails, find out whether the code or the test is wrong. This rule is for people and for coding agents. Unless the task asks for exactly that change, do not:

- weaken or remove a check, or allow a larger difference
- delete, rename or skip a test
- approve a screenshot without looking at it
- write code that recognizes a test
- make the simulated console less like the real one
- say that tests pass without running them on the final code

If the task and a test contradict each other, stop. Report what each one asks for, and which one you think is wrong.

A test that fails without a reason is a fault. Repair it, and do not add a retry or a longer wait.

## Film a test

Show a change in a pull request with a film of a test. [Show before and after](../../CONTRIBUTING.md#show-before-and-after) has the steps. Each test with [`in_dolphin`](../testing.md#test-the-real-program-in-dolphin) can become one, with sound. Name the program and a part of the test's sentence:

```bash
porpoise film moon-lander "coins on the memory card"
```

The film is in `.gcdev/films`. Below the game it shows the sentence of the test and each button that is pressed. `caption("The player buys a coin")` in the test changes the text from there on. The film pauses before each button, so music from a file can have a gap there.

| Option | What it does |
|---|---|
| `--clean` | leaves out the text and the buttons |
| `--before main` | also films the game at that commit of its own repository, and puts both side by side. The commit must already have `in_dolphin` |
| `--to FOLDER` | saves the film in this folder |
