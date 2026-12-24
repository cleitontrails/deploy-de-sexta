//! The file where the options are kept between sessions.

use crate::prelude::*;
use std::path::{Path, PathBuf};

const FILE: &str = "deploy-de-sexta-rust/settings.cfg";

/// None when the system tells no folder for it.
pub fn settings_path() -> Option<PathBuf> {
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        return settings_file(folder("APPDATA"), None);
    }
    settings_file(folder("XDG_CONFIG_HOME"), folder("HOME"))
}

/// Only whole paths count, as the XDG specification asks: a relative one would depend on where the
/// game was opened from.
pub fn settings_file(config: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let whole = |p: &PathBuf| p.is_absolute();
    match config.filter(whole) {
        Some(config) => Some(config.join(FILE)),
        None => home.filter(whole).map(|home| home.join(".config").join(FILE)),
    }
}

/// Without the file, or with a damaged one, the defaults.
pub fn load_settings(path: &Path) -> Settings {
    std::fs::read_to_string(path).map(|text| Settings::parse(&text)).unwrap_or_default()
}

/// Written apart and then renamed, so that a crash never leaves half a file.
pub fn write_settings(path: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("new");
    std::fs::write(&draft, s.format())?;
    std::fs::rename(&draft, path)
}
