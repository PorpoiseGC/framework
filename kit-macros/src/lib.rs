//! `it!`, which turns a sentence into a test, and `view!`, which turns tags into a screen.
mod test;
mod view;

use proc_macro::TokenStream;

/// A test whose name is a sentence: `it!("adds a point", { … });` With `in_dolphin` before the test it plays the real program: `it!("adds a point", in_dolphin, { … });`
#[proc_macro]
pub fn it(input: TokenStream) -> TokenStream {
    test::it(input)
}

/// A screen from tags: `view!(ui, <column class="p-4">"Hello"</column>)`
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    view::inline(input)
}

/// A screen from a file in `views`: `view_file!(ui, "browse")`
#[proc_macro]
pub fn view_file(input: TokenStream) -> TokenStream {
    view::file(input)
}

pub(crate) fn error(words: &str) -> TokenStream {
    format!("compile_error!({words:?});").parse().unwrap()
}
