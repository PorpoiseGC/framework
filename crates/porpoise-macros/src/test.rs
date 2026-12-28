//! A sentence and a body become a test.
use crate::error;
use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

pub fn it(input: TokenStream) -> TokenStream {
    let mut parts = input.into_iter();
    let sentence = match parts.next() {
        Some(TokenTree::Literal(words)) if words.to_string().starts_with('"') => words.to_string(),
        _ => return error("start with a sentence, such as it!(\"adds a point\", { … });"),
    };
    let rest: Vec<TokenTree> = parts.collect();
    match rest.as_slice() {
        [comma, TokenTree::Group(body)] if is_comma(comma) && is_block(body) => on_the_mac(&sentence, "", body),
        [comma, TokenTree::Ident(place), second, TokenTree::Group(body)]
            if is_comma(comma) && is_comma(second) && is_block(body) =>
        {
            if place.to_string() != "in_dolphin" {
                return error("between the sentence and the test there can only be in_dolphin");
            }
            // The Mac compiles it too, so an editor and `cargo test` know about it.
            let mut both = on_the_mac(&sentence, "#[ignore = \"in Dolphin\"]", body);
            both.extend(in_dolphin(&sentence, body));
            both
        }
        _ => error("after the sentence comes a comma and the test in { }"),
    }
}

fn is_comma(token: &TokenTree) -> bool {
    matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',')
}

fn is_block(group: &Group) -> bool {
    group.delimiter() == Delimiter::Brace
}

fn on_the_mac(sentence: &str, more: &str, body: &Group) -> TokenStream {
    let words = sentence.trim_matches('"');
    let mut name: String = words.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    with_body(&format!("#[cfg(not(target_os = \"none\"))] #[test] {more} #[allow(non_snake_case)] fn {name}()"), body)
}

/// The linker collects everything that is in the section `porpoise_tests`.
fn in_dolphin(sentence: &str, body: &Group) -> TokenStream {
    let mut inside = with_body("fn run()", body);
    let list = format!(
        "#[used] #[unsafe(link_section = \"porpoise_tests\")] static TEST: ::porpoise::testing::Test = ::porpoise::testing::Test {{ sentence: {sentence}, place: (file!(), line!()), run }};"
    );
    inside.extend(list.parse::<TokenStream>().unwrap());
    let mut whole: TokenStream = "#[cfg(target_os = \"none\")] const _: () =".parse().unwrap();
    whole.extend([TokenTree::Group(Group::new(Delimiter::Brace, inside))]);
    whole.extend(";".parse::<TokenStream>().unwrap());
    whole
}

fn with_body(head: &str, body: &Group) -> TokenStream {
    let head: TokenStream = head.parse().unwrap();
    head.into_iter().chain([TokenTree::Group(body.clone())]).collect()
}
