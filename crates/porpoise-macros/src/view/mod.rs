//! `view!` and `view_file!`: a template becomes calls to `porpoise::view::Ui`, while the program is built.
mod blade;
mod classes;
mod code;
mod element;
mod shown;
mod tags;

use proc_macro::{Delimiter, Group, Span, TokenStream, TokenTree};
use std::path::Path;

/// Where something stands in the program. For a template in a file of its own also the line there, counted from 1.
#[derive(Clone, Copy)]
struct Place {
    span: Span,
    line: usize,
}

impl From<Span> for Place {
    fn from(span: Span) -> Place {
        Place { span, line: 0 }
    }
}

/// What went wrong, and where.
pub struct Problem {
    words: String,
    place: Place,
}
type Result<T> = std::result::Result<T, Problem>;

fn problem<T>(place: impl Into<Place>, words: impl Into<String>) -> Result<T> {
    Err(Problem { words: words.into(), place: place.into() })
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
        /// What is there instead when there is nothing to go through.
        empty: Option<Vec<Node>>,
    },
    Match {
        on: TokenStream,
        arms: Vec<(TokenStream, Vec<Node>)>,
    },
    Code(TokenStream),
}

struct Element {
    tag: String,
    place: Place,
    attributes: Vec<Attribute>,
    inside: Vec<Node>,
}

struct Attribute {
    name: String,
    place: Place,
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
    block(first_word(input).and_then(|(ui, rest)| code::write(&ui, &tags::read(rest)?)).unwrap_or_else(error))
}

/// `view_file!(ui, "browse")` reads `views/browse.blade`.
pub fn file(input: TokenStream) -> TokenStream {
    block(first_word(input).and_then(|(ui, rest)| from_file(&ui, rest)).unwrap_or_else(error))
}

fn from_file(ui: &TokenTree, rest: TokenStream) -> Result<TokenStream> {
    let Some(TokenTree::Literal(name)) = rest.into_iter().next() else {
        return problem(Span::call_site(), "after `ui` comes the name of a file in `views`, such as \"browse\"");
    };
    let shown = format!("views/{}.blade", unquote(&name.to_string()).unwrap_or_default());
    let path = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join(&shown);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return problem(name.span(), format!("there is no file {shown}"));
    };
    let code = blade::read(&text, name.span()).and_then(|nodes| code::write(ui, &nodes)).unwrap_or_else(error);
    // Nobody wrote this code by hand, so its style is no reason for a warning.
    let mut quiet = parse("#[allow(clippy::all, unused_parens, unused_braces)]", name.span())?;
    quiet.extend(block(code));
    quiet.extend(parse(";", name.span())?);
    let written = shown::write(&path, &shown, block(quiet)).or_else(|why| problem(name.span(), why))?;
    // The first line is there so that a change in the file builds the program again.
    parse(
        &format!("const _: &str = ::core::include_str!({path:?}); let () = ::core::include!({written:?});"),
        name.span(),
    )
}

fn error(problem: Problem) -> TokenStream {
    parse(&format!("::core::compile_error!({:?});", problem.words), problem.place).unwrap_or_default()
}

fn block(code: TokenStream) -> TokenStream {
    TokenTree::Group(Group::new(Delimiter::Brace, code)).into()
}

fn at(mut token: TokenTree, place: Span) -> TokenTree {
    if let TokenTree::Group(group) = &token {
        let inside = group.stream().into_iter().map(|token| at(token, place)).collect();
        token = TokenTree::Group(Group::new(group.delimiter(), inside));
    }
    token.set_span(place);
    token
}

/// Rust code from words. The compiler shows a mistake in it at `place`.
fn parse(words: &str, place: impl Into<Place>) -> Result<TokenStream> {
    let place = place.into();
    match words.parse::<TokenStream>() {
        Ok(code) => Ok(shown::mark(place).into_iter().chain(code).map(|token| at(token, place.span)).collect()),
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

/// Cuts `Score {self.score:03}` into words and values. `open` and `close` are `{` and `}`, or `{{` and `}}`. `place` tells where the byte with this number is.
fn pieces(words: &str, open: &str, close: &str, place: impl Fn(usize) -> Place) -> Result<Vec<Piece>> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(start) = words[at..].find(open).map(|start| at + start) {
        let Some(end) = words[start..].find(close).map(|length| start + length) else {
            return problem(place(start), format!("`{open}` without `{close}`"));
        };
        found.push(Piece::Words(words[at..start].into()));
        let (value, how) = value_and_how(words[start + open.len()..end].trim());
        if value.is_empty() {
            return problem(place(start), format!("there is nothing between `{open}` and `{close}`"));
        }
        found.push(Piece::Value(parse(value, place(start))?, how.into()));
        at = end + close.len();
    }
    found.push(Piece::Words(words[at..].into()));
    Ok(found)
}

/// `time:02` is a value and how to write it, but `Slot::A` is only a value.
fn value_and_how(words: &str) -> (&str, &str) {
    match words.rfind(':') {
        Some(at) if !words[..at].ends_with(':') && !words[at..].contains([' ', ')', '"']) => words.split_at(at),
        _ => (words, ""),
    }
}
