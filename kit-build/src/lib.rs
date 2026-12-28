//! Runs on the Mac while a game is built: turns the `assets` folder into data the console reads directly.
mod audio;
mod letters;
mod model;
mod pixels;
use std::{
    collections::BTreeMap,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

pub use letters::fonts;

/// Everything in `assets/` becomes a name: `ship.png` is `SHIP`, `hit.wav` is `HIT`.
pub fn assets() {
    if let Err(problem) = convert(Path::new("assets")) {
        println!("cargo::error={problem}");
        std::process::exit(1);
    }
}

pub(crate) fn out() -> PathBuf {
    PathBuf::from(std::env::var("OUT_DIR").unwrap())
}
pub(crate) type Result<T> = std::result::Result<T, String>;

/// A constant with bytes from a file, at an address the graphics and sound chips can read.
pub(crate) fn data(code: &mut String, name: &str, bytes: &[u8]) {
    fs::write(out().join(format!("{name}.bin")), bytes).unwrap();
    writeln!(code, "static {name}: &::kit::sys::Aligned<[u8; {}]> = &::kit::sys::Aligned(*include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{name}.bin\")));", bytes.len()).unwrap();
}

fn convert(folder: &Path) -> Result<()> {
    println!("cargo::rerun-if-changed=assets");
    let mut code = String::new();
    let mut names: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut files: Vec<PathBuf> =
        fs::read_dir(folder).map(|d| d.filter_map(|f| Some(f.ok()?.path())).collect()).unwrap_or_default();
    files.sort();
    let mut pictures = Vec::new();
    let mut icon = false;
    for file in &files {
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        let kind = file.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        if stem.starts_with('.') || kind == "mtl" || file.is_dir() {
            continue;
        }
        let name: String =
            stem.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(format!(
                "{} cannot be a name in the game, because it starts with a digit. Rename the file",
                file.display()
            ));
        }
        if let Some(other) = names.insert(name.clone(), file.clone()) {
            return Err(format!(
                "{} and {} would both be called {name}. Rename one of them",
                other.display(),
                file.display()
            ));
        }
        match kind.as_str() {
            "png" if name == "ICON" => {
                let p = pixels::read(file)?;
                if (p.width, p.height) != (32, 32) {
                    return Err(format!(
                        "{} must be 32×32: it is the picture on the memory card screen",
                        file.display()
                    ));
                }
                data(&mut code, "ICON_DATA", &pixels::encode(&p, pixels::RGB5A3));
                icon = true;
            }
            "png" => pictures.push((name, pixels::read(file)?)),
            "wav" => audio::wav(&mut code, &name, file)?,
            "obj" => model::obj(&mut code, &name, file)?,
            "txt" | "csv" => {
                writeln!(code, "pub static {name}: &str = include_str!({:?});", file.canonicalize().unwrap()).unwrap()
            }
            _ => {
                let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
                data(&mut code, &format!("{name}_DATA"), &bytes);
                writeln!(code, "pub static {name}: &[u8] = &{name}_DATA.0;").unwrap();
            }
        }
    }
    pixels::pack(&mut code, pictures)?;
    writeln!(code, "pub static CARD_ICON: Option<&[u8]> = {};", if icon { "Some(&ICON_DATA.0)" } else { "None" })
        .unwrap();
    fs::write(out().join("assets.rs"), code).map_err(|e| e.to_string())
}
