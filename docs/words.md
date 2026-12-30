# Words

```rust,draw,show=words
title!(50, "Moon Lander");
center!(120, "Land softly, and far from the rocks");

text!(60, 190, "Fuel {}%", 82);
right!(580, 190, "Best {}", 1240);

text_color(GOLD);
text!(60, 230, "Everything after ink is gold");
text_color(OFF_WHITE);

font(&TINY);
text!(60, 270, "TINY is for small print, and has é, ñ and ü.");
paragraph(60, 310, 240, "A paragraph goes on to as many lines as it needs. None is wider than you say.");
text!(340, 310, "{}", truncate("A name that is much too long for this place", 240));
```

![A title, centred words, words at both sides, gold words, small print, a paragraph on three lines, and a long name that ends in dots](pictures/words.png)

| | |
|---|---|
| `text!(x, y, …)` | starts at a place |
| `right!(x, y, …)` | ends at a place, so numbers can grow to the left |
| `center!(y, …)` | in the middle of the screen |
| `center_at!(x, y, …)` | with its middle at a place, such as a button |
| `title!(y, …)` | large, in the middle, and in the accent color |
| `paragraph(x, y, width, words)` | on several lines; gives back where the next thing can go |

All that end in `!` take values as Rust's own `println!` does: `text!(40, 30, "{:.1} m", height)`.

## Letters

`TINY`, `SMALL` and `BIG` are there, and `SMALL` is the usual one. `font(&TINY)` changes the letters and `text_color(GOLD)` the color, for all words after it until the scene has been drawn. The next scene starts fresh.

Letters with marks, such as é and ñ, are in `TINY` and `SMALL`. `BIG` shows them without the mark. For letters of your own, see [assets from your own code](making-assets.md#letters).

## Words that must fit

`truncate` shortens words to a width, and their end becomes dots. To measure first, ask the font:

```rust
let width = BIG.width(format_args!("{score}"));
rectangle(320.0 - width / 2.0 - 10.0, 100, width + 20.0, 60, BLUE);
```

## Keep away from the edge

A TV can hide the outer edge of the picture. Keep words 30 or so away from it.

## For yourself

`log!("lives {}", 3)` writes a line in the terminal on the Mac, and nothing on the TV.

Look it up: [Words](api/words.md).
