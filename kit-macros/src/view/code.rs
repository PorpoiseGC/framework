//! Writes the calls to `kit::view::Ui`.
use super::*;
use proc_macro::{Delimiter, Group};

/// What a tag starts with. Its own classes come after these, so they win.
const TAGS: &[(&str, &str)] = &[
    ("column", "flex-col"),
    ("row", "flex-row items-center"),
    ("stack", ""),
    ("space", ""),
    (
        "button",
        "flex-row items-center justify-center px-5 h-[34] focus:bg-white/10 focus:text-gold disabled:text-grey/60",
    ),
    ("text", ""),
    ("title", "text-4xl text-gold text-center"),
    ("image", ""),
];

struct Writer<'a> {
    ui: &'a TokenTree,
    code: TokenStream,
    /// Actions wait until the whole view is named, because a loop around them may still be looking at the scene.
    later: Vec<Later>,
}

/// `self.choose(number)`: the values are taken at once, and the call is made at the end.
struct Later {
    call: TokenStream,
    values: usize,
}

pub fn write(ui: &TokenTree, nodes: &[Node]) -> Result<TokenStream> {
    let mut writer = Writer { ui, code: TokenStream::new(), later: Vec::new() };
    writer.nodes(nodes)?;
    let mut code = parse("#[allow(unused_imports)] use ::kit::view::class::*;", Span::call_site())?;
    for number in 0..writer.later.len() {
        code.extend(parse(&format!("let mut later_{number} = ::core::option::Option::None;"), Span::mixed_site())?);
    }
    code.extend(writer.code);
    for (number, later) in writer.later.into_iter().enumerate() {
        let names: String = (0..later.values).map(|value| format!("value_{value}, ")).collect();
        let place = Span::mixed_site();
        code.extend(parse(&format!("if let ::core::option::Option::Some(({names})) = later_{number}"), place)?);
        let mut call = later.call;
        call.extend([round(parse(&names, place)?)]);
        call.extend(parse(";", place)?);
        code.extend([braces(call)]);
    }
    Ok(code)
}

fn braces(code: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(Delimiter::Brace, code))
}
fn round(code: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(Delimiter::Parenthesis, code))
}

