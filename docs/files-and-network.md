# Files and network

Read and write files on an SD card, manage memory cards, serve a web page from the console, and start other programs.

Cards and networks are slow, so this work happens in the background. A function such as `read_file` returns a `Pending` at once. Call `take` on it in every update, until it returns the result.

## Files on an SD card

This scene reads a text file and shows it:

```rust,tests
#[derive(Default)]
struct Reader {
    file: Pending,
    text: String,
}

impl Scene for Reader {
    fn enter(&mut self) {
        self.file = read_file("notes/today.txt");
    }

    fn update(&mut self) {
        match self.file.take() {
            Some(Ok(bytes)) => self.text = String::from_utf8_lossy(&bytes).to_string(),
            Some(Err(error)) => self.text = error.message().to_string(),
            None => {} // still loading, or already taken
        }
    }

    fn draw(&self) {
        text!(40, 40, "{}", self.text);
    }
}

it!("shows the note", {
    with_file("notes/today.txt", b"Buy milk");
    start(Reader::default());
    wait(5);
    see("Buy milk");
});
```

Reference: [`read_file`](api/files.md#read_file), [`Pending::take`](api/files.md#pendingtake), [`FileError::message`](api/files.md#fileerrormessage), [`text!`](api/words.md#text-1), [`it!`](api/testing.md#it), [`with_file`](api/testing.md#with_file), [`start`](api/testing.md#start), [`wait`](api/testing.md#wait), [`see`](api/testing.md#see)

The last part is a [test](testing.md) and belongs in `src/tests.rs`. `with_file` puts a file on a simulated SD card.

| Function | Result |
|---|---|
| `read_file("notes/today.txt")` | the bytes of the file |
| `read_folder("music")` | the names in the folder. The name of a folder ends with `/`. |
| `write_file("notes/today.txt", bytes)` | `()`, which means that it worked. Porpoise creates the folders that are missing, and replaces the old file only after the new one is complete. |
| `porpoise::files::read_part(path, from, count)` | `count` bytes, from the byte `from` |

If something goes wrong, the result is a [`FileError`](api/files.md), such as `NotFound` or `NoCard`. `message()` returns a sentence for the player.

### Where to put the files

Make a folder `card` beside `Cargo.toml`, and put the files into it:

```text
moon-lander/
├── Cargo.toml
└── card/
    └── levels/
        └── one.txt
```

This game reads the file with `read_file("levels/one.txt")`. [`porpoise release`](console.md#make-the-file) puts everything from `card` into the disc image.

If you give players the `.dol` file instead, they need the files in a folder with the name of the game, beside the `.dol` file:

```text
games/
├── moon-lander.dol
└── moon-lander/
    └── levels/
        └── one.txt
```

The folder `moon-lander` is the game's own folder. It has the `name` from `Cargo.toml`, so a player can rename the `.dol` file, but not the folder. The player can also put `moon-lander.dol` into `moon-lander`.

If the file is not there, Porpoise tries these places in order:

1. `levels/one.txt` in the disc image, if [Swiss](glossary.md#swiss) started one from the SD card.
2. `levels/one.txt` beside the `.dol` or `.iso` file.
3. `levels/one.txt` from the root of the card.
4. `levels/one.txt` on the disc in the drive, if the game was started from it.

Other games can have files in places 2 and 3. The game's own folder comes before the disc image. A player can therefore replace a level or a song without a new image.

`write_file` always writes to the game's own folder. `read_folder` lists only the first folder that it finds.

The program that starts your game must tell Porpoise where it is, as Swiss does. If it does not, the game's own folder is at the root of the card.

Porpoise uses the SD card in Serial Port 2. If there is none, it uses the one in memory card slot B. A game that was started from slot B tries slot B first.

`porpoise dev` and `porpoise play` have no SD card. To try your files in [Dolphin](glossary.md#dolphin), [give a script an SD card](scripts.md#settings-for-a-script).

### Read a file that is larger than the memory

A file must fit into the [free memory](rust.md#mind-the-memory). Read a larger one with `read_part`, one piece at a time. [Music Player](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player) plays long songs this way.

## The files on a memory card

To keep the progress of your own game, use [`save` and `load`](saving.md). The functions in `porpoise::cards` are for tools that manage the saves of all games:

| Function | Result |
|---|---|
| `read_card(Slot::A)` | a `CardList` with the files, the size of the card and what is free |
| `copy_to_other_slot(Slot::A, file)` | `()` when the copy is complete |
| `delete(Slot::A, file)` | `()` when the file is gone for good. Ask the player first |

Take the results as you do for a file. After a copy or a deletion, call `read_card` again, because the list does not change by itself. [Card Manager](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/card-manager) is a complete program, and the [memory card reference](api/memory-cards.md) lists every function.

## A page that a browser can open

A `WebServer` answers browsers through the [broadband adapter](glossary.md#broadband-adapter). Call `next_request` in every update, and answer each request. This page has a form and shows its text on the TV:

```rust,scene
use porpoise::net::{WebServer, escape_html};

struct Board {
    server: WebServer,
    message: String,
}

impl Default for Board {
    fn default() -> Self {
        Board { server: WebServer::open(8080), message: String::new() }
    }
}

impl Scene for Board {
    fn update(&mut self) {
        let Some(request) = self.server.next_request() else { return };
        match request.path.as_str() {
            "/" => {
                let message = escape_html(&self.message);
                request.send_html(&format!("<p>{message}</p><form action=/say method=post><input name=message></form>"));
            }
            "/say" => {
                self.message = request.field("message").unwrap_or_default();
                request.redirect("/");
            }
            _ => request.not_found(),
        }
    }

    fn draw(&self) {
        match self.server.address() {
            Ok(address) => center!(100, "Open {address}"),
            Err(problem) => center!(100, "{problem}"),
        }
        center!(240, "{}", self.message);
    }
}
```

Reference: [`WebServer::open`](api/network.md#webserveropen), [`WebServer::next_request`](api/network.md#webservernext_request), [`escape_html`](api/network.md#escape_html), [`Request::send_html`](api/network.md#requestsend_html), [`Request::field`](api/network.md#requestfield), [`Request::redirect`](api/network.md#requestredirect), [`Request::not_found`](api/network.md#requestnot_found), [`WebServer::address`](api/network.md#webserveraddress), [`center!`](api/words.md#center)

- **Redirect after a form,** so that a reload does not send the form again.
- **Use `escape_html`** for all text that a visitor typed. Without it, a visitor can put HTML into your page.
- **Keep the page in a file** if it is long. `assets/page.html` is the text `PAGE` in your code.
- **Send images or data** with `respond("application/json", bytes)`.
- **Answer within 5 seconds.** After that, the browser gets no answer. Browsers wait in line, and a request that is longer than 4095 bytes is cut off.

In a test, `visit("/")` and `send_form` act as the browser: see [Tests](testing.md).

### Open the page from your phone

Dolphin's own network does not let other devices in. Name the port in the `Cargo.toml` of your game, and `porpoise dev` and `porpoise play` open it on your Mac:

```toml
[package.metadata]
visitors = 8080
```

Use the same port in `WebServer::open`, and one above 1023. Run the game, and open the address on the TV with a phone in the same Wi-Fi. If macOS asks whether Python may accept incoming connections, allow it.

With this setting, the game in Dolphin can reach only your Mac, and no other device.

A console with a broadband adapter has an address of its own and does not need the setting. With port 80, the address needs no number at the end.

## Load a page from the network

`fetch` loads a page, and you take the result as with a file:

```rust
let mut news = porpoise::net::fetch("http://192.168.1.10/news.txt");
if let Some(Ok(bytes)) = news.take() {
    log!("{}", String::from_utf8_lossy(&bytes));
}
```

Reference: [`fetch`](api/network.md#fetch), [`Pending::take`](api/files.md#pendingtake), [`log!`](api/scenes.md#log)

Keep the `Pending` in your scene. The address must start with `http://` and an IP address. Names such as `example.com` and `https` do not work.

Without a network, the error is `NoNetwork`. To test this case, call [`without_network`](api/testing.md#without_network) before `start`.

## Start another program

`start_program` ends your program and starts another one from the same disc:

```rust
porpoise::programs::start_program("programs/pinball/program.dol");
log!("this program is not on the disc");
```

Reference: [`start_program`](api/programs.md#start_program), [`log!`](api/scenes.md#log)

The call returns only if the disc has no such program, or if Swiss started the disc image from an SD card. Dolphin and a replacement for the disc drive can start the other program. The other program returns to the one that the disc started with, when it ends or when the player presses Reset.

In a launcher, you can let the player come back without leaving the sofa. Call [`start_program_with_back_buttons`](api/programs.md#start_program_with_back_buttons) instead. Holding START and Z for 0.75 seconds then does the same as Reset in the other program.

While the next program loads, the TV shows your last [frame](glossary.md#frame) with a loading animation. The animation covers the lines from `y` 330 to 422, so leave them empty. After the return, `last_program()` tells you which program ran.

To make such a disc, see [Put your programs on one disc](contributing/samples.md#put-your-programs-on-one-disc).
