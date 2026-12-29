//! Maps and rule sets kept on this machine: one small text file each, in `forge/` and
//! `variants/` inside the game's config folder, so they can be backed up or sent to a friend.

use bevy::prelude::*;
use oz_core::forge::{ForgeMap, file, starters::starters};
use oz_sim::custom::Variant;
use std::{fs, io, path::PathBuf};

/// Where the map being built goes by itself, so a crash or a hasty exit loses nothing.
const LAST: &str = "_last";
/// More files than this are not listed.
const MOST: usize = 200;

/// Everything there is to choose from.
#[derive(Resource, Default)]
pub struct Library {
    pub maps: Vec<Saved>,
    pub variants: Vec<Variant>,
}

/// A map that can be opened.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub map: ForgeMap,
    pub from: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Kept by itself when the last session ended.
    LastTime,
    Mine,
    /// Comes with the game.
    Starter,
}

fn folder(name: &str) -> Option<PathBuf> {
    Some(crate::settings::config_dir()?.join(name))
}

/// A file name for a title: small letters and digits only, so no name leads anywhere else.
fn file_name(title: &str) -> String {
    title.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect()
}

/// Writes next to the old file first, so a full disk never costs the last good copy.
fn write(folder_name: &str, title: &str, ending: &str, text: &str) -> io::Result<()> {
    let dir = folder(folder_name).ok_or_else(|| io::Error::other("no settings folder"))?;
    fs::create_dir_all(&dir)?;
    let part = dir.join(format!("{title}.part"));
    fs::write(&part, text)?;
    fs::rename(part, dir.join(format!("{title}.{ending}")))
}

/// Every file of a kind, newest first.
fn read(folder_name: &str, ending: &str) -> Vec<(String, String)> {
    let Some(entries) = folder(folder_name).and_then(|dir| fs::read_dir(dir).ok()) else { return Vec::new() };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == ending))
        .map(|p| (fs::metadata(&p).and_then(|m| m.modified()).ok(), p))
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files.into_iter().take(MOST).filter_map(|(_, p)| Some((p.file_stem()?.to_str()?.to_string(), fs::read_to_string(&p).ok()?))).collect()
}

impl Library {
    pub fn read() -> Self {
        let mut library = Self::default();
        library.refresh();
        library
    }

    /// Reads the folders again.
    pub fn refresh(&mut self) {
        self.maps.clear();
        for (name, text) in read("forge", "map") {
            let Some(map) = file::read(&text) else { continue };
            if name == LAST {
                self.maps.insert(0, Saved { map, from: Source::LastTime });
            } else {
                self.maps.push(Saved { map, from: Source::Mine });
            }
        }
        self.maps.extend(starters().into_iter().map(|map| Saved { map, from: Source::Starter }));
        self.variants = read("variants", "rules").into_iter().filter(|(name, _)| name != LAST).filter_map(|(_, text)| Variant::from_text(&text)).collect();
    }

    /// Is there a saved map of this name (saving would replace it)?
    pub fn has_map(&self, name: &str) -> bool {
        self.maps.iter().any(|s| s.from == Source::Mine && file_name(&s.map.name) == file_name(name))
    }

    pub fn save_map(&mut self, map: &ForgeMap) -> io::Result<()> {
        write("forge", &file_name(&map.name), "map", &file::write(map))?;
        self.refresh();
        Ok(())
    }

    pub fn delete_map(&mut self, name: &str) {
        if let Some(dir) = folder("forge") {
            let _ = fs::remove_file(dir.join(format!("{}.map", file_name(name))));
        }
        self.refresh();
    }

    pub fn save_variant(&mut self, variant: &Variant) -> io::Result<()> {
        write("variants", &file_name(&variant.name), "rules", &variant.to_text())?;
        self.refresh();
        Ok(())
    }

    pub fn delete_variant(&mut self, name: &str) {
        if let Some(dir) = folder("variants") {
            let _ = fs::remove_file(dir.join(format!("{}.rules", file_name(name))));
        }
        self.refresh();
    }
}

/// Keeps the map being built, whatever happens next.
pub fn keep_last(map: &ForgeMap) {
    if !map.objects.is_empty()
        && let Err(error) = write("forge", LAST, "map", &file::write(map))
    {
        warn!("could not keep the map: {error}");
    }
}

/// The rules last played with, for the next custom game from the main menu.
pub fn keep_variant(variant: &Variant) {
    if let Err(error) = write("variants", LAST, "rules", &variant.to_text()) {
        warn!("could not keep the rules: {error}");
    }
}

pub fn last_variant() -> Option<Variant> {
    let text = fs::read_to_string(folder("variants")?.join(format!("{LAST}.rules"))).ok()?;
    Variant::from_text(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_title_leaves_the_folder() {
        assert_eq!(file_name("MY MAP #2"), "my-map--2");
        assert_eq!(file_name("../../ETC"), "------etc");
        // (`_last` cannot be made from a title, so no saved map is mistaken for it.)
        assert_ne!(file_name("_LAST"), LAST);
    }
}
