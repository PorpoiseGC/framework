# Write docs, comments and messages

Follow these rules when you change a page, a comment or a message of Porpoise. A user page is in `docs`, and a page for contributors is in `docs/contributing`. For commits and pull requests, see [Helping with Porpoise](../CONTRIBUTING.md#commits-and-pull-requests).

## Before you write

1. Choose one reader: someone who makes a game, or someone who changes Porpoise.
2. Choose one kind of page. The examples follow these rules:

| Kind | The reader wants to | Shape | Example |
|---|---|---|---|
| Tutorial | learn by making something | numbered steps, and each ends with something to see | [First game](first-game.md) |
| How-to | do one task | a heading for each task, a sentence, code | [Controllers](controllers.md) |
| Reference | look up a fact | the same parts in the same order, no teaching | [API reference](api/README.md) |
| Explanation | understand a choice | the answer first, then the reason, then what to do | [How the code is organized](contributing/architecture.md) |
| Troubleshooting | fix something | what you see, cause, fix | [Fix problems](troubleshooting.md) |

3. Read the code for every claim. Do not write from memory or from another page.

## Pages

1. **Cut.** Delete every sentence that does not help the reader do, choose or fix something. Then read the page again and cut once more. A page that no reader needs is deleted.
2. **Say first what the reader can do with the page.** Put the answer before the reason.
3. **Describe what is true today.** Do not tell how it was found, tried or repaired. That belongs in the commit message.
4. **Use the word that people search for.** The [glossary](glossary.md) has the terms. Link a term where a page first uses it. If a name in the code is unusual, give the usual word beside it.
5. **Name the thing.** A sentence must make sense when someone reads only that sentence. Do not start with "It", "This" or "Both" for something in another sentence.
6. **Say who acts:** you, the player, Porpoise, [Dolphin](glossary.md#dolphin), or a function.
7. **Keep it short:** one idea in a sentence, at most 25 words. At most 80 words in a paragraph.
8. **Say what code does before you show it.** In a tutorial, also say which file it goes in, and what it replaces.
9. **Give numbers with units,** and say what happens outside the range.
10. **After a step, say what the reader should see,** and what to do if they see something else.
11. **Write headings and link texts that work alone.** A heading is what someone types into a search box.
12. **State a limit where the reader meets it.** Do not describe how it was tested.
13. **Explain a fact once** and link to it. Repeat it only where a reader would make a mistake without it.
14. **Do not praise, and do not call anything easy.**

| Bad | Good |
|---|---|
| `Rumble was counted in pictures. Both are the same in a game that is fast enough.` | Time rumble in updates. `rumble(1.0, 60)` lasts one second, also when your game draws only 30 [frames](glossary.md#frame) a second. |
| `It is still held in the new scene, but not pressed there.` | If the player holds A while a scene opens, `held(A)` is true in the new scene and `just_pressed(A)` is false. |
| `They repeat while you hold them, first slowly and then faster.` | While the player holds a direction, it repeats after 0.38 seconds, and then every 0.12 seconds. |

These everyday words have more than one meaning. Write the exact one:

| Do not write | Write |
|---|---|
| picture | frame, for what the TV shows 60 times a second. Image, for a file. Screenshot, for a saved screen. Texture, on a model |
| words, letters | text, characters, font |
| dots | pixels |
| place, corner | position, [vertex](glossary.md#vertex) |
| see-through, solid | transparent, opaque |
| shoulder button | left trigger, right trigger |
| beside the game | in the background |
| pretend console | simulated console |
| the code broke | the game crashed |

Names in the code stay as they are, such as `Canvas` or `is_overlay`.

## Links below an example

Below each Rust example in a page, a line that starts with `Reference:` links the functions of Porpoise that the example calls. Do not write this line by hand. After you change an example, run:

```bash
python3 tool/check_docs.py --write
```

The website also turns the calls inside the example into links.

## Doc comments

The comments that start with `///` are shown in the editor and in the [API reference](api/README.md). Someone may see only that one text.

1. **Start with what you get or what happens,** in one sentence of at most 20 words: "Returns", "Draws", "Plays". For a type, say what it is. Leave a blank line after it.
2. **Never lean on the entry before it.** `The same for the right one` says nothing in a search result.
3. **Give the unit, the range and the default of each number.** Say what happens outside the range.
4. **Say when it returns `None`,** and what the caller should do. Errors, panics and unsafe conditions have headings of their own.
5. **Add an example** for a type that a game creates, a macro, or a call that needs a second one. `tool/check_docs.py` compiles it.
6. **Link other items** as ``[`held`]``.
7. **Leave out** types that the signature shows, how the code works inside, and who uses it.

This is the order. Delete the parts that have nothing to say:

````rust,ignore
/// Returns WHAT, or DOES WHAT.
///
/// `name` is WHAT, in UNIT, from LOW to HIGH. Outside that range, WHAT HAPPENS.
///
/// # Errors
/// Returns `KIND` when WHEN. WHAT TO DO.
///
/// # Panics
/// Panics if WHEN.
///
/// # Examples
/// ```ignore
/// THE SHORTEST REAL USE
/// ```
````

`python3 tool/api_docs.py` makes the reference. A new public name needs a line in `tool/api_pages.py`.

## Other comments

1. **Write a comment only for what the code cannot say:** a reason, a unit, a rule of the hardware, an order that matters. If a comment explains a name, change the name.
2. **Describe the code as it is.** A comment must make sense to someone who never saw the change.
3. **For a workaround, give four things:** what is at fault and its version, what goes wrong, what this code does, and when it can go.
4. **Above `unsafe`, write `// SAFETY:`** and why it is sound. If you cannot say why, do not invent a reason. Report it.
5. **A `TODO` has a link to an issue.**

## Messages

1. **Say what is wrong, and with which file, name or value.**
2. **Then say what to do,** as a command to copy if there is one.
3. **Use the words of the person who reads it.** A player sees no code, and a game maker sees no names from inside Porpoise.
4. **Do not guess, joke or blame.**

Good: "Porpoise needs Python 3.12 or later, and this is 3.9. Install one with: brew install python"

## Check your work

Run the three checks for wording and links. They are part of [the fast checks](contributing/checks.md#run-the-fast-checks), which show only errors. Alone, they also show warnings:

```bash
python3 tool/check_prose.py && python3 tool/check_comments.py && python3 tool/check_links.py
```

An error stops the check. A warning is a question: keep the sentence if it is right. Do not reword a sentence only to silence the script.

Every page and comment follows the rules, so the lists `NOT_REWRITTEN` in the scripts are empty. Do not add a file to them.

Then test the page. Give a new agent a copy of `docs`, the command `porpoise` and one task from the page. Ask it to quote each sentence that it read twice, and each place where it had to guess. Repair those places.
