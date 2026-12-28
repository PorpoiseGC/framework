//! `it!`, which turns a sentence into a test.
use proc_macro::{Delimiter, TokenStream, TokenTree};

/// A test whose name is a sentence: `it!("adds a point", { … });`
#[proc_macro]
pub fn it(input: TokenStream) -> TokenStream {
    let mut parts = input.into_iter();
    let sentence = match parts.next() {
        Some(TokenTree::Literal(words)) if words.to_string().starts_with('"') => {
            words.to_string().trim_matches('"').to_string()
        }
        _ => return error("start with a sentence, such as it!(\"adds a point\", { … });"),
    };
    let body = match (parts.next(), parts.next()) {
        (Some(TokenTree::Punct(comma)), Some(TokenTree::Group(body)))
            if comma.as_char() == ',' && body.delimiter() == Delimiter::Brace =>
        {
            body
        }
        _ => return error("after the sentence comes a comma and the test in { }"),
    };
    let mut name: String =
        sentence.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    let head: TokenStream = format!("#[test] #[allow(non_snake_case)] fn {name}()").parse().unwrap();
    head.into_iter().chain([TokenTree::Group(body)]).collect()
}

fn error(words: &str) -> TokenStream {
    format!("compile_error!({words:?});").parse().unwrap()
}
