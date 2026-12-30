# Helping with Porpoise

Thank you for looking. You can help most by making something small with Porpoise, and [telling us](https://github.com/PorpoiseGC/framework/issues) where it was hard: what you tried, what you expected, and what happened.

**Do you have a GameCube that starts homebrew?** Only one game made with Porpoise has run on one so far, and this version has not been tried. Try a program, and tell us what happened, even if the screen stayed black. Name the loader, the TV and the program.

## Change something

1. For anything larger than a small fix, open an issue first, so that you do not work on something that cannot be merged. Begin the issue with the line of code that you want to write in a game.
2. Read [How the code is organized](docs/contributing/architecture.md). It has the folders and the rules.
3. Try your change in a game. `porpoise new trial --path` makes one that uses your copy of Porpoise.
4. [Write a test](docs/contributing/testing.md), such as `it!("takes a life for a rock", { … })`.
5. [Run the checks](docs/contributing/checks.md) for what you changed. They run on your Mac, and nothing runs them on GitHub.

To add a program to the samples, see [Add a sample program](docs/contributing/samples.md). For docs, comments and messages, see [the rules for them](docs/writing.md).

## What we cannot take

- Anything from Nintendo's development kit, manuals or games, or from a leak. Do not use it as a reference either.
- Art, music or code that you did not make, unless its license allows it and you name it in [NOTICES.md](NOTICES.md).

You may use AI, as we do. Read and run what it wrote before you send it, and say what you tried yourself.

Your contribution comes under the [MIT license](LICENSE), like the rest.

## Commits and pull requests

Say what changed and why, in as few words as that takes. The diff shows how.

- **Title:** a command, such as "Fix", "Add" or "Keep". Start with a capital, no period at the end, no `feat:` or `fix:` prefix. Aim for 50 characters, never more than 72.
- **One purpose.** If the title needs a comma or a second "and", split the change. Keep renames and formatting apart from behavior.
- **Name the thing.** Write `quit()` or "the Reset button", not "some fixes". The title must make sense in a list a year from now.
- **Body:** only when the title leaves a question open. Give the problem and who meets it, then what is different now. Usually one to three sentences.
- **Say what can surprise:** a changed API, a cost, a risk, something not tested on a console. Give numbers for anything called faster or smaller.
- **Links and credit:** `Fixes #12`, `Requires #34`, `Thanks to @name`. Summarize what is behind a link.
- **Leave out:** how you worked, what you tried first, a list of files, a retelling of the diff, and a list of passed checks. A rule for later changes goes into the docs.
- **Format:** one paragraph is one line, never wrapped by hand. Attribution lines that AI tools add stay as they are.

A pull request is squashed into one commit, so its title follows the same rules. Its description can also have screenshots from before and after for anything visible, a short code example for a new API, how to try it, and where a reviewer should look. Skip headings for a small change. Drop every template line that has nothing to say.

| | Good | Bad |
|---|---|---|
| Commit | **Keep a save made right before `quit()`**<br>Writing starts after the update, so `quit()` ended the program first and the save was lost. Every exit now waits for the memory card. | **Saving improvements, and other fixes**<br>Changed `save.c` and `jobs.c`. First tried a delay, which did not work. All tests pass. |
| Pull request | **Show a message when the disc lid is open**<br>An open lid stopped loading and blocked the memory card, with nothing on the screen. The player now sees what to do, and saving goes on. Tried in Dolphin only. | **Disc improvements**<br>This PR introduces comprehensive lid handling. Files changed: … Checks: `cargo fmt` ✓, `cargo clippy` ✓, … |

Commit template:

```text
<Command that says what changes>

<The problem and who meets it. What is different now. What can surprise.>

Fixes #<number>
```

Pull request template:

```markdown
<What was wrong or missing, and what is different now.>

**Try it:** <command, or screenshots from before and after>
**Look at:** <risk, open question, or what is not tested>
Fixes #<number>
```
