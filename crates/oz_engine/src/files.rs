//! Where a game keeps what is the user's.

use std::path::PathBuf;

/// The engine's folder in the user's config directory. A game with files of its own puts them in
/// a folder in it.
pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .map(|dir| dir.join("opnix-zone"))
}
