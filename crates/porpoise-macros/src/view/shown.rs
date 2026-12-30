//! Writes the code of a view file into a file that the compiler can show. Code from a macro has no lines of its own, so the compiler would show a mistake in a view file at `view_file!`. In the written file, each line of code ends with the line of the view file that it came from. `tool/messages.py` uses it to point the compiler's messages at the view file.
use super::*;
use std::{fs, io, path::PathBuf};

const MARK: &str = "__line_";

/// Returns a word that marks the code after it with its line in the view file. The compiler never sees this word.
pub fn mark(place: Place) -> Option<TokenTree> {
    (place.line > 0).then(|| TokenTree::Ident(proc_macro::Ident::new(&format!("{MARK}{}", place.line), place.span)))
}

fn marked(token: &TokenTree) -> Option<usize> {
    let TokenTree::Ident(word) = token else { return None };
    word.to_string().strip_prefix(MARK)?.parse().ok()
}

/// Removes the mark, so that the code itself can be read.
pub fn unmark(code: TokenStream) -> (Option<TokenTree>, Vec<TokenTree>) {
    let mut tokens: Vec<TokenTree> = code.into_iter().collect();
    let is_marked = tokens.first().and_then(marked).is_some();
    (is_marked.then(|| tokens.remove(0)), tokens)
}

/// Writes the file and returns its path.
pub fn write(view: &Path, shown: &str, code: TokenStream) -> std::result::Result<String, String> {
    let folder = std::env::var("OUT_DIR")
        .map_err(|_| "a program with view files needs a `build.rs`, like the one in `template`")?;
    let name = shown.trim_start_matches("views/").trim_end_matches(".blade").replace('/', ".");
    let path = PathBuf::from(folder).join("views").join(name + ".rs");
    let mut lines = Lines { text: String::new(), line: 0, shown };
    lines.add(code);
    lines.go_to(0);
    keep(&path, &lines.text, view).map_err(|why| format!("{} cannot be written: {why}", path.display()))?;
    Ok(path.display().to_string())
}

/// Gives the file the time of the view file. Otherwise Cargo sees a change during the build, and builds again.
fn keep(path: &Path, text: &str, view: &Path) -> io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    // The game and its tests can be compiled at the same time, so write to another file first and then rename it.
    let unfinished = path.with_extension(std::process::id().to_string());
    fs::write(&unfinished, text)?;
    fs::File::options().write(true).open(&unfinished)?.set_modified(fs::metadata(view)?.modified()?)?;
    fs::rename(unfinished, path)
}

struct Lines<'a> {
    text: String,
    line: usize,
    shown: &'a str,
}

impl Lines<'_> {
    fn go_to(&mut self, line: usize) {
        if self.line > 0 {
            self.text += &format!(" // {}:{}", self.shown, self.line);
        }
        self.text.push('\n');
        self.line = line;
    }

    /// Adds code. Code between two marks stays as it was written.
    fn add(&mut self, code: TokenStream) {
        let mut together = TokenStream::new();
        for token in code {
            if let Some(line) = marked(&token) {
                self.text += &std::mem::take(&mut together).to_string();
                self.go_to(line);
                continue;
            }
            match &token {
                TokenTree::Group(group) if has_marks(group.stream()) => {
                    self.text += &std::mem::take(&mut together).to_string();
                    let (open, close) = match group.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Brace => ("{ ", " }"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::None => (" ", " "),
                    };
                    self.text += open;
                    self.add(group.stream());
                    self.text += close;
                }
                _ => together.extend([token]),
            }
        }
        self.text += &together.to_string();
        self.text.push(' ');
    }
}

fn has_marks(code: TokenStream) -> bool {
    code.into_iter().any(|token| match &token {
        TokenTree::Group(group) => has_marks(group.stream()),
        _ => marked(&token).is_some(),
    })
}
