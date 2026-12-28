# porpoise-macros

A part of [Porpoise](https://crates.io/crates/porpoise), which makes GameCube games in Rust. A game does not name this package itself: `use porpoise::prelude::*;` brings all of it.

- `it!` turns a sentence into a test: `it!("takes a life for a rock", { … });` See [Tests](https://gamecube.guide/porpoise/docs/testing/).
- `view!` and `view_file!` turn tags into a screen: `view!(ui, <column class="p-4">"Hello"</column>)`. See [Views](https://gamecube.guide/porpoise/docs/views/).

MIT.
