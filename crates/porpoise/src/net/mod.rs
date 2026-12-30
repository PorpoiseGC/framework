//! The network, through the broadband adapter: fetch a page, or be one.

mod form;

use crate::{
    files::Pending,
    sys::{self, Network},
};
use alloc::{format, string::String, vec::Vec};

/// Starts fetching an address that begins with `http://` and a number, such as `http://192.168.1.10/news.txt`. Names such as `example.com` do not work yet. Take the answer as with a file.
pub fn fetch(address: &str) -> Pending {
    Pending::new(sys::fetch_start(address), |bytes| bytes)
}

/// A small web server. Look at `next_request` in every update.
pub struct WebServer {
    port: u16,
}

/// Somebody asks for a page.
pub struct Request {
    /// Such as `/lamp`, without what comes after a question mark.
    pub path: String,
    /// What a form sent, or the words after the question mark. `field` reads it.
    pub body: String,
}

impl WebServer {
    /// Starts to listen on a port. With 80 the address needs no number at its end.
    pub fn open(port: u16) -> WebServer {
        sys::server_open(port);
        WebServer { port }
    }
    /// Where a browser finds it, once there is a network. Before that it says why not.
    pub fn address(&self) -> Result<String, &'static str> {
        match sys::server_state() {
            Network::Looking => Err("Looking for a network"),
            Network::Missing => Err("No network. Is a broadband adapter in, and the cable?"),
            Network::Ready if self.port == 80 => Ok(format!("http://{}/", sys::server_address())),
            Network::Ready => Ok(format!("http://{}:{}/", sys::server_address(), self.port)),
        }
    }
    /// The next visitor who waits for an answer, or nothing.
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
    /// What was filled in on a form: `request.field("color")` for `<input name="color">`. Nothing when there is no such field.
    pub fn field(&self, name: &str) -> Option<String> {
        form::field(&self.body, name)
    }
    /// Sends a page of text with HTML in it.
    pub fn send_html(self, page: &str) {
        self.respond("text/html", page.as_bytes())
    }
    /// Sends the browser to another page: after a form, `request.redirect("/")` shows the first page again.
    pub fn redirect(self, path: &str) {
        self.send(&format!("303 See Other\r\nLocation: {path}"), "text/plain", b"")
    }
    /// Sends a page: `request.respond("text/html", page.as_bytes())`.
    pub fn respond(self, kind: &str, page: &[u8]) {
        self.send("200 OK", kind, page)
    }
    /// Says that there is no such page.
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

/// Words that somebody typed, made safe to put in a page: a `<` in them shows as `<`.
pub fn escape_html(words: &str) -> String {
    words.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    it!("escapes words for a page", {
        expect(escape_html("<b title=\"x\">Tom & Ann</b>").as_str())
            .to_be("&lt;b title=&quot;x&quot;&gt;Tom &amp; Ann&lt;/b&gt;");
        expect(escape_html("&lt;").as_str()).to_be("&amp;lt;");
        expect(escape_html("plain words").as_str()).to_be("plain words");
    });
}
