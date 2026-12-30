# Apps and tools

A program does not have to be a game. File managers, players, servers and testers use the same scenes. Whole ones to read: `card-manager`, `music-player`, `web-panel`, `controller-tester`, `elements` and `launcher` in `games`.

## A long list

A menu can scroll, stand in a column, and show a value at the right.

```rust,scene
struct Songs {
    names: Vec<(String, u32)>,
}

impl Scene for Songs {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(90);
        menu.column(40, 560); // from the left, and how wide
        menu.visible_rows(8); // rows at once; the others scroll into view
        for (name, size) in &self.names {
            if menu.button_with(truncate(name, 400), format_args!("{size} KB")) {
                log!("play {name}");
            }
        }
    }

    fn draw(&self) {
        text!(40, 40, "{} songs", self.names.len());
    }
}
```

More kinds of rows: `text` for words that cannot be chosen, `button_if` for one that may be switched off, `toggle`, `slider` for numbers and `select` for one from a list. `menu.sounds(STEP, CHOOSE)` makes it heard, `menu.start_at(3)` opens it on another row, and `menu.chosen()` says which row it is on.

That is enough for most lists. For a screen with boxes, several columns or tabs, describe it with tags and classes instead: see [views](views.md).

## Files on an SD card

Reading goes on beside the game, so the picture never waits. Ask each update whether it is there.

```rust,scene
#[derive(Default)]
struct Reader {
    file: Pending,
    words: String,
}

impl Scene for Reader {
    fn enter(&mut self) {
        self.file = read_file("notes/today.txt");
    }

    fn update(&mut self) {
        match self.file.take() {
            Some(Ok(bytes)) => self.words = String::from_utf8_lossy(&bytes).to_string(),
            Some(Err(why)) => self.words = why.message().to_string(), // "There is no card"
            None => {} // not yet
        }
    }

    fn draw(&self) {
        text!(40, 40, "{}", self.words);
    }
}
```

When the program was started from a disc, files that are not on the card come from the disc.

`read_folder("music")` gives the names in a folder, where folders end in `/`. `write_file` keeps the old file whole until the new one is. For a file that is larger than the memory, `porpoise::files::read_part(path, from, bytes)` reads a piece.

## The files on a memory card

For saves of your own use `save` and `load`. This is for tools that work with the saves of every game.

```rust,scene
use porpoise::cards::{CardList, Slot, copy_to_other_slot, read_card};

#[derive(Default)]
struct Card {
    list: Pending<CardList>,
    copy: Pending<()>,
}

impl Scene for Card {
    fn enter(&mut self) {
        self.list = read_card(Slot::A);
    }

    fn update(&mut self) {
        if let Some(Ok(card)) = self.list.take() {
            log!("{} of {} blocks free", card.free, card.blocks);
            if let Some(file) = card.files.first() {
                self.copy = copy_to_other_slot(Slot::A, file);
            }
        }
        if let Some(Err(why)) = self.copy.take() {
            log!("{}", why.message()); // for example "It is there already"
        }
    }

    fn draw(&self) {}
}
```

`porpoise::cards::delete` deletes a file for good, so ask the player first.

## Start another program

`start_program("programs/pinball/program.dol")` from `porpoise::programs` ends this program and starts one from the disc. That one comes back when it ends, or when the player holds START and Z. While it loads, the TV keeps the last picture that this program drew, and a block hops along below its middle as the program comes in. So draw the name of the program first, and leave the lines from 330 to 422 empty. `last_program()` tells which one it was. The whole launcher is in [launcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/launcher), and `porpoise samples` plays it.

## A disc with your own programs

`porpoise samples` is not only for ours. In a folder with several programs it makes one disc of all that have a `picture.png` beside their `Cargo.toml`. It needs a program called `launcher`: take [ours](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/launcher), and change it as you like. The list shows the `description` from each `Cargo.toml`, and a title of your own from here:

```toml
[package.metadata]
title = "Moon Lander"
```

## A page that a browser can open

```rust,scene
struct Server {
    site: porpoise::net::WebServer,
    visits: i32,
}

impl Scene for Server {
    fn update(&mut self) {
        if let Some(request) = self.site.next_request() {
            self.visits += 1;
            request.send_html(&format!("<h1>Visit {}</h1>", self.visits));
        }
    }

    fn draw(&self) {
        match self.site.address() {
            Ok(address) => center!(240, "Open {address}"),
            Err(why) => center!(240, "{why}"),
        }
    }
}
```

A form on the page sends what was filled in. An `.html` file in `assets` is text, as a `.txt` file is.

```rust
let mut site = porpoise::net::WebServer::open(80); // with 80 the address needs no number at its end
if let Some(request) = site.next_request() {
    match request.path.as_str() {
        "/say" => {
            log!("{}", request.field("words").unwrap_or_default()); // <input name="words">
            request.redirect("/"); // so that loading it again does not send the form again
        }
        "/" => request.send_html("<form action=/say method=post><input name=words></form>"),
        _ => request.not_found(),
    }
}
let safe = porpoise::net::escape_html("a < b"); // what a stranger typed must stay words
```

`request.send_html` sends a page. For anything else, such as data or a picture, `request.respond("application/json", bytes)` says what it is.

A page from another machine comes as a file does: `porpoise::net::fetch("http://192.168.1.10/news.txt")`. Only addresses with numbers work.

Dolphin's own network lets nobody visit the console. Tell Porpoise that your program wants visitors, with the port in its `Cargo.toml`:

```toml
[package.metadata]
visitors = 8080
```

Then `porpoise dev` and `porpoise samples` open that port on this Mac, and a phone on the same Wi-Fi can open the address that the TV shows. macOS may ask whether Python may take calls from outside: allow it. Such a program can call this Mac, and nobody else. With `visitors`, use a port above 1023, because others on the Mac often have 80. Your router needs no change, and neither does a real console, which has an address of its own.

## How much memory is left

```rust
log!("{} KB left", memory_left() / 1024);
```

There are 24 MB for everything: the program, its pictures and sounds, and what it asks for while it runs.

## Come to an end

`porpoise::scene::quit()` goes back to where the program was started from. The player can hold START and Z for the same.
