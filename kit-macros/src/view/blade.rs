//! Reads a template from a file of its own, in the way of Blade: `{{ value }}`, `@if (…)`, `@foreach (files as file)`, `:src="LAMP"`, `@press="self.play()"`. What is between the quotes is Rust.
use super::*;

struct Reader<'a> {
    text: &'a str,
    at: usize,
    file: &'a str,
    place: Span,
}

pub fn read(text: &str, file: &str, place: Span) -> Result<Vec<Node>> {
    let mut reader = Reader { text, at: 0, file, place };
    let nodes = reader.nodes()?;
    if reader.rest().is_empty() { Ok(nodes) } else { reader.wrong("nothing was opened that this could close") }
}

const ENDS: [&str; 8] = ["</", "@else", "@endif", "@endforeach", "@case", "@endmatch", "@elseif", "@endforelse"];

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }
    fn line(&self) -> usize {
        self.text[..self.at].lines().count().max(1)
    }
    fn wrong<T>(&self, words: impl std::fmt::Display) -> Result<T> {
        problem(self.place, format!("{}:{}: {words}", self.file, self.line()))
    }
    fn skip_space(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start().len();
        while self.rest().starts_with("{{--") {
            self.at += self.rest().find("--}}").map_or(self.rest().len(), |end| end + 4);
            self.at += self.rest().len() - self.rest().trim_start().len();
        }
    }
    fn take(&mut self, words: &str) -> bool {
        let is_next = self.rest().starts_with(words);
        self.at += if is_next { words.len() } else { 0 };
        is_next
    }
    fn name(&mut self) -> String {
        let rest = self.rest();
        let end = rest.find(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').unwrap_or(rest.len());
        self.at += end;
        rest[..end].into()
    }
    fn code(&self, words: &str) -> Result<TokenStream> {
        parse(words, self.place).map_err(|why| Problem {
            words: format!("{}:{}: {}", self.file, self.line(), why.words),
            place: self.place,
        })
    }

    /// What is between ( and the ) that belongs to it.
    fn round(&mut self) -> Result<&'a str> {
        self.skip_space();
        if !self.take("(") {
            return self.wrong("`(` is missing here");
        }
        let (rest, mut depth) = (self.rest(), 1);
        for (at, letter) in rest.char_indices() {
            depth += (letter == '(') as i32 - (letter == ')') as i32;
            if depth == 0 {
                self.at += at + 1;
                return Ok(&rest[..at]);
            }
        }
        self.wrong("`)` is missing")
    }

    fn nodes(&mut self) -> Result<Vec<Node>> {
        let mut nodes = Vec::new();
        loop {
            self.skip_space();
            let rest = self.rest();
            if rest.is_empty() || ENDS.iter().any(|end| rest.starts_with(end)) {
                return Ok(nodes);
            }
            nodes.push(if self.take("<") {
                Node::Element(self.element()?)
            } else if self.take("@if") {
                self.choice()?
            } else if self.take("@foreach") {
                self.repeat()?
            } else if self.take("@match") {
                self.cases()?
            } else {
                self.words()?
            });
        }
    }

    fn words(&mut self) -> Result<Node> {
        let rest = self.rest();
        let end = rest.find(['<', '@']).unwrap_or(rest.len());
        let words = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
        let pieces = pieces(&words, "{{", "}}", self.place).or_else(|why| self.wrong(why.words))?;
        self.at += end.max(1);
        Ok(Node::Words(pieces))
    }

    fn element(&mut self) -> Result<Element> {
        let tag = self.name();
        let mut attributes = Vec::new();
        loop {
            self.skip_space();
            if self.take("/>") {
                return Ok(Element { tag, place: self.place, attributes, inside: Vec::new() });
            }
            if self.take(">") {
                break;
            }
            if self.rest().is_empty() {
                return self.wrong(format!("the tag <{tag}> has no end"));
            }
            attributes.push(self.attribute()?);
        }
        let opened = self.line();
        let inside = self.nodes()?;
        if !self.take(&format!("</{tag}>")) {
            return self.wrong(format!("</{tag}> is missing here, for the <{tag}> of line {opened}"));
        }
        Ok(Element { tag, place: self.place, attributes, inside })
    }

    fn attribute(&mut self) -> Result<Attribute> {
        let place = self.place;
        let is_event = self.take("@");
        let is_code = is_event || self.take(":");
        let name = format!("{}{}", if is_event { "@" } else { "" }, self.name());
        if name == "@class" {
            let list = self.round()?;
            return Ok(Attribute { name, place, value: Value::Code(self.code(list)?) });
        }
        if name.trim_start_matches('@').is_empty() {
            return self.wrong("an attribute or the end of the tag is missing here");
        }
        if !self.take("=\"") {
            return Ok(Attribute { name, place, value: Value::Nothing });
        }
        let Some(end) = self.rest().find('"') else { return self.wrong("a quote is never closed") };
        let words = &self.rest()[..end];
        self.at += end + 1;
        let value = if is_code { Value::Code(self.code(words)?) } else { Value::Words(words.into()) };
        Ok(Attribute { name, place, value })
    }

    fn choice(&mut self) -> Result<Node> {
        let condition = self.round()?;
        let mut arms = vec![(Some(self.code(condition)?), self.nodes()?)];
        loop {
            if self.take("@elseif") {
                let condition = self.round()?;
                arms.push((Some(self.code(condition)?), self.nodes()?));
            } else if self.take("@else") {
                arms.push((None, self.nodes()?));
            } else if self.take("@endif") {
                return Ok(Node::If(arms));
            } else {
                return self.wrong("@endif is missing here");
            }
        }
    }

    fn repeat(&mut self) -> Result<Node> {
        let inside = self.round()?;
        let Some((from, one)) = inside.rsplit_once(" as ") else {
            return self.wrong("write it like this: @foreach (files as file)");
        };
        let (one, from) = (self.code(one)?, self.code(from)?);
        let body = self.nodes()?;
        if self.take("@endforeach") {
            Ok(Node::For { one, from, body })
        } else {
            self.wrong("@endforeach is missing here")
        }
    }

    fn cases(&mut self) -> Result<Node> {
        let on = self.round()?;
        let on = self.code(on)?;
        let mut arms = Vec::new();
        self.skip_space();
        while self.take("@case") {
            let case = self.round()?;
            arms.push((self.code(case)?, self.nodes()?));
        }
        if self.take("@endmatch") { Ok(Node::Match { on, arms }) } else { self.wrong("@endmatch is missing here") }
    }
}
