//! Reads what a form sends, such as `message=Hello+there%21&color=red`.
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Returns the value of a field, or `None` if the form has no such field.
pub(super) fn field(form: &str, wanted: &str) -> Option<String> {
    form.split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == wanted)
        .map(|(_, value)| decode(value))
}

/// Decodes a value. Browsers send a space as `+`, and other special characters as `%` with two hexadecimal digits for each byte.
fn decode(text: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let [first, after @ ..] = rest {
        rest = after;
        match first {
            b'+' => bytes.push(b' '),
            b'%' => match two_digits(rest) {
                Some(byte) => {
                    bytes.push(byte);
                    rest = &rest[2..];
                }
                None => bytes.push(b'%'),
            },
            other => bytes.push(*other),
        }
    }
    String::from_utf8_lossy(&bytes).to_string()
}

/// Returns a byte from two hexadecimal digits, such as `3F`.
fn two_digits(text: &[u8]) -> Option<u8> {
    let high = (*text.first()? as char).to_digit(16)?;
    let low = (*text.get(1)? as char).to_digit(16)?;
    Some((high * 16 + low) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    it!("finds a field by its name", {
        expect(field("a=1&b=2", "b")).to_be(Some("2".to_string()));
        expect(field("a=1", "b")).to_be(None);
    });
    it!("reads letters that a browser wrote as numbers", {
        expect(field("a=caf%C3%A9+noir", "a")).to_be(Some("café noir".to_string()));
        expect(field("a=100%", "a")).to_be(Some("100%".to_string()));
        expect(field("a=%zz%4", "a")).to_be(Some("%zz%4".to_string()));
    });
}
