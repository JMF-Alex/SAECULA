//! Map files: `maps/<name>.map` next to the game, postcard-encoded and validated on load.

use std::path::PathBuf;

use saecula_world::MapFile;

/// Bumped when the file layout changes; older files are refused instead of misread.
const FORMAT: u16 = 1;
const EXT: &str = "map";

pub fn dir() -> PathBuf {
    crate::platform::config::base_dir().join("maps")
}

/// A map name is a file name: letters, digits, spaces, `-` and `_` only (no paths).
pub fn valid_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n.len() <= 40 && n.chars().all(|c| c.is_alphanumeric() || " -_".contains(c))
}

/// Saved map names, sorted.
pub fn list() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXT))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .filter(|n| valid_name(n))
        .collect();
    names.sort();
    names
}

pub fn save(name: &str, file: &MapFile) -> Result<(), String> {
    if !valid_name(name) {
        return Err("name the map with letters, digits, spaces, - or _".to_owned());
    }
    let bytes = encode(file)?;
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    std::fs::write(dir().join(format!("{}.{EXT}", name.trim())), bytes).map_err(|e| e.to_string())
}

pub fn open(name: &str) -> Result<MapFile, String> {
    if !valid_name(name) {
        return Err(format!("no map named {name:?}"));
    }
    let bytes = std::fs::read(dir().join(format!("{}.{EXT}", name.trim())))
        .map_err(|e| format!("could not open map {name:?}: {e}"))?;
    decode(&bytes)
}

pub fn encode(file: &MapFile) -> Result<Vec<u8>, String> {
    postcard::to_stdvec(&(FORMAT, file)).map_err(|e| e.to_string())
}

/// Parses and validates untrusted bytes.
pub fn decode(bytes: &[u8]) -> Result<MapFile, String> {
    let (format, file): (u16, MapFile) =
        postcard::from_bytes(bytes).map_err(|_| "the map file is damaged".to_owned())?;
    if format != FORMAT {
        return Err("the map is from another version of SAECULA".to_owned());
    }
    file.validate()?;
    Ok(file)
}
