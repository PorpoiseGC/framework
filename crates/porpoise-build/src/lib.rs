//! Turns the `assets` folder of a game into data that the console reads directly. It runs on your computer, from the `build.rs` of the game.
mod audio;
mod environment;
mod letters;
mod model;
mod obj;
mod own;
mod pack;
mod picture;
#[doc(hidden)] // for a test in porpoise, which checks that no visible piece is left out
pub mod pieces;
mod sheet;
mod texture;
mod track;

pub use audio::Sound;
pub use environment::environment;
pub use letters::fonts;
pub use model::{Geometry, Triangle};
pub use own::{Assets, Format, Letter, Texture};
pub use pack::{Packed, pack_samples};
pub use track::write_track;

use picture::Picture;
use std::{
    collections::BTreeMap,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

pub(crate) type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FOR_CHIPS: usize = 32; // bytes in a line, as the graphics and sound chips read memory

/// Gives every file in the folder `assets` a name in your game: `ship.png` is `SHIP`, and `hit.wav` is `HIT`. Call it in your `build.rs`. If a file is wrong, stops the build with a message.
pub fn assets() {
    assets_with(|_| Ok(()));
}

/// Adds the files in the folder `assets`, and then calls `make` to add what your `build.rs` calculates. If `make` returns an error, stops the build and shows it.
pub fn assets_with(make: impl FnOnce(&mut Assets) -> std::result::Result<(), Box<dyn std::error::Error>>) {
    println!("cargo::rerun-if-changed=assets");
    let code = convert(Path::new("assets")).and_then(|code| {
        let mut assets = Assets { code };
        make(&mut assets)?;
        Ok(fs::write(out().join("assets.rs"), assets.code)?)
    });
    if let Err(problem) = code {
        println!("cargo::error={problem}");
        std::process::exit(1);
    }
}

fn convert(folder: &Path) -> Result<String> {
    let mut code = String::new();
    let mut pictures = Vec::new();
    let mut icon = "None";
    for (name, file) in named_files(folder)? {
        let kind = file.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        match kind.as_str() {
            "png" if name == "ICON" => {
                write_icon(&mut code, &file)?;
                icon = "Some(&ICON_DATA.0)";
            }
            "png" => pictures.push((name, picture::read(&file)?)),
            "wav" => audio::write_wav(&mut code, &name, &file)?,
            "obj" => model::write_obj(&mut code, &name, &file)?,
            "txt" | "csv" | "html" => {
                writeln!(code, "pub static {name}: &str = include_str!({:?});", file.canonicalize()?)?;
            }
            _ => {
                data(&mut code, &format!("{name}_DATA"), &fs::read(&file)?)?;
                writeln!(code, "pub static {name}: &[u8] = &{name}_DATA.0;")?;
            }
        }
    }
    sheet::write_pictures(&mut code, pictures)?;
    writeln!(code, "pub static CARD_ICON: Option<&[u8]> = {icon};")?;
    Ok(code)
}

/// Returns the files with their names in the game, in the order of the names. A game without the folder has none.
fn named_files(folder: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut names: BTreeMap<String, PathBuf> = BTreeMap::new();
    let files = fs::read_dir(folder).into_iter().flatten().filter_map(|entry| Some(entry.ok()?.path()));
    for file in files.filter(|file| !file.is_dir()) {
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        if stem.starts_with('.') || file.extension().is_some_and(|kind| kind == "mtl") {
            continue;
        }
        let name = stem.replace(|c: char| !c.is_ascii_alphanumeric(), "_").to_ascii_uppercase();
        let shown = file.display();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            let why = "cannot be a name in the game, because it starts with a digit. Rename the file";
            return Err(format!("{shown} {why}").into());
        }
        if let Some(other) = names.get(&name) {
            let other = other.display();
            return Err(format!("{other} and {shown} would both have the name {name}. Rename one of them").into());
        }
        names.insert(name, file);
    }
    Ok(names)
}

fn write_icon(code: &mut String, file: &Path) -> Result<()> {
    let picture: Picture = picture::read(file)?;
    if (picture.width, picture.height) != (32, 32) {
        return Err(format!("{} must be 32×32. It is the icon of your save file", file.display()).into());
    }
    data(code, "ICON_DATA", &texture::encode(&picture, texture::Format::Rgb5a3))
}

pub(crate) fn out() -> PathBuf {
    PathBuf::from(std::env::var("OUT_DIR").expect("call this function from a build.rs"))
}

/// Writes a constant with these bytes, at an address that the chips can read.
pub(crate) fn data(code: &mut String, name: &str, bytes: &[u8]) -> Result<()> {
    fs::write(out().join(format!("{name}.bin")), bytes)?;
    let size = bytes.len();
    writeln!(
        code,
        "static {name}: &::porpoise::sys::Aligned<[u8; {size}]> = \
         &::porpoise::sys::Aligned(*include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{name}.bin\")));"
    )?;
    Ok(())
}

/// Fills the last line with zeros, which the chips skip.
pub(crate) fn pad(bytes: &mut Vec<u8>) {
    bytes.resize(bytes.len().next_multiple_of(FOR_CHIPS), 0);
}
