//! Reads a view file, with the syntax of Blade: `{{ value }}`, `@if (…)`, `@foreach (files as file)`, `:src="LAMP"`, `@press="self.play()"`. The code in the quotes is Rust.
use super::*;

struct Reader<'a> {
    text: &'a str,
    at: usize,
    span: Span,
}

pub fn read(text: &str, span: Span) -> Result<Vec<Node>> {
    let mut reader = Reader { text, at: 0, span };
    let nodes = reader.nodes()?;
    match reader.rest() {
        "" => Ok(nodes),
        rest => {
            let what = rest.split(['>', ' ', '\n', '(']).next().unwrap_or_default();
            reader.wrong(format!("`{what}` has nothing to close"))
        }
    }
}

const OPEN: [&str; 4] = ["if", "foreach", "forelse", "match"];
/// Words that belong to one of the words above. A longer one is before a shorter one that it starts with.
const LATER: [&str; 8] = ["elseif", "else", "endif", "endforeach", "empty", "endforelse", "case", "endmatch"];

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }
    fn place(&self) -> Place {
        self.place_of(self.at)
    }
    fn place_of(&self, at: usize) -> Place {
        Place { span: self.span, line: self.text[..at].matches('\n').count() + 1 }
    }
    fn wrong<T>(&self, words: impl Into<String>) -> Result<T> {
        problem(self.place(), words)
    }
    fn skip_space(&mut self) {
        loop {
            self.at += self.rest().len() - self.rest().trim_start().len();
            if !self.rest().starts_with("{{--") {
                return;
            }
            self.at += self.rest().find("--}}").map_or(self.rest().len(), |end| end + 4);
        }
    }
    fn take(&mut self, words: &str) -> bool {
        let is_next = self.rest().starts_with(words);
        self.at += if is_next { words.len() } else { 0 };
        is_next
    }
    /// Takes a word such as `@if`, but not `@iffy`.
    fn take_word(&mut self, word: &str) -> bool {
        let is_next = word_at(self.rest()) == Some(word);
        self.at += if is_next { word.len() + 1 } else { 0 };
        is_next
    }
    fn name(&mut self) -> String {
        let rest = self.rest();
        let end = rest.find(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').unwrap_or(rest.len());
        self.at += end;
        rest[..end].into()
    }

    /// Takes the code between ( and the ) that closes it.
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
        self.wrong("the `)` that closes this is missing")
    }
    fn round_code(&mut self) -> Result<TokenStream> {
        let place = self.place();
        parse(self.round()?, place)
    }

    /// Reads up to a closing tag, a word that belongs to an earlier one, or the end.
    fn nodes(&mut self) -> Result<Vec<Node>> {
        let mut nodes = Vec::new();
        loop {
            self.skip_space();
            let rest = self.rest();
            if rest.is_empty() || rest.starts_with("</") {
                return Ok(nodes);
            }
            nodes.push(match word_at(rest) {
                Some("if") => self.choice()?,
                Some("foreach") => self.repeat("foreach")?,
                Some("forelse") => self.repeat("forelse")?,
                Some("match") => self.cases()?,
                Some(word) if LATER.contains(&word) => return Ok(nodes),
                Some(word) => {
                    let known = OPEN.map(|word| format!("@{word}")).join(", ");
                    return self
                        .wrong(format!("there is no @{word}. There are {known}. To show the character @, write @@"));
                }
                None if is_tag(rest) => {
                    self.at += 1;
                    Node::Element(self.element()?)
                }
                None => self.words()?,
            });
        }
    }

    fn words(&mut self) -> Result<Node> {
        let start = self.at;
        let words = &self.rest()[..end_of_words(self.rest())];
        let mut pieces = pieces(words, "{{", "}}", |at| self.place_of(start + at))?;
        self.at += words.len();
        let last = pieces.len() - 1;
        for (number, piece) in pieces.iter_mut().enumerate() {
            if let Piece::Words(words) = piece {
                *words = one_line(words, number == 0, number == last).replace("@@", "@");
            }
        }
        Ok(Node::Words(pieces))
    }

    fn element(&mut self) -> Result<Element> {
        let place = self.place();
        let tag = self.name();
        let mut attributes = Vec::new();
        loop {
            self.skip_space();
            if self.take("/>") {
                return Ok(Element { tag, place, attributes, inside: Vec::new() });
            }
            if self.take(">") {
                break;
            }
            if self.rest().is_empty() || self.rest().starts_with('<') {
                return problem(place, format!("the tag <{tag}> is missing its `>`"));
            }
            attributes.push(self.attribute()?);
        }
        let inside = self.nodes()?;
        if !self.take(&format!("</{tag}>")) {
            return problem(place, format!("<{tag}> is never closed. {}", self.instead(&format!("</{tag}>"))));
        }
        Ok(Element { tag, place, attributes, inside })
    }

    fn attribute(&mut self) -> Result<Attribute> {
        let place = self.place();
        let is_event = self.take("@");
        let is_code = is_event || self.take(":");
        let name = format!("{}{}", if is_event { "@" } else { "" }, self.name());
        if name == "@class" {
            let list = double_quotes(self.round()?);
            return Ok(Attribute { name, place, value: Value::Code(parse(&list, place)?) });
        }
        if name.trim_start_matches('@').is_empty() {
            return self.wrong("an attribute or the end of the tag is missing here");
        }
        if !self.take("=") {
            return Ok(Attribute { name, place, value: Value::Nothing });
        }
        let Some(quote) = self.rest().chars().next().filter(|sign| ['"', '\''].contains(sign)) else {
            return self.wrong(format!("write the value of `{name}` in quotes: {name}=\"…\""));
        };
        self.at += 1;
        let Some(end) = self.rest().find(quote) else { return problem(place, "this quote is never closed") };
        let words = &self.rest()[..end];
        self.at += end + 1;
        let code = if quote == '"' { double_quotes(words) } else { words.into() };
        let value = if is_code { Value::Code(parse(&code, place)?) } else { Value::Words(words.into()) };
        Ok(Attribute { name, place, value })
    }

    /// Takes the word that ends something. `opened` is where that started.
    fn end(&mut self, word: &str, opened: Place) -> Result<()> {
        if self.take_word(word) {
            return Ok(());
        }
        problem(opened, format!("this has no @{word}. {}", self.instead(&format!("@{word}"))))
    }
    /// Says what the file has in the place where the end of something should be.
    fn instead(&self, end: &str) -> String {
        match self.rest().split_inclusive(['>', ' ', '\n']).next() {
            Some(found) => format!("Line {} has {}. Expected {end}", self.place().line, found.trim()),
            None => format!("The file ends without {end}"),
        }
    }

    fn choice(&mut self) -> Result<Node> {
        let opened = self.place();
        self.take_word("if");
        let mut arms = vec![(Some(self.round_code()?), self.nodes()?)];
        while self.take_word("elseif") {
            arms.push((Some(self.round_code()?), self.nodes()?));
        }
        if self.take_word("else") {
            arms.push((None, self.nodes()?));
        }
        self.end("endif", opened)?;
        Ok(Node::If(arms))
    }

    fn repeat(&mut self, word: &str) -> Result<Node> {
        let opened = self.place();
        self.take_word(word);
        let Some((from, one)) = self.round()?.rsplit_once(" as ") else {
            return problem(opened, format!("write the loop as @{word} (files as file)"));
        };
        let (one, from) = (parse(one, opened)?, parse(from, opened)?);
        let body = self.nodes()?;
        let has_other = word == "forelse" && self.take_word("empty");
        let empty = if has_other { Some(self.nodes()?) } else { None };
        self.end(&format!("end{word}"), opened)?;
        Ok(Node::For { one, from, body, empty })
    }

    fn cases(&mut self) -> Result<Node> {
        let opened = self.place();
        self.take_word("match");
        let on = self.round_code()?;
        let mut arms = Vec::new();
        self.skip_space();
        while self.take_word("case") {
            arms.push((self.round_code()?, self.nodes()?));
        }
        self.end("endmatch", opened)?;
        Ok(Node::Match { on, arms })
    }
}

