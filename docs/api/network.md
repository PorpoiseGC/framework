<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Network

Load a page from the network, or serve one, through the broadband adapter.

Not included in `porpoise::prelude`: each entry shows the `use` line that it needs. New to this? Read [Files and network](../files-and-network.md) first.

| Fetch a page |  |
| --- | --- |
| [`fetch`](#fetch) | Starts to load a page from the network. |

| Serve a website |  |
| --- | --- |
| [`WebServer`](#webserver) | A web server on the console. |
| [`WebServer::open`](#webserveropen) | Starts the server on a port, such as 80. |
| [`WebServer::address`](#webserveraddress) | Returns the address for a browser, such as `http://192.168.1.20/`. |
| [`WebServer::next_request`](#webservernext_request) | Returns the next request that waits for an answer, or `None` if there is none. |
| [`Request`](#request) | A request from a browser. |
| [`Request::field`](#requestfield) | Returns the value of a form field, or `None` if there is no such field. |
| [`Request::send_html`](#requestsend_html) | Answers with an HTML page. |
| [`Request::redirect`](#requestredirect) | Sends the browser to another page of the server. |
| [`Request::respond`](#requestrespond) | Answers with data of any kind. |
| [`Request::not_found`](#requestnot_found) | Answers with the error 404, for a page that does not exist. |
| [`escape_html`](#escape_html) | Escapes the HTML characters `&`, `<`, `>` and `"` in a text. |

## Fetch a page

### `fetch`

```rust,ignore
use porpoise::net::fetch;

fn fetch(address: &str) -> Pending
```

Starts to load a page from the network. Take the result from the [`Pending`](files.md#pending) in later updates.

`address` has an IP address, such as `http://192.168.1.10/news.txt`, and can have a port. Names such as `example.com` and `https` do not work.

**Errors**

The result is `NoNetwork` if there is no network. It is `NotFound` if the other computer does not answer or does not have the page. For a wrong address and all other answers, it is `Failed`.

## Serve a website

### `WebServer`

```rust,ignore
use porpoise::net::WebServer;

struct WebServer
```

A web server on the console.

Keep it in a field of your scene, and call [`next_request`](#webservernext_request) in every update. It stops when it is dropped.

**Example**

```rust
use porpoise::net::WebServer;

let mut server = WebServer::open(80);
if let Some(request) = server.next_request() {
    request.send_html("<h1>Hello</h1>");
}
```

#### `WebServer::open`

```rust,ignore
fn open(port: u16) -> WebServer
```

Starts the server on a port, such as 80. For Dolphin, use the port that is `visitors` in your `Cargo.toml`.

#### `WebServer::address`

```rust,ignore
fn address(&self) -> Result<String, &'static str>
```

Returns the address for a browser, such as `http://192.168.1.20/`. The port is in it, unless it is 80.

**Errors**

Returns a sentence for the player while there is no network. It can go away, so ask again in every `draw`.

#### `WebServer::next_request`

```rust,ignore
fn next_request(&mut self) -> Option<Request>
```

Returns the next request that waits for an answer, or `None` if there is none.

### `Request`

```rust,ignore
use porpoise::net::Request;

struct Request
```

A request from a browser. Answer it with one of the methods within 5 seconds.

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | `String` | The path of the page, such as `/lamp`, without the question mark and what follows it. |
| `body` | `String` | The data of a form, or else the text after the question mark. Read it with [`field`](#requestfield). |

#### `Request::field`

```rust,ignore
fn field(&self, name: &str) -> Option<String>
```

Returns the value of a form field, or `None` if there is no such field.

`request.field("color")` reads `<input name="color">`. Before you show the value on a page, use [`escape_html`](#escape_html).

#### `Request::send_html`

```rust,ignore
fn send_html(self, page: &str)
```

Answers with an HTML page.

#### `Request::redirect`

```rust,ignore
fn redirect(self, path: &str)
```

Sends the browser to another page of the server.

Use it after a form, such as `request.redirect("/")`. A reload then does not send the form again.

#### `Request::respond`

```rust,ignore
fn respond(self, kind: &str, page: &[u8])
```

Answers with data of any kind.

`kind` is the content type, such as `"application/json"` or `"image/png"`. `page` is the data.

#### `Request::not_found`

```rust,ignore
fn not_found(self)
```

Answers with the error 404, for a page that does not exist.

### `escape_html`

```rust,ignore
use porpoise::net::escape_html;

fn escape_html(words: &str) -> String
```

Escapes the HTML characters `&`, `<`, `>` and `"` in a text.

Use it for all text that a visitor typed, or the visitor can put HTML into your page. In an attribute, put double quotes around the value, because `'` is not escaped.

Made from [`crates/porpoise/src/net/mod.rs`](../../crates/porpoise/src/net/mod.rs).
