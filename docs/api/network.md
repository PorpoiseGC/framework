<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Network

The network, through the broadband adapter: fetch a page, or be one.

From [`crates/porpoise/src/net/mod.rs`](../../crates/porpoise/src/net/mod.rs).

## `fetch`

Starts fetching an address that begins with `http://` and a number, such as `http://192.168.1.10/news.txt`. Names such as `example.com` do not work yet. Take the answer as with a file.

```rust,ignore
fn fetch(address: &str) -> Pending
```

## `WebServer`

A small web server. Look at `next_request` in every update.

### `open`

Starts to listen on a port. With 80 the address needs no number at its end.

```rust,ignore
fn open(port: u16) -> WebServer
```

### `address`

Where a browser finds it, once there is a network. Before that it says why not.

```rust,ignore
fn address(&self) -> Result<String, &'static str>
```

### `next_request`

The next visitor who waits for an answer, or nothing.

```rust,ignore
fn next_request(&mut self) -> Option<Request>
```

## `Request`

Somebody asks for a page.

```rust,ignore
struct Request {
    /// Such as `/lamp`, without what comes after a question mark.
    path: String,
    /// What a form sent, or the words after the question mark. `field` reads it.
    body: String,
}
```

### `field`

What was filled in on a form: `request.field("color")` for `<input name="color">`. Nothing when there is no such field.

```rust,ignore
fn field(&self, name: &str) -> Option<String>
```

### `send_html`

Sends a page of text with HTML in it.

```rust,ignore
fn send_html(self, page: &str)
```

### `redirect`

Sends the browser to another page: after a form, `request.redirect("/")` shows the first page again.

```rust,ignore
fn redirect(self, path: &str)
```

### `respond`

Sends a page: `request.respond("text/html", page.as_bytes())`.

```rust,ignore
fn respond(self, kind: &str, page: &[u8])
```

### `not_found`

Says that there is no such page.

```rust,ignore
fn not_found(self)
```

## `escape_html`

Words that somebody typed, made safe to put in a page: a `<` in them shows as `<`.

```rust,ignore
fn escape_html(words: &str) -> String
```
