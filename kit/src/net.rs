//! The network, through the broadband adapter: fetch a page, or be one.
use crate::{files::Reading, sys};
use alloc::{format, string::String, vec::Vec};

/// Starts fetching an address that begins with `http://` and a number, such as `http://192.168.1.10/news.txt`. Names such as `example.com` do not work yet. Take the answer as with a file.
pub fn fetch(address: &str) -> Reading {
    Reading::of(sys::fetch_start(address))
}

/// A small web server. Look at `visit` in every update.
pub struct Site {
    port: u16,
}
/// Somebody asks for a page.
pub struct Visit {
    pub path: String,
    pub body: String,
    id: i32,
}
impl Site {
    pub fn open(port: u16) -> Site {
        sys::site_open(port);
        Site { port }
    }
    /// Where a browser finds it, once there is a network. Before that it says why not.
    pub fn address(&self) -> Result<String, &'static str> {
        match sys::site_state() {
            1 => {
                let ip = sys::site_address();
                Ok(if self.port == 80 { format!("http://{ip}/") } else { format!("http://{ip}:{}/", self.port) })
            }
            0 => Err("Looking for a network"),
            _ => Err("No network. Is a broadband adapter in, and the cable?"),
        }
    }
    pub fn visit(&mut self) -> Option<Visit> {
        let (id, asked) = sys::site_visit()?;
        let (head, body) = asked.split_once("\r\n\r\n").unwrap_or((&asked, ""));
        Some(Visit { path: head.split_whitespace().nth(1).unwrap_or("/").into(), body: body.into(), id })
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
        sys::site_answer(self.id, &all);
    }
}
