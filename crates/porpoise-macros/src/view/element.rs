//! Writes the code for each tag: those of Porpoise, and those that a game defines.
use super::{
    code::{Writer, round, split},
    *,
};
use std::sync::atomic::{AtomicU32, Ordering};

/// The classes that everything with a focus starts with.
const CHOOSE: &str = "px-5 h-[34] focus:bg-white/10 focus:text-accent disabled:text-gray/60";

struct Tag {
    name: &'static str,
    /// The classes that it starts with. Its own classes come after these, so they win.
    classes: &'static str,
    /// Its attributes besides those that every tag can have.
    attributes: &'static [&'static str],
}

const fn tag(name: &'static str, classes: &'static str, attributes: &'static [&'static str]) -> Tag {
    Tag { name, classes, attributes }
}

const TAGS: &[Tag] = &[
    tag("column", "flex-col", &[]),
    tag("row", "flex-row items-center", &[]),
    tag("stack", "stack", &[]),
    tag("space", "", &[]),
    tag("text", "", &[]),
    tag("title", "text-4xl text-accent text-center", &[]),
    tag("image", "", &["src"]),
    tag("button", "flex-row items-center justify-center", &["@press", "disabled", "autofocus"]),
    tag("toggle", "flex-row items-center justify-between", &["value", "@change", "disabled", "autofocus"]),
    tag(
        "slider",
        "flex-row items-center justify-between",
        &["value", "min", "max", "@change", "disabled", "autofocus"],
    ),
    tag("select", "flex-row items-center justify-between", &["value", "options", "@change", "disabled", "autofocus"]),
    tag("slot", "", &[]),
];

