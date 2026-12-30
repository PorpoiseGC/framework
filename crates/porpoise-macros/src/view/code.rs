//! Writes the calls to `porpoise::view::Ui`.
use super::*;

pub(super) struct Writer<'a> {
    pub(super) ui: &'a TokenTree,
    pub(super) code: TokenStream,
    /// Actions that wait until the whole view is built, because a loop around them may still borrow the scene.
    later: Vec<Later>,
}

/// A call such as `self.choose(number)`. Its arguments are taken at once, and the call runs at the end.
struct Later {
    line: Option<TokenTree>,
    call: TokenStream,
    values: usize,
}

pub fn write(ui: &TokenTree, nodes: &[Node]) -> Result<TokenStream> {
    let mut writer = Writer { ui, code: TokenStream::new(), later: Vec::new() };
    writer.nodes(nodes)?;
    let mut code = parse("#[allow(unused_imports)] use ::porpoise::view::class::*;", Span::call_site())?;
    for number in 0..writer.later.len() {
        code.extend(parse(&format!("let mut later_{number} = ::core::option::Option::None;"), Span::mixed_site())?);
    }
    code.extend(writer.code);
    for (number, later) in writer.later.into_iter().enumerate() {
        code.extend(later.line);
        let names: String = (0..later.values).map(|value| format!("value_{value}, ")).collect();
        let place = Span::mixed_site();
        code.extend(parse(&format!("if let ::core::option::Option::Some(({names})) = later_{number}"), place)?);
        let mut call = later.call;
        call.extend([round(parse(&names, place)?)]);
        call.extend(parse(";", place)?);
        code.extend(block(call));
    }
    Ok(code)
}

pub(super) fn round(code: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(Delimiter::Parenthesis, code))
}

impl Writer<'_> {
    /// Writes `ui.name(arguments);`.
    pub(super) fn call(&mut self, name: &str, arguments: TokenStream) -> Result<()> {
        self.code.extend([self.ui.clone()]);
        self.code.extend(parse(&format!(".{name}"), Span::mixed_site())?);
        self.code.extend([round(arguments)]);
        self.code.extend(parse(";", Span::mixed_site())?);
        Ok(())
    }

    pub(super) fn nodes(&mut self, nodes: &[Node]) -> Result<()> {
        nodes.iter().try_for_each(|node| self.node(node))
    }
    /// Writes the code for these nodes in braces.
    pub(super) fn block(&mut self, nodes: &[Node]) -> Result<TokenStream> {
        let outside = std::mem::take(&mut self.code);
        self.nodes(nodes)?;
        Ok(block(std::mem::replace(&mut self.code, outside)))
    }

    fn node(&mut self, node: &Node) -> Result<()> {
        let place = Span::mixed_site();
        match node {
            Node::Element(element) => self.element(element)?,
            Node::Words(words) => self.words("&[]", words, place.into())?,
            Node::Code(code) => {
                self.code.extend(code.clone());
                self.code.extend(parse(";", place)?);
            }
            Node::If(arms) => {
                for (number, (condition, body)) in arms.iter().enumerate() {
                    self.code.extend(parse(if number > 0 { "else" } else { "" }, place)?);
                    if let Some(condition) = condition {
                        self.code.extend(parse("if", place)?);
                        self.code.extend(condition.clone());
                    }
                    let body = self.block(body)?;
                    self.code.extend(body);
                }
            }
            Node::For { one, from, body, empty } => {
                if empty.is_some() {
                    self.code.extend(parse("let mut is_empty = true;", place)?);
                }
                self.code.extend(parse("for", place)?);
                self.code.extend(one.clone());
                self.code.extend(parse("in", place)?);
                self.code.extend(from.clone());
                let mut inside = parse(if empty.is_some() { "is_empty = false;" } else { "" }, place)?;
                inside.extend(self.block(body)?);
                self.code.extend(block(inside));
                if let Some(empty) = empty {
                    self.code.extend(parse("if is_empty", place)?);
                    let empty = self.block(empty)?;
                    self.code.extend(empty);
                }
            }
            Node::Match { on, arms } => {
                let mut cases = TokenStream::new();
                for (case, body) in arms {
                    cases.extend(case.clone());
                    cases.extend(parse("=>", place)?);
                    cases.extend(self.block(body)?);
                }
                self.code.extend(parse("match", place)?);
                self.code.extend(on.clone());
                self.code.extend(block(cases));
            }
        }
        Ok(())
    }

    pub(super) fn words(&mut self, classes: &str, words: &[Piece], place: Place) -> Result<()> {
        let mut arguments = parse(&format!("{classes}, ::core::format_args!"), place)?;
        let mut format = String::new();
        let mut values = TokenStream::new();
        for piece in words {
            match piece {
                Piece::Words(words) => format.push_str(&words.replace('{', "{{").replace('}', "}}")),
                Piece::Value(value, how) => {
                    format.push_str(&format!("{{{how}}}"));
                    values.extend(parse(",", place)?);
                    values.extend(value.clone());
                }
            }
        }
        let mut inside = parse(&format!("{format:?}"), place)?;
        inside.extend(values);
        arguments.extend([round(inside)]);
        self.call("words", arguments)
    }

    /// Writes an action. A single call on the scene waits until the end, and any other code runs at once.
    pub(super) fn action(&mut self, action: TokenStream) -> Result<TokenStream> {
        let (line, mut tokens) = shown::unmark(action.clone());
        let is_on_scene = tokens.first().is_some_and(|first| first.to_string() == "self");
        let is_path = tokens.iter().rev().skip(1).all(|token| match token {
            TokenTree::Ident(_) => true,
            TokenTree::Punct(punct) => punct.as_char() == '.',
            _ => false,
        });
        match tokens.pop() {
            Some(TokenTree::Group(values)) if is_on_scene && is_path => {
                let place = Span::mixed_site();
                let values = split(values.stream());
                let number = self.later.len();
                self.later.push(Later { line: line.clone(), call: tokens.into_iter().collect(), values: values.len() });
                let mut list = TokenStream::new();
                for value in values {
                    list.extend(value);
                    list.extend(parse(",", place)?);
                }
                let mut code: TokenStream = line.into_iter().collect();
                code.extend(parse(&format!("later_{number} = ::core::option::Option::Some"), place)?);
                code.extend([round([round(list)].into_iter().collect())]);
                code.extend(parse(";", place)?);
                Ok(code)
            }
            _ => Ok(action),
        }
    }
}

/// Splits a list at its commas.
pub(super) fn split(list: TokenStream) -> Vec<TokenStream> {
    let mut parts = vec![TokenStream::new()];
    for token in list {
        match &token {
            TokenTree::Punct(punct) if punct.as_char() == ',' => parts.push(TokenStream::new()),
            _ => parts.last_mut().unwrap().extend([token]),
        }
    }
    parts.retain(|part| !part.is_empty());
    parts
}
