//! The few things the shelf remembers.

use crate::games::GAMES;
use bevy::prelude::*;
use std::{fs, path::PathBuf};

pub const LOUDEST: u8 = 10;

#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// 0 to [`LOUDEST`].
    pub volume: u8,
    pub fullscreen: bool,
    /// The game played last, in front when the shelf opens.
    pub last: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self { volume: 6, fullscreen: false, last: 0 }
    }
}

fn path() -> Option<PathBuf> {
    oz_client::settings::config_dir().map(|dir| dir.join("launcher.txt"))
}

impl Settings {
    pub fn load() -> Self {
        path().and_then(|p| fs::read_to_string(p).ok()).map_or_else(Self::default, |text| Self::parse(&text))
    }

    /// Anything missing or odd in the file keeps its default.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "volume" => s.volume = value.parse().unwrap_or(s.volume).min(LOUDEST),
                "fullscreen" => s.fullscreen = value == "true",
                "last" => s.last = GAMES.iter().position(|g| g.id == value).unwrap_or(s.last),
                _ => {}
            }
        }
        s
    }

    fn text(&self) -> String {
        format!("volume={}\nfullscreen={}\nlast={}\n", self.volume, self.fullscreen, GAMES[self.last].id)
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        // Written beside it and moved into place, so a crash never leaves half a file.
        let part = path.with_extension("part");
        let done = path.parent().is_none_or(|dir| fs::create_dir_all(dir).is_ok()) && fs::write(&part, self.text()).is_ok() && fs::rename(&part, &path).is_ok();
        if !done {
            warn!("could not save {}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_their_file_and_bad_ones_do_no_harm() {
        let s = Settings { volume: 2, fullscreen: true, last: GAMES.len() - 1 };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("volume=lots\nlast=chess\nnonsense"), Settings::default());
        assert_eq!(Settings::parse("volume=99").volume, LOUDEST);
    }
}
