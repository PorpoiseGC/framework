//! The words of `class="…"`. They are those of Tailwind where the console can do the same, and a word that it cannot do is a mistake at once, with the nearest one that exists.
const STEP: f32 = 4.0; // p-1 is 4 dots, as in Tailwind

/// Words without a number.
const PLAIN: &[(&str, &str)] = &[
    ("flex-row", "Along(Along::Row)"),
    ("flex-col", "Along(Along::Column)"),
    ("flex-1", "Grow { from_nothing: true }"),
    ("grow", "Grow { from_nothing: false }"),
    ("items-start", "Items(Place::Start)"),
    ("items-center", "Items(Place::Middle)"),
    ("items-end", "Items(Place::End)"),
    ("items-stretch", "Items(Place::Stretch)"),
    ("justify-start", "Justify(Spread::Start)"),
    ("justify-center", "Justify(Spread::Middle)"),
    ("justify-end", "Justify(Spread::End)"),
    ("justify-between", "Justify(Spread::Between)"),
    ("text-left", "Words(Place::Start)"),
    ("text-center", "Words(Place::Middle)"),
    ("text-right", "Words(Place::End)"),
    ("text-sm", "Letters(&::kit::text::TINY)"),
    ("text-base", "Letters(&::kit::text::SMALL)"),
    ("text-4xl", "Letters(&::kit::text::BIG)"),
    ("truncate", "Truncate"),
    ("overflow-y-auto", "Scroll"),
    ("border-b", "BottomLine(1.0)"),
];

/// Words that end in a number of dots.
const DOTS: &[(&str, &[&str])] = &[
    ("p-", &["Left", "Top", "Right", "Bottom"]),
    ("px-", &["Left", "Right"]),
    ("py-", &["Top", "Bottom"]),
    ("pl-", &["Left"]),
    ("pt-", &["Top"]),
    ("pr-", &["Right"]),
    ("pb-", &["Bottom"]),
];

const COLOURS: &[&str] =
    &["white", "black", "grey", "night", "red", "orange", "gold", "green", "blue", "sky", "purple", "pink", "brown"];

/// The code of a list of `Class`.
pub fn code(words: &str) -> Result<String, String> {
    let classes: Result<Vec<String>, String> = words.split_whitespace().map(one).collect();
    Ok(format!("const {{ &[{}] as &[Class] }}", classes?.join(", ")))
}

fn one(word: &str) -> Result<String, String> {
    for (when, name) in [("focus:", "Focus"), ("disabled:", "Off")] {
        if let Some(rest) = word.strip_prefix(when) {
            let codes = several(rest)?;
            return Ok(codes.iter().map(|code| format!("Class::{name}(&{code})")).collect::<Vec<_>>().join(", "));
        }
    }
    Ok(several(word)?.join(", "))
}

fn several(word: &str) -> Result<Vec<String>, String> {
    let class = |code: &str| Ok(vec![format!("Class::{code}")]);
    if let Some((_, code)) = PLAIN.iter().find(|(name, _)| *name == word) {
        return class(code);
    }
    for (start, sides) in DOTS {
        if let Some(dots) = word.strip_prefix(start).and_then(dots) {
            return Ok(sides
                .iter()
                .map(|side| format!("Class::Pad {{ side: Side::{side}, dots: {dots:?} }}"))
                .collect());
        }
    }
    if let Some(dots) = word.strip_prefix("gap-").and_then(dots) {
        return class(&format!("Gap({dots:?})"));
    }
    if let Some(dots) = word.strip_prefix("border-b-").and_then(border) {
        return class(&format!("BottomLine({dots:?})"));
    }
    for (start, kind) in [("w-", "Width"), ("h-", "Height")] {
        if let Some(size) = word.strip_prefix(start).and_then(size) {
            return class(&format!("{kind}({size})"));
        }
    }
    for (start, kind) in [("bg-", "Back"), ("text-", "Ink"), ("border-", "LineColour")] {
        if let Some(colour) = word.strip_prefix(start).and_then(colour) {
            return class(&format!("{kind}({colour})"));
        }
    }
    if let Some(font) = word.strip_prefix("font-(").and_then(|rest| rest.strip_suffix(')')) {
        return class(&format!("Letters(&{font})"));
    }
    Err(format!("there is no class `{word}` here. Did you mean `{}`?", nearest(word)))
}

/// `4` is 16 dots and `[14]` is 14.
fn dots(words: &str) -> Option<f32> {
    match words.strip_prefix('[') {
        Some(exact) => exact.strip_suffix(']')?.trim_end_matches("px").parse().ok(),
        None => words.parse::<f32>().ok().map(|steps| steps * STEP),
    }
}
/// A border is counted in dots, also in Tailwind.
fn border(words: &str) -> Option<f32> {
    words.trim_matches(['[', ']']).parse().ok()
}

fn size(words: &str) -> Option<String> {
    if words == "full" {
        return Some("Size::Share(1.0)".into());
    }
    if let Some((part, of)) = words.split_once('/') {
        return Some(format!("Size::Share({:?})", part.parse::<f32>().ok()? / of.parse::<f32>().ok()?));
    }
    dots(words).map(|dots| format!("Size::Dots({dots:?})"))
}

/// `gold`, `white/10`, `[#181c30]`, or a constant of the program: `(SHADE)`.
fn colour(words: &str) -> Option<String> {
    let (name, solid) = words.split_once('/').unwrap_or((words, "100"));
    let solid: u32 = solid.parse().ok().filter(|solid| *solid <= 100)?;
    let plain = if COLOURS.contains(&name) {
        format!("::kit::colour::{}", name.to_uppercase())
    } else if let Some(own) = name.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
        own.to_string()
    } else {
        let hex = name.strip_prefix("[#")?.strip_suffix(']').filter(|hex| hex.len() == 6)?;
        let value = u32::from_str_radix(hex, 16).ok()?;
        format!("::kit::colour::rgb({}, {}, {})", value >> 16, value >> 8 & 255, value & 255)
    };
    Some(if solid == 100 { plain } else { format!("{plain}.percent({solid})") })
}

fn nearest(word: &str) -> String {
    let colours = COLOURS.iter().flat_map(|name| [format!("text-{name}"), format!("bg-{name}")]);
    let numbers = ["p-4", "px-4", "py-4", "gap-4", "w-full", "h-8", "border-b-2"].map(String::from);
    let all = PLAIN.iter().map(|(name, _)| name.to_string()).chain(colours).chain(numbers);
    all.min_by_key(|name| changes(word, name)).unwrap_or_default()
}

/// How many letters differ between two words.
fn changes(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut before = i;
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let here = (before + (x != y) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            before = row[j + 1];
            row[j + 1] = here;
        }
    }
    row[b.len()]
}
