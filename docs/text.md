# Text

Write scores, titles and paragraphs on the screen. The [text reference](api/words.md) lists every function.

Call these functions in `draw`. The first numbers are the position in pixels, and `y` is the top of the line:

```rust,draw,show=words
title!(50, "Moon Lander");
center!(120, "Land softly, and far from the rocks");

text!(60, 190, "Fuel {}%", 82);
right!(580, 190, "Best {}", 1240);

text_color(GOLD);
text!(60, 230, "Gold from here on");
text_color(OFF_WHITE);

font(&TINY);
text!(60, 270, "The TINY font, with é, ñ and ü");
paragraph(60, 310, 240, "A paragraph starts a new line where it must. No line is wider than 240 pixels.");
text!(340, 310, "{}", truncate("A name that is too long for the space it has", 240));
```

Reference: [`title!`](api/words.md#title), [`center!`](api/words.md#center), [`text!`](api/words.md#text-1), [`right!`](api/words.md#right), [`text_color`](api/words.md#text_color), [`font`](api/words.md#font), [`paragraph`](api/words.md#paragraph), [`truncate`](api/words.md#truncate)

![A large gold title, a centered line, a line at each side, a gold line, small text, a paragraph on three lines, and a long name that ends in three dots](pictures/words.png)

| Call | Where the text goes |
|---|---|
| `text!(x, y, …)` | starts at `x` |
| `right!(x, y, …)` | ends at `x`, so a growing number does not leave the screen |
| `center!(y, …)` | in the middle of the screen |
| `center_at!(x, y, …)` | with its middle at `x`, for a label on a button |
| `title!(y, …)` | in the middle of the screen, large and in the [accent color](drawing.md#colors) |
| `paragraph(x, y, width, text)` | on as many lines as it needs. Returns the `y` below the last line |

The calls with `!` put values in the text as Rust's `println!` does: `text!(40, 30, "{:.1} m", height)` shows one digit after the point.

Some TVs hide the outer edge of the screen. Keep text at least 30 pixels away from it.

<a id="letters"></a>

## Choose a font and a color

`font` and `text_color` change all text after them, until the end of `draw`. The next scene and the next [frame](glossary.md#frame) start with `SMALL` and `OFF_WHITE` again.

| Font | Height of a line | Characters |
|---|---|---|
| `TINY` | 20 pixels | English and western European letters |
| `SMALL` | 28 pixels | English and western European letters |
| `BIG` | 66 pixels | English letters. It shows é as e |

A character that a font does not have, such as € or a curly quote, becomes a question mark. To add a font of your own, see [Fonts](making-assets.md#letters).

## Fit text into a space

`truncate` shortens a text to a width in pixels and ends it with three dots. To make a box fit its text, measure the text first:

```rust
let width = BIG.width(format_args!("{score}"));
rectangle(320.0 - width / 2.0 - 10.0, 100, width + 20.0, 66, BLUE);
title!(100, "{score}");
```

Reference: [`Font::width`](api/words.md#fontwidth), [`rectangle`](api/shapes.md#rectangle), [`title!`](api/words.md#title)
