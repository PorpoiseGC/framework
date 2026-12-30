//! Reads a template in a Rust file: tags, text in quotes, and `if`, `for` and `match` as in Rust.
use super::*;
use proc_macro::token_stream::IntoIter;
use std::iter::Peekable;

struct Reader {
    tokens: Peekable<IntoIter>,
    last: Span,
}

pub fn read(input: TokenStream) -> Result<Vec<Node>> {
    let mut reader = Reader { tokens: input.into_iter().peekable(), last: Span::call_site() };
    let nodes = reader.nodes()?;
    match reader.next() {
        None => Ok(nodes),
        Some(more) => problem(more.span(), "this closing tag has no opening tag"),
    }
}

impl Reader {
    fn next(&mut self) -> Option<TokenTree> {
        let token = self.tokens.next()?;
        self.last = token.span();
        Some(token)
    }
    fn is_next(&mut self, sign: char) -> bool {
        matches!(self.tokens.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == sign)
    }
    fn take(&mut self, sign: char) -> bool {
        self.is_next(sign) && self.next().is_some()
    }
    fn expect(&mut self, sign: char, why: &str) -> Result<()> {
        if self.take(sign) { Ok(()) } else { problem(self.last, format!("`{sign}` is missing here: {why}")) }
    }
    fn braces(&mut self) -> Option<TokenStream> {
        let is_next =
            matches!(self.tokens.peek(), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace);
        let TokenTree::Group(group) = is_next.then(|| self.next()).flatten()? else { return None };
        Some(group.stream())
    }

    /// Reads a name with dashes, such as `list-row`.
    fn name(&mut self) -> Result<String> {
        let mut name = String::new();
        loop {
            match self.tokens.peek() {
                Some(TokenTree::Ident(word)) => name.push_str(&word.to_string()),
                _ => return problem(self.last, "a name is missing here"),
            }
            self.next();
            if !self.take('-') {
                return Ok(name);
            }
            name.push('-');
        }
    }

    /// Reads up to a closing tag or the end.
    fn nodes(&mut self) -> Result<Vec<Node>> {
        let mut nodes = Vec::new();
        while let Some(token) = self.tokens.peek() {
            if token.to_string() == "<" && self.is_closing() {
                break;
            }
            nodes.push(self.node()?);
        }
        Ok(nodes)
    }
    fn is_closing(&mut self) -> bool {
        let mut ahead = self.tokens.clone();
        ahead.next();
        matches!(ahead.next(), Some(TokenTree::Punct(punct)) if punct.as_char() == '/')
    }

    fn node(&mut self) -> Result<Node> {
        let Some(token) = self.next() else {
            return problem(self.last, "the template ends too early. A tag or text was expected");
        };
        match &token {
            TokenTree::Punct(punct) if punct.as_char() == '<' => self.element().map(Node::Element),
            TokenTree::Literal(literal) => match unquote(&literal.to_string()) {
                Some(words) => Ok(Node::Words(pieces(&words, "{", "}", |_| literal.span().into())?)),
                None => problem(literal.span(), "put numbers in quotes, such as \"3\""),
            },
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Ok(Node::Code(group.stream())),
            TokenTree::Ident(word) => match word.to_string().as_str() {
                "if" => self.choice(),
                "for" => self.repeat(),
                "match" => self.cases(),
                other => problem(word.span(), format!("put text in quotes: \"{other} …\"")),
            },
            other => problem(other.span(), "expected a tag, text in quotes, `if`, `for`, `match` or { code }"),
        }
    }

    fn element(&mut self) -> Result<Element> {
        let tag = self.name()?;
        let place = Place::from(self.last);
        let mut attributes = Vec::new();
        while !self.is_next('>') && !self.is_next('/') {
            attributes.push(self.attribute(&tag)?);
        }
        if self.take('/') {
            self.expect('>', "an element without content ends with `/>`")?;
            return Ok(Element { tag, place, attributes, inside: Vec::new() });
        }
        self.expect('>', "the end of the tag")?;
        let inside = self.nodes()?;
        if self.tokens.peek().is_none() {
            return problem(place, format!("<{tag}> is never closed"));
        }
        self.next();
        self.next();
        let closed = self.name()?;
        if closed != tag {
            return problem(self.last, format!("</{closed}> cannot close <{tag}>"));
        }
        self.expect('>', "the end of the tag")?;
        Ok(Element { tag, place, attributes, inside })
    }

