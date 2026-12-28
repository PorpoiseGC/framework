//! The network, through the broadband adapter: fetch a page, or be one.

use crate::{
    files::Reading,
    sys::{self, Network},
};
use alloc::{format, string::String, vec::Vec};

/// Starts fetching an address that begins with `http://` and a number, such as `http://192.168.1.10/news.txt`. Names such as `example.com` do not work yet. Take the answer as with a file.
pub fn fetch(address: &str) -> Reading {
    Reading::new(sys::fetch_start(address), |bytes| bytes)
}

/// A small web server. Look at `visit` in every update.
pub struct Site {
    port: u16,
}

/// Somebody asks for a page.
pub struct Visit {
    pub path: String,
    pub body: String,
}

impl Site {
    pub fn open(port: u16) -> Site {
        sys::site_open(port);
        Site { port }
    }
    /// Where a browser finds it, once there is a network. Before that it says why not.
    pub fn address(&self) -> Result<String, &'static str> {
        match sys::site_state() {
            Network::Looking => Err("Looking for a network"),
            Network::Missing => Err("No network. Is a broadband adapter in, and the cable?"),
            Network::Ready if self.port == 80 => Ok(format!("http://{}/", sys::site_address())),
            Network::Ready => Ok(format!("http://{}:{}/", sys::site_address(), self.port)),
        }
    }
    pub fn visit(&mut self) -> Option<Visit> {
        let asked = sys::site_visit()?;
        let (head, body) = asked.split_once("\r\n\r\n").unwrap_or((&asked, ""));
        let path = head.split_whitespace().nth(1).unwrap_or("/"); // the first line is "GET /page HTTP/1.1"
        Some(Visit { path: path.into(), body: body.into() })
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        sys::site_close();
    }
}

impl Visit {
    /// Sends a page: `visit.answer("text/html", page.as_bytes())`.
    pub fn answer(self, kind: &str, page: &[u8]) {
        self.send("200 OK", kind, page)
    }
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
        sys::site_answer(&all);
    }
}