impl Writer<'_> {
    pub(super) fn element(&mut self, element: &Element) -> Result<()> {
        let tag = element.tag.as_str();
        if tag.starts_with(char::is_uppercase) || tag.starts_with("x-") {
            return self.component(element);
        }
        let Some(known) = TAGS.iter().find(|known| known.name == tag) else {
            let known: Vec<_> = TAGS.iter().map(|known| known.name).collect();
            return problem(element.place, format!("there is no <{tag}>. There are: {}", known.join(", ")));
        };
        check_attributes(element, known)?;
        let (classes, place) = self.classes(element, known)?;
        match tag {
            "text" | "title" => {
                let mut words = Vec::new();
                for node in &element.inside {
                    let Node::Words(more) = node else {
                        return problem(element.place, format!("<{tag}> can only have text inside"));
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
                    return problem(element.place, "<image> needs `src`, such as src={LAMP}");
                };
                let mut arguments = parse(&format!("{classes},"), place)?;
                arguments.extend(source);
                self.call("picture", arguments)?;
                self.extras(element)
            }
            "slot" => {
                self.code.extend(parse("slot", element.place)?);
                self.code.extend([round(self.ui.clone().into())]);
                self.code.extend(parse(";", element.place)?);
                Ok(())
            }
            _ => {
                let is_control = matches!(tag, "toggle" | "slider" | "select");
                match tag {
                    _ if is_control => self.open_control(element, parse(&classes, place)?)?,
                    "button" => self.open_button(element, parse(&classes, place)?)?,
                    _ => self.call("open", parse(&classes, place)?)?,
                }
                self.extras(element)?;
                self.nodes(&element.inside)?;
                self.call(if is_control { "close_control" } else { "close" }, TokenStream::new())
            }
        }
    }

    /// Returns the code of the classes, and where they are.
    fn classes(&self, element: &Element, tag: &Tag) -> Result<(String, Place)> {
        let own = element.attributes.iter().find(|attribute| attribute.name == "class");
        let (own, place) = match own {
            Some(Attribute { value: Value::Words(words), place, .. }) => (words.as_str(), *place),
            Some(other) => {
                return problem(
                    other.place,
                    "`class` takes fixed text. For conditional classes: @class([\"p-2\" => open])",
                );
            }
            None => ("", element.place),
        };
        let usual = if tag.attributes.contains(&"autofocus") { CHOOSE } else { "" };
        match classes::code(&format!("{} {usual} {own}", tag.classes)) {
            Ok(code) => Ok((code, place)),
            Err(words) => problem(place, words),
        }
    }

    /// Writes what every element can have.
    fn extras(&mut self, element: &Element) -> Result<()> {
        for Attribute { name, value, place } in &element.attributes {
            match (name.as_str(), value) {
                ("name", Value::Words(words)) => self.call("name", parse(&format!("{words:?}"), *place)?)?,
                ("name", _) => return problem(*place, "`name` takes fixed text: name=\"list\""),
                ("@class", Value::Code(list)) => self.now_and_then(list.clone(), *place)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Writes the conditional classes of `@class`: `["text-gold" => is_chosen, "p-2" => is_open]`.
    fn now_and_then(&mut self, list: TokenStream, place: Place) -> Result<()> {
        let Some(TokenTree::Group(list)) = shown::unmark(list).1.into_iter().next() else {
            return problem(place, "write it as @class([\"text-gold\" => is_chosen])");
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
            self.code.extend(block(body));
        }
        Ok(())
    }

    fn open_button(&mut self, element: &Element, mut arguments: TokenStream) -> Result<()> {
        add_state(element, &mut arguments)?;
        self.if_called("open_button", arguments, value(element, "@press"))
    }

    /// Opens a `<toggle>`, `<slider>` or `<select>`.
    fn open_control(&mut self, element: &Element, mut arguments: TokenStream) -> Result<()> {
        let (call, needs): (_, &[_]) = match element.tag.as_str() {
            "toggle" => ("open_toggle", &[("value", "&mut self.music")]),
            "slider" => ("open_slider", &[("value", "&mut self.volume"), ("min", "0"), ("max", "10")]),
            _ => ("open_select", &[("value", "&mut self.level"), ("options", "&LEVELS")]),
        };
        add_state(element, &mut arguments)?;
        for (name, example) in needs {
            let Some(code) = number_or_code(element, name)? else {
                let tag = &element.tag;
                return problem(element.place, format!("<{tag}> needs `{name}`, such as {example}"));
            };
            arguments.extend(parse(",", Span::mixed_site())?);
            arguments.extend(code);
        }
        self.if_called(call, arguments, value(element, "@change"))
    }

    /// Writes `if ui.name(arguments) { action }`.
    fn if_called(&mut self, name: &str, arguments: TokenStream, action: Option<TokenStream>) -> Result<()> {
        self.code.extend(parse("if", Span::mixed_site())?);
        self.code.extend([self.ui.clone()]);
        self.code.extend(parse(&format!(".{name}"), Span::mixed_site())?);
        self.code.extend([round(arguments)]);
        let action = self.action(action.unwrap_or_default())?;
        self.code.extend(block(action));
        Ok(())
    }

    /// Writes a tag of the game. `<Tab slot={Slot::A} />` and `<x-tab :slot="Slot::A" />` become `Tab { slot: Slot::A }.view(ui)`. What is inside the tag becomes a function, which `<slot />` calls. With `@press`, `view` returns whether it was pressed.
    fn component(&mut self, element: &Element) -> Result<()> {
        let words = element.tag.trim_start_matches("x-").split('-');
        let name: String = words
            .map(|word| {
                word.chars().take(1).flat_map(char::to_uppercase).chain(word.chars().skip(1)).collect::<String>()
            })
            .collect();
        let mut fields = TokenStream::new();
        for attribute in element.attributes.iter().filter(|attribute| attribute.name != "@press") {
            // The name counts as written by the macro. Otherwise Clippy wants `title` for `title={title}`, which no view can write.
            let place = Place { span: Span::mixed_site().located_at(attribute.place.span), ..attribute.place };
            fields.extend(parse(&format!("{}:", attribute.name.replace('-', "_")), place)?);
            fields.extend(match &attribute.value {
                Value::Nothing => parse("true", attribute.place)?,
                Value::Words(words) => parse(&format!("{words:?}"), attribute.place)?,
                Value::Code(code) => code.clone(),
            });
            fields.extend(parse(",", Span::mixed_site())?);
        }
        let mut made = parse(&name, element.place)?;
        made.extend(block(fields));
        let mut arguments = TokenStream::from(self.ui.clone());
        if !element.inside.is_empty() {
            arguments.extend(parse(", |", Span::mixed_site())?);
            arguments.extend([self.ui.clone()]);
            arguments.extend(parse(": &mut ::porpoise::view::Ui|", Span::mixed_site())?);
            arguments.extend(self.block(&element.inside)?);
        }
        let press = value(element, "@press");
        self.code.extend(parse(if press.is_some() { "if" } else { "" }, Span::mixed_site())?);
        self.code.extend([round(made)]);
        self.code.extend(parse(".view", element.place)?);
        self.code.extend([round(arguments)]);
        match press {
            Some(action) => {
                let action = self.action(action)?;
                self.code.extend(block(action));
            }
            None => self.code.extend(parse(";", Span::mixed_site())?),
        }
        Ok(())
    }
}

/// Adds what an element with a focus needs. This is a number that no other place in the game has, so that the focus stays when other elements come and go, and whether it is disabled, and whether the focus starts there.
fn add_state(element: &Element, arguments: &mut TokenStream) -> Result<()> {
    static PLACES: AtomicU32 = AtomicU32::new(1);
    let place = PLACES.fetch_add(1, Ordering::Relaxed);
    let mut fields = parse(&format!("place: {place}"), Span::mixed_site())?;
    for (field, name) in [("off", "disabled"), ("first", "autofocus")] {
        fields.extend(parse(&format!(", {field}:"), Span::mixed_site())?);
        let bare = element.attributes.iter().any(|attribute| attribute.name == name);
        fields.extend(value(element, name).map_or_else(|| parse(&bare.to_string(), element.place), Ok)?);
    }
    arguments.extend(parse(", ::porpoise::view::Choice", Span::mixed_site())?);
    arguments.extend(block(fields));
    Ok(())
}

fn check_attributes(element: &Element, tag: &Tag) -> Result<()> {
    for Attribute { name, place, .. } in &element.attributes {
        if !["class", "@class", "name"].contains(&name.as_str()) && !tag.attributes.contains(&name.as_str()) {
            let own: String = tag.attributes.iter().map(|name| format!(", {name}")).collect();
            return problem(*place, format!("<{}> has no `{name}`. It can have: class, @class, name{own}", tag.name));
        }
    }
    Ok(())
}

/// Returns the code of an attribute that can also be a number in quotes, such as `min="0"`.
fn number_or_code(element: &Element, name: &str) -> Result<Option<TokenStream>> {
    let attribute = element.attributes.iter().find(|attribute| attribute.name == name);
    match attribute.map(|attribute| (&attribute.value, attribute.place)) {
        Some((Value::Words(words), place)) if words.parse::<i32>().is_ok() => parse(words, place).map(Some),
        Some((Value::Words(_), place)) => {
            problem(place, format!("`{name}` needs Rust code: {name}={{…}}, or in a view file :{name}=\"…\""))
        }
        _ => Ok(value(element, name)),
    }
}

/// Returns the code of an attribute, if it is there and has some.
fn value(element: &Element, name: &str) -> Option<TokenStream> {
    element.attributes.iter().find(|attribute| attribute.name == name).and_then(|attribute| match &attribute.value {
        Value::Code(code) => Some(code.clone()),
        _ => None,
    })
}