/// Returns the `if` of `@if (…)`.
fn word_at(rest: &str) -> Option<&str> {
    let rest = rest.strip_prefix('@')?;
    let end = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len());
    (end > 0).then_some(&rest[..end])
}
fn is_tag(rest: &str) -> bool {
    rest.strip_prefix('<').is_some_and(|rest| rest.starts_with(|c: char| c.is_alphabetic() || c == '/'))
}

/// Returns where a text ends: at a tag, a comment or a word such as `@if`. An `@` inside a word, as in an address, is part of the text, and so is a `<` that no name follows.
fn end_of_words(rest: &str) -> usize {
    let mut at = 0;
    let mut before = ' ';
    while let Some(letter) = rest[at..].chars().next() {
        let here = &rest[at..];
        if at > 0 && (is_tag(here) || here.starts_with("{{--") || !before.is_alphanumeric() && word_at(here).is_some())
        {
            return at;
        }
        let step = match here {
            _ if here.starts_with("@@") => 2,
            _ if here.starts_with("{{") => here.find("}}").map_or(here.len(), |end| end + 2),
            _ => letter.len_utf8(),
        };
        at += step;
        before = letter;
    }
    at
}

/// Turns each line break in the file, with the space around it, into one space. There is none at the start and the end. Other spaces stay.
fn one_line(words: &str, is_first: bool, is_last: bool) -> String {
    let last = words.matches('\n').count();
    let lines = words.split('\n').enumerate().map(|(number, line)| {
        let line = if number > 0 { line.trim_start() } else { line };
        if number < last { line.trim_end() } else { line }
    });
    let inner = lines.enumerate().filter(|(number, line)| *number == 0 || *number == last || !line.is_empty());
    let line = inner.map(|(_, line)| line).collect::<Vec<_>>().join(" ");
    let line = if is_first { line.trim_start() } else { &line };
    if is_last { line.trim_end().into() } else { line.into() }
}

