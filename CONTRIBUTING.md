# Helping with Porpoise

Thank you for looking. Porpoise is young, so the most useful thing is to hear where it was hard. Make something small with it, and [tell us](https://github.com/PorpoiseGC/framework/issues) what you tried, what you expected and what happened.

**Do you have a GameCube that starts homebrew?** Nothing made with Porpoise has run on one yet. Even "the picture was black" is worth a lot. Say which loader, which TV and which program.

## Changing something

1. Read [how it is made](docs/how-it-is-made.md). It has the parts, the rules and the checks to run.
2. Write the line that you wish you could write in a game, and start from there. For anything larger, open an issue first, so that nobody works for nothing.
3. Try it in a game: `porpoise new trial --path` makes one that uses your copy of Porpoise, and not the published package.
4. Add a test. A test in Porpoise reads like a sentence: `it!("takes a life for a rock", { … })`.
5. Run the checks for what you changed. Those that need Dolphin run only on your Mac, and not on GitHub.

## What we cannot take

- Anything from Nintendo's development kit, manuals or games, or from a leak. Also not "just to look at".
- Art, music or code that you did not make, unless its licence allows it and you name it in [NOTICES.md](NOTICES.md).

Use AI if you like, as we do. Read what it wrote and run it before you send it, and say what you tried yourself.

What you send comes under the [MIT licence](LICENSE), like the rest.
