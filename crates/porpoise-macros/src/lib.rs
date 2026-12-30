//! The macros `it!` for tests, and `view!` and `view_file!` for screens made of tags.
mod test;
mod view;

use proc_macro::TokenStream;

/// Defines a test with a sentence as its name: `it!("adds a point", { … });`.
///
/// Run it with `porpoise test`. To play the real program in Dolphin, write `in_dolphin` after the name: `it!("adds a point", in_dolphin, { … });`. Then run `porpoise test --dolphin`.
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