/// Turns 'text' in single quotes into "text", as Rust needs it. In `@press="self.say('hello')"`, only single quotes are possible. A single character stays as it is, because Rust writes a `char` like that.
fn double_quotes(list: &str) -> String {
    let mut parts = list.split('\'');
    let mut out = String::from(parts.next().unwrap_or_default());
    let parts: Vec<&str> = parts.collect();
    for pair in parts.chunks(2) {
        let is_letter = pair[0].chars().count() == 1 || pair[0].starts_with('\\') && pair[0].len() == 2;
        let quote = if pair.len() == 2 && !is_letter { '"' } else { '\'' };
        out.push(quote);
        out += pair[0];
        if let Some(after) = pair.get(1) {
            out.push(quote);
            out += after;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_end_where_a_tag_or_a_word_with_an_at_begins() {
        assert_eq!(end_of_words("Hello <b>"), 6);
        assert_eq!(end_of_words("{{ a < b }} is 1 < 2"), 20);
        assert_eq!(end_of_words("luke@home and @@if"), 18);
        assert_eq!(end_of_words("Hello\n@endif"), 6);
    }

    #[test]
    fn a_line_break_is_a_space() {
        assert_eq!(one_line("\n  Copy to\n  slot ", true, false), "Copy to slot ");
        assert_eq!(one_line(" ", false, false), " ");
        assert_eq!(one_line("\n\n   \n and  so\n", false, false), " and  so ");
        assert_eq!(one_line("\n", false, true), "");
    }

    #[test]
    fn single_quotes_are_for_classes_too() {
        assert_eq!(double_quotes("['p-2' => a == 'x']"), "[\"p-2\" => a == 'x']");
        assert_eq!(double_quotes("say('The door', '\\n')"), "say(\"The door\", '\\n')");
    }
}
