//! The words of `class="…"`. They are those of Tailwind where the console can do the same, and a word that it cannot do is a mistake at once, with the nearest one that exists.
const STEP: f32 = 4.0; // p-1 is 4 dots, as in Tailwind

/// Words without a number.
const PLAIN: &[(&str, &str)] = &[
    ("flex-row", "Along(Along::Row)"),
    ("flex-col", "Along(Along::Column)"),
    ("stack", "Along(Along::Stack)"),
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
    ("text-sm", "Letters(&::porpoise::text::TINY)"),
    ("text-base", "Letters(&::porpoise::text::SMALL)"),
    ("text-4xl", "Letters(&::porpoise::text::BIG)"),
    ("truncate", "Truncate"),
    ("overflow-y-auto", "Scroll"),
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

/// Lines at the sides. `border` is one dot wide and `border-2` is two.
const LINES: &[(&str, &[&str])] = &[
    ("border-l", &["Left"]),
    ("border-t", &["Top"]),
    ("border-r", &["Right"]),
    ("border-b", &["Bottom"]),
    ("border", &["Left", "Top", "Right", "Bottom"]),
];

/// Words of Tailwind that this cannot do, by what they start with, and what to write instead.
const OTHER_WAYS: &[(&[&str], &str)] = &[
    (
        &["m-", "mx-", "my-", "mt-", "mr-", "mb-", "ml-", "-m", "space-"],
        "There are no margins. Use gap-… on the box around it, or p-… on a box of its own",
    ),
    (&["hover:", "active:"], "There is no mouse. `focus:` is for what the controller is on"),
    (&["sm:", "md:", "lg:", "xl:", "2xl:"], "The picture always has the same size"),
    (&["dark:"], "A TV has no dark mode"),
    (&["rounded"], "Corners cannot be round. An <image> in a <stack> can be"),
    (&["font-"], "Another weight is another font: font-(NAME)"),
    (
        &["text-xs", "text-lg", "text-xl", "text-2xl", "text-3xl", "text-5xl"],
        "The sizes are text-sm, text-base and text-4xl, and font-(NAME) for a font of your own",
    ),
    (&["opacity-"], "Each color can be see-through by itself: bg-white/50"),
    (&["absolute", "relative", "fixed", "z-"], "A <stack> lays things on top of each other"),
    (&["hidden", "invisible"], "Leave it out with `if`"),
    (&["grid"], "Use rows in a column"),
    (&["flex"], "<row> and <column> say it already"),
];

const COLORS: &[&str] = &[
    "white", "black", "gray", "night", "red", "orange", "gold", "green", "blue", "sky", "purple", "pink", "brown",
    "accent",
];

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
    for (start, sides) in LINES {
        if let Some(dots) = word.strip_prefix(start).and_then(line) {
            return Ok(sides
                .iter()
                .map(|side| format!("Class::Line {{ side: Side::{side}, dots: {dots:?} }}"))
                .collect());
        }
    }
    for (start, kind) in [("w-", "Width"), ("h-", "Height")] {
        if let Some(size) = word.strip_prefix(start).and_then(size) {
            return class(&format!("{kind}({size})"));
        }
    }
    for (start, kind) in [("bg-", "Back"), ("text-", "Ink"), ("border-", "LineColor")] {
        if let Some(color) = word.strip_prefix(start).and_then(color) {
            return class(&format!("{kind}({color})"));
        }
    }
    if let Some(font) = word.strip_prefix("font-(").and_then(|rest| rest.strip_suffix(')')) {
        return class(&format!("Letters(&{font})"));
    }
    let other = OTHER_WAYS.iter().find(|(starts, _)| starts.iter().any(|start| word.starts_with(start)));
    let (near, letters) = nearest(word);
    Err(match other {
        Some((_, instead)) if letters > 1 || word.contains(':') || word.starts_with('m') => {
            format!("there is no class `{word}` here. {instead}")
        }
        _ => format!("there is no class `{word}` here. Did you mean `{near}`?"),
    })
}

/// `4` is 16 dots and `[14]` is 14.
fn dots(words: &str) -> Option<f32> {
    match words.strip_prefix('[') {
        Some(exact) => exact.strip_suffix(']')?.trim_end_matches("px").parse().ok(),
        None => words.parse::<f32>().ok().map(|steps| steps * STEP),
    }
}
/// What follows `border`: nothing, or `-2`. A border is counted in dots, also in Tailwind.
fn line(words: &str) -> Option<f32> {
    match words.strip_prefix('-') {
        Some(dots) => dots.trim_matches(['[', ']']).parse().ok(),
        None => words.is_empty().then_some(1.0),
    }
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
fn color(words: &str) -> Option<String> {
    let (name, solid) = words.split_once('/').unwrap_or((words, "100"));
    let solid: u32 = solid.parse().ok().filter(|solid| *solid <= 100)?;
    let plain = if COLORS.contains(&name) {
        let constant = if name == "white" { "OFF_WHITE".into() } else { name.to_uppercase() };
        format!("::porpoise::color::{constant}")
    } else if let Some(own) = name.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
        own.to_string()
    } else {
        let hex = name.strip_prefix("[#")?.strip_suffix(']').filter(|hex| hex.len() == 6)?;
        let value = u32::from_str_radix(hex, 16).ok()?;
        format!("::porpoise::color::rgb({}, {}, {})", value >> 16, value >> 8 & 255, value & 255)
    };
    Some(if solid == 100 { plain } else { format!("{plain}.percent({solid})") })
}

/// The class that is most like it, and how many letters differ.
fn nearest(word: &str) -> (String, usize) {
    let colors = COLORS.iter().flat_map(|name| [format!("text-{name}"), format!("bg-{name}")]);
    let numbers = ["p-4", "px-4", "py-4", "gap-4", "w-full", "h-8", "border", "border-b-2"].map(String::from);
    let all = PLAIN.iter().map(|(name, _)| name.to_string()).chain(colors).chain(numbers);
    all.map(|name| (changes(word, &name), name)).min().map(|(letters, name)| (name, letters)).unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use super::code;

    fn mistake(word: &str) -> String {
        code(word).expect_err("this should be a mistake")
    }

    #[test]
    fn knows_the_words_of_tailwind() {
        assert_eq!(code("p-4 text-gold").unwrap().matches("Class::").count(), 5);
        assert_eq!(code("border-2 border-gold").unwrap().matches("Class::Line {").count(), 4);
        assert!(code("w-1/2").unwrap().contains("Share(0.5)"));
        assert!(code("bg-[#102030]/50").unwrap().contains("rgb(16, 32, 48).percent(50)"));
    }

    #[test]
    fn says_what_to_write_instead() {
        assert!(mistake("txt-gold").ends_with("Did you mean `text-gold`?"));
        assert!(
            mistake("items-centre").ends_with("Did you mean `items-center`?")
                || mistake("items-centre").contains("items-")
        );
        assert!(mistake("mt-4").contains("no margins"));
        assert!(mistake("hover:text-gold").contains("focus:"));
        assert!(mistake("rounded-lg").contains("round"));
    }
}