    fn attribute(&mut self, tag: &str) -> Result<Attribute> {
        let event = if self.take('@') { "@" } else { "" };
        if self.tokens.peek().is_none() {
            return problem(self.last, format!("the tag <{tag}> is missing its `>`"));
        }
        let name = format!("{event}{}", self.name()?);
        let place = Place::from(self.last);
        if name == "@class" {
            let Some(TokenTree::Group(list)) = self.next() else {
                return problem(place, "write it as @class([\"text-gold\" => is_chosen])");
            };
            return Ok(Attribute { name, place, value: Value::Code(list.stream()) });
        }
        if !self.take('=') {
            return Ok(Attribute { name, place, value: Value::Nothing });
        }
        if let Some(code) = self.braces() {
            return Ok(Attribute { name, place, value: Value::Code(code) });
        }
        match self.next() {
            Some(TokenTree::Literal(words)) if unquote(&words.to_string()).is_some() => {
                let value = Value::Words(unquote(&words.to_string()).unwrap_or_default());
                Ok(Attribute { name, place: words.span().into(), value })
            }
            _ => problem(place, format!("write the value of `{name}` as \"text\" or {{ code }}")),
        }
    }

    /// Takes everything up to the braces, such as the condition of an `if`.
    fn until_braces(&mut self) -> Result<TokenStream> {
        let mut code = Vec::new();
        loop {
            match self.tokens.peek() {
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                    return Ok(code.into_iter().collect());
                }
                Some(_) => code.extend(self.next()),
                None => return problem(self.last, "{ … } is missing after this"),
            }
        }
    }
    fn block(&mut self) -> Result<Vec<Node>> {
        match self.braces() {
            Some(inside) => read(inside),
            None => problem(self.last, "{ … } is missing after this"),
        }
    }

    fn choice(&mut self) -> Result<Node> {
        let mut arms = vec![(Some(self.until_braces()?), self.block()?)];
        while matches!(self.tokens.peek(), Some(TokenTree::Ident(word)) if word.to_string() == "else") {
            self.next();
            let again = matches!(self.tokens.peek(), Some(TokenTree::Ident(word)) if word.to_string() == "if");
            if !again {
                arms.push((None, self.block()?));
                break;
            }
            self.next();
            arms.push((Some(self.until_braces()?), self.block()?));
        }
        Ok(Node::If(arms))
    }

    fn repeat(&mut self) -> Result<Node> {
        let mut one = Vec::new();
        loop {
            match self.next() {
                Some(TokenTree::Ident(word)) if word.to_string() == "in" => break,
                Some(token) => one.push(token),
                None => return problem(self.last, "write the loop as: for file in &files { … }"),
            }
        }
        Ok(Node::For { one: one.into_iter().collect(), from: self.until_braces()?, body: self.block()?, empty: None })
    }

    fn cases(&mut self) -> Result<Node> {
        let on = self.until_braces()?;
        let inside = self.braces().unwrap_or_default();
        let mut cases = Reader { tokens: inside.into_iter().peekable(), last: self.last };
        let mut arms = Vec::new();
        while cases.tokens.peek().is_some() {
            let mut case = Vec::new();
            while !cases.take('=') {
                match cases.next() {
                    Some(token) => case.push(token),
                    None => return problem(cases.last, "`=>` is missing after this"),
                }
            }
            cases.expect('>', "write a case as `Some(file) => { … }`")?;
            let body = match cases.braces() {
                Some(inside) => read(inside)?,
                None => vec![cases.node()?],
            };
            cases.take(',');
            arms.push((case.into_iter().collect(), body));
        }
        Ok(Node::Match { on, arms })
    }
}