impl Writer<'_> {
    /// `ui.name(arguments);`
    fn call(&mut self, name: &str, arguments: TokenStream) -> Result<()> {
        self.code.extend([self.ui.clone()]);
        self.code.extend(parse(&format!(".{name}"), Span::mixed_site())?);
        self.code.extend([round(arguments)]);
        self.code.extend(parse(";", Span::mixed_site())?);
        Ok(())
    }

    fn nodes(&mut self, nodes: &[Node]) -> Result<()> {
        nodes.iter().try_for_each(|node| self.node(node))
    }
    /// The same, but the code goes into braces of its own.
    fn block(&mut self, nodes: &[Node]) -> Result<TokenTree> {
        let outside = std::mem::take(&mut self.code);
        self.nodes(nodes)?;
        Ok(braces(std::mem::replace(&mut self.code, outside)))
    }

    fn node(&mut self, node: &Node) -> Result<()> {
        let place = Span::mixed_site();
        match node {
            Node::Element(element) => self.element(element)?,
            Node::Words(words) => self.words("&[]", words, place)?,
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
                    self.code.extend([body]);
                }
            }
            Node::For { one, from, body } => {
                self.code.extend(parse("for", place)?);
                self.code.extend(one.clone());
                self.code.extend(parse("in", place)?);
                self.code.extend(from.clone());
                let body = self.block(body)?;
                self.code.extend([body]);
            }
            Node::Match { on, arms } => {
                let mut cases = TokenStream::new();
                for (case, body) in arms {
                    cases.extend(case.clone());
                    cases.extend(parse("=>", place)?);
                    cases.extend([self.block(body)?]);
                }
                self.code.extend(parse("match", place)?);
                self.code.extend(on.clone());
                self.code.extend([braces(cases)]);
            }
        }
        Ok(())
    }

    fn words(&mut self, classes: &str, words: &[Piece], place: Span) -> Result<()> {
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

    fn element(&mut self, element: &Element) -> Result<()> {
        let tag = element.tag.as_str();
        if tag.starts_with(char::is_uppercase) || tag.starts_with("x-") {
            return self.component(element);
        }
        let Some((_, usual)) = TAGS.iter().find(|(name, _)| *name == tag) else {
            let known: Vec<_> = TAGS.iter().map(|(name, _)| *name).collect();
            return problem(element.place, format!("there is no <{tag}>. There are: {}", known.join(", ")));
        };
        let classes = self.classes(element, usual)?;
        let place = element.place;
        match tag {
            "text" | "title" => {
                let mut words = Vec::new();
                for node in &element.inside {
                    let Node::Words(more) = node else {
                        return problem(place, format!("only words can stand in a <{tag}>"));
                    };
                    words.extend(more.iter().map(|piece| match piece {
                        Piece::Words(words) => Piece::Words(words.clone()),
                        Piece::Value(value, how) => Piece::Value(value.clone(), how.clone()),
                    }));
                }
                self.words(&classes, &words, place)?;
                self.extras(element)
            }
            "image" => {
                let Some(source) = value(element, "src") else {
                    return problem(place, "an image needs a picture: src={LAMP}");
                };
                let mut arguments = parse(&format!("{classes},"), place)?;
                arguments.extend(source);
                self.call("picture", arguments)?;
                self.extras(element)
            }
            _ => {
                if tag == "button" {
                    self.open_button(element, &classes)?;
                } else {
                    self.call("open", parse(&classes, place)?)?;
                }
                self.extras(element)?;
                self.nodes(&element.inside)?;
                self.call("close", TokenStream::new())
            }
        }
    }

    fn classes(&self, element: &Element, usual: &str) -> Result<String> {
        let own = element.attributes.iter().find(|attribute| attribute.name == "class");
        let (own, place) = match own {
            Some(Attribute { value: Value::Words(words), place, .. }) => (words.as_str(), *place),
            Some(other) => {
                return problem(other.place, "class takes words. For now and then: @class([\"p-2\" => open])");
            }
            None => ("", element.place),
        };
        classes::code(&format!("{usual} {own}")).or_else(|words| problem(place, words))
    }

    /// What every element can have.
    fn extras(&mut self, element: &Element) -> Result<()> {
        for Attribute { name, value, place } in &element.attributes {
            match (name.as_str(), value) {
                ("class", _) => {}
                ("name", Value::Words(words)) => self.call("name", parse(&format!("{words:?}"), *place)?)?,
                ("@class", Value::Code(list)) => self.now_and_then(list.clone(), *place)?,
                ("@press" | "disabled" | "autofocus", _) if element.tag == "button" => {}
                ("src", _) if element.tag == "image" => {}
                _ => return problem(*place, format!("<{}> has no `{name}`", element.tag)),
            }
        }
        Ok(())
    }

    /// `["text-gold" => is_chosen, "p-2" => is_open]`
    fn now_and_then(&mut self, list: TokenStream, place: Span) -> Result<()> {
        let Some(TokenTree::Group(list)) = list.into_iter().next() else {
            return problem(place, "write it like this: @class([\"text-gold\" => is_chosen])");
        };
        for part in split(list.stream()) {
            let mut tokens = part.into_iter();
            let words = tokens.next().and_then(|words| unquote(&words.to_string())).unwrap_or_default();
            let condition: TokenStream = tokens.skip(2).collect();
            let classes = classes::code(&words).or_else(|words| problem(place, words))?;
            self.code.extend(parse("if", place)?);
            self.code.extend(condition);
            let outside = std::mem::take(&mut self.code);
            self.call("also", parse(&classes, place)?)?;
            let body = std::mem::replace(&mut self.code, outside);
            self.code.extend([braces(body)]);
        }
        Ok(())
    }

    fn open_button(&mut self, element: &Element, classes: &str) -> Result<()> {
        let place = element.place;
        let mut arguments = parse(classes, place)?;
        for name in ["disabled", "autofocus"] {
            arguments.extend(parse(",", place)?);
            let bare = element.attributes.iter().any(|attribute| attribute.name == name);
            arguments.extend(value(element, name).map_or_else(|| parse(&bare.to_string(), place), Ok)?);
        }
        self.code.extend(parse("if", place)?);
        self.code.extend([self.ui.clone()]);
        self.code.extend(parse(".open_button", Span::mixed_site())?);
        self.code.extend([round(arguments)]);
        let action = value(element, "@press").unwrap_or_default();
        let action = self.action(action)?;
        self.code.extend([braces(action)]);
        Ok(())
    }

    /// A call on the scene waits until the end; anything else happens at once.
    fn action(&mut self, action: TokenStream) -> Result<TokenStream> {
        let mut tokens: Vec<TokenTree> = action.clone().into_iter().collect();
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
                self.later.push(Later { call: tokens.into_iter().collect(), values: values.len() });
                let mut list = TokenStream::new();
                for value in values {
                    list.extend(value);
                    list.extend(parse(",", place)?);
                }
                let mut code = parse(&format!("later_{number} = ::core::option::Option::Some"), place)?;
                code.extend([round([round(list)].into_iter().collect())]);
                code.extend(parse(";", place)?);
                Ok(code)
            }
            _ => Ok(action),
        }
    }

    /// `<Tab slot={Slot::A} />` or `<x-tab :slot="Slot::A" />` is `Tab { slot: Slot::A }.view(ui)`.
    fn component(&mut self, element: &Element) -> Result<()> {
        if !element.inside.is_empty() {
            return problem(element.place, "nothing can stand inside a component yet. End it with `/>`");
        }
        let words = element.tag.trim_start_matches("x-").split('-');
        let name: String = words.map(|word| word[..1].to_uppercase() + &word[1..]).collect();
        let mut fields = TokenStream::new();
        for attribute in &element.attributes {
            fields.extend(parse(&format!("{}:", attribute.name.replace('-', "_")), attribute.place)?);
            fields.extend(match &attribute.value {
                Value::Nothing => parse("true", attribute.place)?,
                Value::Words(words) => parse(&format!("{words:?}"), attribute.place)?,
                Value::Code(code) => code.clone(),
            });
            fields.extend(parse(",", attribute.place)?);
        }
        let mut made = parse(&name, element.place)?;
        made.extend([braces(fields)]);
        self.code.extend([round(made)]);
        self.code.extend(parse(".view", element.place)?);
        self.code.extend([round([self.ui.clone()].into_iter().collect())]);
        self.code.extend(parse(";", element.place)?);
        Ok(())
    }
}

/// The code of an attribute, if it is there and has some.
fn value(element: &Element, name: &str) -> Option<TokenStream> {
    element.attributes.iter().find(|attribute| attribute.name == name).and_then(|attribute| match &attribute.value {
        Value::Code(code) => Some(code.clone()),
        _ => None,
    })
}

/// At the commas.
fn split(list: TokenStream) -> Vec<TokenStream> {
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
