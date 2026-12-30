//! Load a page from the network, or serve one, through the broadband adapter.

mod form;

use crate::{
    files::Pending,
    sys::{self, Network},
};
use alloc::{format, string::String, vec::Vec};

/// Starts to load a page from the network. Take the result from the [`Pending`] in later updates.
///
/// `address` has an IP address, such as `http://192.168.1.10/news.txt`, and can have a port. Names such as `example.com` and `https` do not work.
///
/// # Errors
/// The result is `NoNetwork` if there is no network. It is `NotFound` if the other computer does not answer or does not have the page. For a wrong address and all other answers, it is `Failed`.
pub fn fetch(address: &str) -> Pending {
    Pending::new(sys::fetch_start(address), |bytes| bytes)
}

/// A web server on the console.
///
/// Keep it in a field of your scene, and call [`next_request`](WebServer::next_request) in every update. It stops when it is dropped.
///
/// # Examples
/// ```ignore
/// use porpoise::net::WebServer;
///
/// let mut server = WebServer::open(80);
/// if let Some(request) = server.next_request() {
///     request.send_html("<h1>Hello</h1>");
/// }
/// ```
pub struct WebServer {
    port: u16,
}

/// A request from a browser. Answer it with one of the methods within 5 seconds.
pub struct Request {
    /// The path of the page, such as `/lamp`, without the question mark and what follows it.
    pub path: String,
    /// The data of a form, or else the text after the question mark. Read it with [`field`](Request::field).
    pub body: String,
}

impl WebServer {
    /// Starts the server on a port, such as 80. For Dolphin, use the port that is `visitors` in your `Cargo.toml`.
    pub fn open(port: u16) -> WebServer {
        sys::server_open(port);
        WebServer { port }
    }
    /// Returns the address for a browser, such as `http://192.168.1.20/`. The port is in it, unless it is 80.
    ///
    /// # Errors
    /// Returns a sentence for the player while there is no network. It can go away, so ask again in every `draw`.
    pub fn address(&self) -> Result<String, &'static str> {
        match sys::server_state() {
            Network::Looking => Err("Looking for a network"),
            Network::Missing => Err("No network. Check the broadband adapter and its cable"),
            Network::Ready if self.port == 80 => Ok(format!("http://{}/", sys::server_address())),
            Network::Ready => Ok(format!("http://{}:{}/", sys::server_address(), self.port)),
        }
    }
    /// Returns the next request that waits for an answer, or `None` if there is none.
    pub fn next_request(&mut self) -> Option<Request> {
        let asked = sys::server_request()?;
        let (head, body) = asked.split_once("\r\n\r\n").unwrap_or((&asked, ""));
        let address = head.split_whitespace().nth(1).unwrap_or("/"); // the first line is "GET /page HTTP/1.1"
        let (path, question) = address.split_once('?').unwrap_or((address, ""));
        let body = if body.is_empty() { question } else { body };
        Some(Request { path: path.into(), body: body.into() })
    }
}

impl Drop for WebServer {
    fn drop(&mut self) {
        sys::server_close();
    }
}

impl Request {
    /// Returns the value of a form field, or `None` if there is no such field.
    ///
    /// `request.field("color")` reads `<input name="color">`. Before you show the value on a page, use [`escape_html`].
    pub fn field(&self, name: &str) -> Option<String> {
        form::field(&self.body, name)
    }
    /// Answers with an HTML page.
    pub fn send_html(self, page: &str) {
        self.respond("text/html", page.as_bytes())
    }
    /// Sends the browser to another page of the server.
    ///
    /// Use it after a form, such as `request.redirect("/")`. A reload then does not send the form again.
    pub fn redirect(self, path: &str) {
        self.send(&format!("303 See Other\r\nLocation: {path}"), "text/plain", b"")
    }
    /// Answers with data of any kind.
    ///
    /// `kind` is the content type, such as `"application/json"` or `"image/png"`. `page` is the data.
    pub fn respond(self, kind: &str, page: &[u8]) {
        self.send("200 OK", kind, page)
    }
    /// Answers with the error 404, for a page that does not exist.
    pub fn not_found(self) {
        self.send("404 Not Found", "text/plain", b"There is no such page")
    }
    fn send(self, how: &str, kind: &str, page: &[u8]) {
        let mut all: Vec<u8> = format!(
            "HTTP/1.1 {how}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            page.len()
        )
        .into_bytes();
        all.extend_from_slice(page);
        sys::server_respond(&all);
    }
}

/// Escapes the HTML characters `&`, `<`, `>` and `"` in a text.
///
/// Use it for all text that a visitor typed, or the visitor can put HTML into your page. In an attribute, put double quotes around the value, because `'` is not escaped.
pub fn escape_html(words: &str) -> String {
    words.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{files::FileError, testing::*};

    fn answer(address: &str) -> FileError {
        let mut page = fetch(address);
        core::iter::from_fn(|| Some(page.take())).flatten().next().unwrap().unwrap_err()
    }

    it!("says that there is no network, and not that there is no card", {
        without_network();
        with_page("http://192.168.1.10/news.txt", b"News");
        let error = answer("http://192.168.1.10/news.txt");
        expect(error).to_be(FileError::NoNetwork);
        expect(error.message()).to_be("There is no network");
    });
    it!("does not find a page that nobody has", {
        expect(answer("http://192.168.1.10/none.txt")).to_be(FileError::NotFound);
    });
    it!("escapes words for a page", {
        expect(escape_html("<b title=\"x\">Tom & Ann</b>").as_str())
            .to_be("&lt;b title=&quot;x&quot;&gt;Tom &amp; Ann&lt;/b&gt;");
        expect(escape_html("&lt;").as_str()).to_be("&amp;lt;");
        expect(escape_html("plain words").as_str()).to_be("plain words");
    });
}
