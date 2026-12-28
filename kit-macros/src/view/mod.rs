//! `view!` and `view_file!`: a template becomes calls to `kit::view::Ui`, while the program is built.
mod blade;
mod classes;
mod code;
mod tags;

use proc_macro::{Span, TokenStream, TokenTree};

/// What went wrong, and where in the program.
pub struct Problem {
    words: String,
    place: Span,
}
type Result<T> = std::result::Result<T, Problem>;

fn problem<T>(place: Span, words: impl Into<String>) -> Result<T> {
    Err(Problem { words: words.into(), place })
}

/// A part of a template. Both ways to write one end here.
enum Node {
    Element(Element),
    Words(Vec<Piece>),
    /// Conditions with what they show. The last one may have none, for `else`.
    If(Vec<(Option<TokenStream>, Vec<Node>)>),
    For {
        one: TokenStream,
        from: TokenStream,
        body: Vec<Node>,
    },
    Match {
        on: TokenStream,
        arms: Vec<(TokenStream, Vec<Node>)>,
    },
    Code(TokenStream),
}

struct Element {
    tag: String,
    place: Span,
    attributes: Vec<Attribute>,
    inside: Vec<Node>,
}

struct Attribute {
    name: String,
    place: Span,
    value: Value,
}

enum Value {
    Nothing,
    Words(String),
    Code(TokenStream),
}

enum Piece {
    Words(String),
    /// A value, and how to write it, such as `:02`.
    Value(TokenStream, String),
}

/// `view!(ui, <column>…</column>)`
pub fn inline(input: TokenStream) -> TokenStream {
    finish(first_word(input).and_then(|(ui, rest)| code::write(&ui, &tags::read(rest)?)))
}

/// `view_file!(ui, "browse")` reads `views/browse.blade`.
pub fn file(input: TokenStream) -> TokenStream {
    finish(first_word(input).and_then(|(ui, rest)| {
        let Some(TokenTree::Literal(name)) = rest.into_iter().next() else {
            return problem(Span::call_site(), "after `ui` comes the name of a file in `views`, such as \"browse\"");
        };
        let shown = format!("views/{}.blade", unquote(&name.to_string()).unwrap_or_default());
        let path = format!("{}/{shown}", std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
        let Ok(text) = std::fs::read_to_string(&path) else {
            return problem(name.span(), format!("there is no file {shown}"));
        };
        let mut code = code::write(&ui, &blade::read(&text, &shown, name.span())?)?;
        // So that a change in the file builds the program again.
        code.extend(parse(&format!("const _: &str = include_str!({path:?});"), name.span())?);
        Ok(code)
    }))
}

fn finish(code: Result<TokenStream>) -> TokenStream {
    let code = code.unwrap_or_else(|problem| {
        let error: TokenStream = format!("::core::compile_error!({:?});", problem.words).parse().unwrap();
        error.into_iter().map(|token| at(token, problem.place)).collect()
    });
    [TokenTree::Group(proc_macro::Group::new(proc_macro::Delimiter::Brace, code))].into_iter().collect()
}

fn at(mut token: TokenTree, place: Span) -> TokenTree {
    if let TokenTree::Group(group) = &token {
        let inside = group.stream().into_iter().map(|token| at(token, place)).collect();
        token = TokenTree::Group(proc_macro::Group::new(group.delimiter(), inside));
    }
    token.set_span(place);
    token
}

/// Rust code from words. A mistake in it is shown at `place`.
fn parse(words: &str, place: Span) -> Result<TokenStream> {
    match words.parse::<TokenStream>() {
        Ok(code) => Ok(code.into_iter().map(|token| at(token, place)).collect()),
        Err(why) => problem(place, format!("`{words}` is not Rust: {why}")),
    }
}

fn first_word(input: TokenStream) -> Result<(TokenTree, TokenStream)> {
    let mut rest = input.into_iter();
    match (rest.next(), rest.next()) {
        (Some(ui @ TokenTree::Ident(_)), Some(TokenTree::Punct(comma))) if comma.as_char() == ',' => {
            Ok((ui, rest.collect()))
        }
        _ => problem(Span::call_site(), "start with `ui` and a comma: view!(ui, <column>…</column>)"),
    }
}

/// The words of a literal such as "a\n", or nothing when it is a number.
fn unquote(literal: &str) -> Option<String> {
    let inside = literal.strip_prefix('"')?.strip_suffix('"')?;
    Some(inside.replace("\\n", "\n").replace("\\\"", "\"").replace("\\\\", "\\"))
}

/// Cuts `Score {self.score:03}` into words and values. `open` and `close` are `{` and `}`, or `{{` and `}}`.
fn pieces(words: &str, open: &str, close: &str, place: Span) -> Result<Vec<Piece>> {
    let mut found = Vec::new();
    let mut rest = words;
    while let Some(start) = rest.find(open) {
        let Some(length) = rest[start..].find(close) else {
            return problem(place, format!("`{open}` without `{close}` in \"{words}\""));
        };
        found.push(Piece::Words(rest[..start].into()));
        let (value, how) = value_and_how(rest[start + open.len()..start + length].trim());
        found.push(Piece::Value(parse(value, place)?, how.into()));
        rest = &rest[start + length + close.len()..];
    }
    found.push(Piece::Words(rest.into()));
    Ok(found)
}

/// `time:02` is a value and how to write it, but `Slot::A` is only a value.
fn value_and_how(words: &str) -> (&str, &str) {
    match words.rfind(':') {
        Some(at) if !words[..at].ends_with(':') && !words[at..].contains([' ', ')', '"']) => words.split_at(at),
        _ => (words, ""),
    }
}
