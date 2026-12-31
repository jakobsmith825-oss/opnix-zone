//! A whole game as data, and the folder it is kept in: one readable file for each scene, model,
//! sound and script, so that other editors and version control get on with it.

use crate::{assets::{Model, Song, Sound, Sprite, Tiles}, doc::Shelf, kinds::Kind, scene::{Id, Node, Place, Scene, Spot, degrees}};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeMap, fs, io, path::Path};

/// Goes up when files of before, or players with the last version, would not be understood.
pub const VERSION: u16 = 3;
/// The most buttons a game can have of its own.
pub const MOST_ACTIONS: usize = 16;

/// Something players can do with a button. They can move it to another in the settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Action {
    /// What scripts call it.
    pub id: String,
    /// What it is called on the screen.
    pub title: String,
    /// What it is good for, on the page that teaches the game.
    #[serde(default)]
    pub about: String,
    /// Up to two keys or mouse buttons, by the names in the settings: `SPACE`, `MOUSE_LEFT`.
    pub keys: Vec<String>,
    /// The controller's button: `south`, `right_trigger`... Empty: none.
    pub pad: String,
}

impl Action {
    /// One with a key and a button.
    pub fn new(id: &str, title: &str, about: &str, keys: &[&str], pad: &str) -> Self {
        Self { id: id.into(), title: title.into(), about: about.into(), keys: keys.iter().map(|k| k.to_string()).collect(), pad: pad.into() }
    }
}

/// What a game says about itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct About {
    /// The version of these files.
    pub version: u16,
    /// Its name.
    pub title: String,
    /// One line about it.
    pub tagline: String,
    /// The color of its menus, as on the screen.
    pub accent: Vec3,
    /// The most players.
    pub most: u8,
    /// The scene it begins with.
    pub start: String,
    /// The scenes that can be chosen before playing. Empty: it always begins at the start.
    #[serde(default)]
    pub levels: Vec<String>,
    /// The song of its menus.
    #[serde(default)]
    pub song: String,
    /// It has a main menu of its own: it begins at once. The usual menu comes when one leaves.
    #[serde(default)]
    pub own_menu: bool,
    /// What the buttons do.
    pub actions: Vec<Action>,
}

impl Default for About {
    fn default() -> Self {
        Self {
            version: VERSION,
            title: "MY GAME".into(),
            tagline: "MADE WITH GOS-ENGINE".into(),
            accent: Vec3::new(1.0, 0.72, 0.3),
            most: 4,
            start: "main".into(),
            levels: Vec::new(),
            song: String::new(),
            own_menu: false,
            actions: vec![
                Action::new("jump", "JUMP", "UP, AND OVER THINGS", &["SPACE"], "south"),
                Action::new("use", "USE", "WHATEVER IS IN FRONT OF YOU", &["E", "MOUSE_LEFT"], "west"),
            ],
        }
    }
}

/// Everything a game consists of.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Project {
    /// What it says about itself.
    pub about: About,
    /// Trees of nodes.
    pub scenes: BTreeMap<String, Scene>,
    /// Luau.
    pub scripts: BTreeMap<String, String>,
    /// Things in 3D.
    pub models: BTreeMap<String, Model>,
    /// Pictures of pixels.
    pub sprites: BTreeMap<String, Sprite>,
    /// Short sounds.
    pub sounds: BTreeMap<String, Sound>,
    /// Music.
    pub songs: BTreeMap<String, Song>,
    /// What grids are laid with.
    pub tiles: BTreeMap<String, Tiles>,
}

/// One thing from a shelf, in the form it has in a file.
fn write<T: Serialize>(v: &T) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Names become file names: small letters, digits and `_`.
pub fn clean(name: &str) -> String {
    let s: String = name.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).take(40).collect();
    let s = s.trim_matches('_').to_string();
    if s.is_empty() { "thing".into() } else { s }
}

impl Project {
    /// A node of a scene as it goes into the world. Another scene that is put in is there what
    /// stands on its top, with the name, the place, the groups and the variables it was given.
    pub fn made(&self, scene: &str, id: Id) -> Option<Cow<'_, Node>> {
        self.turned_into(self.scenes.get(scene)?.node(id)?, 0)
    }
    fn turned_into<'a>(&'a self, node: &'a Node, deep: usize) -> Option<Cow<'a, Node>> {
        /// A scene may have another on top, and that one another, but not without end.
        const DEEP: usize = 4;
        let Some(top) = (node.kind == Kind::Scene && deep < DEEP).then(|| self.scenes.get(node.word("scene"))?.top()).flatten() else { return Some(Cow::Borrowed(node)) };
        let mut n = self.turned_into(top, deep + 1)?.into_owned();
        let spot = n.place.upon(&Spot { at: node.place.at, turn: node.place.spin(), size: node.place.size });
        (n.id, n.parent, n.name) = (node.id, node.parent, node.name.clone());
        // (Left as it was written if there is nothing to add: a turn has many names in degrees.)
        n.place = if top.place == Place::default() { node.place } else { Place { at: spot.at, turn: degrees(spot.turn), size: spot.size } };
        n.hidden |= node.hidden;
        n.groups.extend(node.groups.iter().filter(|g| !top.groups.contains(g)).cloned());
        n.vars.extend(node.vars.iter().map(|(k, v)| (k.clone(), v.clone())));
        if !node.script.is_empty() {
            n.script.clone_from(&node.script);
        }
        Some(Cow::Owned(n))
    }
    /// Something to begin with: ground, light and somebody to walk about.
    pub fn fresh(title: &str) -> Self {
        let mut p = Project::default();
        p.about.title = title.into();
        let mut hero = Scene::new(Node::new(Kind::Walker, "Hero"));
        hero.add(1, Node::new(Kind::Robot, "Robot"));
        hero.add(1, Node::new(Kind::Camera, "Camera").with("view", "behind"));
        p.scenes.insert("hero".into(), hero);
        let mut main = Scene::new(Node::new(Kind::Group, "Main"));
        main.add(1, Node::new(Kind::Sky, "Sky"));
        main.add(1, Node::new(Kind::Solid, "Ground").put(0.0, -0.5, 0.0).with("size", [40.0, 1.0, 40.0]).with("color", "#5a9a44").with("surface", "ground"));
        main.add(1, Node::new(Kind::Start, "Player start").put(0.0, 0.1, 6.0).with("scene", "hero"));
        p.scenes.insert("main".into(), main);
        for s in crate::assets::PRESETS {
            p.sounds.insert(s.into(), Sound::preset(s, 0));
        }
        p.songs.insert("theme".into(), Song::default());
        p.about.song = "theme".into();
        p
    }

    /// The names on a shelf.
    pub fn names(&self, shelf: Shelf) -> Vec<String> {
        match shelf {
            Shelf::Scenes => self.scenes.keys().cloned().collect(),
            Shelf::Scripts => self.scripts.keys().cloned().collect(),
            Shelf::Models => self.models.keys().cloned().collect(),
            Shelf::Sprites => self.sprites.keys().cloned().collect(),
            Shelf::Sounds => self.sounds.keys().cloned().collect(),
            Shelf::Songs => self.songs.keys().cloned().collect(),
            Shelf::Tiles => self.tiles.keys().cloned().collect(),
        }
    }
    /// A name nobody has on that shelf.
    pub fn free_name(&self, shelf: Shelf, name: &str) -> String {
        let (name, taken) = (clean(name), self.names(shelf));
        if !taken.contains(&name) {
            return name;
        }
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        (2..).map(|i| format!("{stem}{i}")).find(|n| !taken.contains(n)).unwrap_or(name)
    }
    /// One thing as the text of its file.
    pub fn text(&self, shelf: Shelf, name: &str) -> Option<String> {
        match shelf {
            Shelf::Scenes => self.scenes.get(name).map(write),
            Shelf::Scripts => self.scripts.get(name).cloned(),
            Shelf::Models => self.models.get(name).map(write),
            Shelf::Sprites => self.sprites.get(name).map(write),
            Shelf::Sounds => self.sounds.get(name).map(write),
            Shelf::Songs => self.songs.get(name).map(write),
            Shelf::Tiles => self.tiles.get(name).map(write),
        }
    }
    /// Puts one thing on its shelf, from the text of its file; none takes it away. Says what is
    /// wrong with it if it cannot be read, and then changes nothing.
    pub fn put(&mut self, shelf: Shelf, name: &str, text: Option<&str>) -> Result<(), String> {
        fn read<T: for<'a> Deserialize<'a>>(all: &mut BTreeMap<String, T>, name: &str, text: Option<&str>, fix: impl Fn(T) -> T) -> Result<(), String> {
            match text {
                Some(t) => {
                    all.insert(name.into(), fix(serde_json::from_str(t).map_err(|e| e.to_string())?));
                }
                None => {
                    all.remove(name);
                }
            }
            Ok(())
        }
        match shelf {
            Shelf::Scenes => read(&mut self.scenes, name, text, Scene::sane),
            Shelf::Models => read(&mut self.models, name, text, Model::sane),
            Shelf::Sprites => read(&mut self.sprites, name, text, Sprite::sane),
            Shelf::Sounds => read(&mut self.sounds, name, text, |s| s),
            Shelf::Songs => read(&mut self.songs, name, text, Song::sane),
            Shelf::Tiles => read(&mut self.tiles, name, text, |t| t),
            Shelf::Scripts => {
                match text {
                    Some(t) => self.scripts.insert(name.into(), t.into()),
                    None => self.scripts.remove(name),
                };
                Ok(())
            }
        }
    }

    /// Made safe to use, whoever wrote it.
    pub fn sane(mut self) -> Self {
        self.scenes = self.scenes.into_iter().map(|(n, s)| (n, s.sane())).collect();
        self.songs = self.songs.into_iter().map(|(n, s)| (n, s.sane())).collect();
        self.models = self.models.into_iter().map(|(n, m)| (n, m.sane())).collect();
        self.sprites = self.sprites.into_iter().map(|(n, s)| (n, s.sane())).collect();
        self.about.actions.truncate(MOST_ACTIONS);
        self.about.most = self.about.most.clamp(1, 8);
        self.dress();
        self
    }

    /// Gives every sheet of a model the sprite it names.
    pub fn dress(&mut self) {
        for p in self.models.values_mut().flat_map(|m| &mut m.parts).filter(|p| !p.sprite.is_empty()) {
            let sprite = self.sprites.get(&p.sprite);
            if p.look.as_deref() != sprite {
                p.look = sprite.cloned().map(std::sync::Arc::new);
            }
        }
    }

    /// Reads a project's folder. What cannot be read is left out and said.
    pub fn load(folder: &Path) -> io::Result<(Self, Vec<String>)> {
        let about = fs::read_to_string(folder.join("game.json"))?;
        let mut p = Project { about: serde_json::from_str(&about).map_err(io::Error::other)?, ..Self::default() };
        let mut wrong = Vec::new();
        for shelf in Shelf::ALL {
            let ending = if shelf == Shelf::Scripts { "luau" } else { "json" };
            let Ok(files) = fs::read_dir(folder.join(shelf.folder())) else { continue };
            for file in files.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == ending)) {
                let name = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let read = fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|t| p.put(shelf, &name, Some(&t)));
                if let Err(e) = read {
                    wrong.push(format!("{}/{name}: {e}", shelf.folder()));
                }
            }
        }
        Ok((p.sane(), wrong))
    }

    /// Writes a project's folder: only the files that are different, each replaced whole.
    pub fn save(&self, folder: &Path) -> io::Result<()> {
        let put = |path: &Path, text: &str| -> io::Result<()> {
            if fs::read_to_string(path).is_ok_and(|was| was == text) {
                return Ok(());
            }
            let part = path.with_extension("part");
            fs::write(&part, text)?;
            fs::rename(&part, path)
        };
        fs::create_dir_all(folder)?;
        for shelf in Shelf::ALL {
            let dir = folder.join(shelf.folder());
            let names = self.names(shelf);
            if names.is_empty() && !dir.exists() {
                continue;
            }
            fs::create_dir_all(&dir)?;
            let ending = if shelf == Shelf::Scripts { "luau" } else { "json" };
            for name in &names {
                put(&dir.join(format!("{name}.{ending}")), &self.text(shelf, name).unwrap_or_default())?;
            }
            // What was taken away goes; what is none of ours stays, and so does what could not be
            // read: somebody may still want to mend it.
            let readable = |file: &Path| fs::read_to_string(file).is_ok_and(|t| Self::default().put(shelf, "file", Some(&t)).is_ok());
            for file in fs::read_dir(&dir)?.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == ending)) {
                if file.file_stem().is_some_and(|n| !names.contains(&n.to_string_lossy().into_owned())) && readable(&file) {
                    fs::remove_file(file)?;
                }
            }
        }
        put(&folder.join("game.json"), &write(&self.about))
    }

    /// All of it in one short piece: for a friend, or for a file.
    pub fn pack(&self) -> Vec<u8> {
        let mut out = b"GOSEN1".to_vec();
        out.extend(miniz_oxide::deflate::compress_to_vec(&serde_json::to_vec(self).unwrap_or_default(), 8));
        out
    }
    /// And back; nothing if that is not one. It may come from anybody.
    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        const MOST_BYTES: usize = 64 << 20;
        let plain = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes.strip_prefix(b"GOSEN1").or_else(|| bytes.strip_prefix(b"LATHE1"))?, MOST_BYTES).ok()?;
        Some(serde_json::from_slice::<Self>(&plain).ok()?.sane())
    }

    /// The tiles of a grid.
    pub fn tiles_of(&self, name: &str) -> &Tiles {
        static USUAL: std::sync::LazyLock<Tiles> = std::sync::LazyLock::new(Tiles::default);
        self.tiles.get(name).unwrap_or(&USUAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_comes_back_from_its_folder_and_from_one_piece() {
        let mut p = Project::fresh("TRY");
        p.scripts.insert("a".into(), "print(1)".into());
        p.sprites.insert("s".into(), Sprite::default());
        let dir = std::env::temp_dir().join(format!("gos-engine-{}", std::process::id()));
        p.save(&dir).unwrap();
        let (back, wrong) = Project::load(&dir).unwrap();
        assert_eq!((&back, wrong.len()), (&p, 0));
        p.scripts.clear();
        p.save(&dir).unwrap();
        assert!(Project::load(&dir).unwrap().0.scripts.is_empty(), "what is taken away is gone");
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(Project::unpack(&p.pack()), Some(p.clone()));
        assert!(Project::unpack(&p.pack()[..40]).is_none() && Project::unpack(b"hello").is_none());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_said_and_left_alone() {
        let p = Project::fresh("TRY");
        let dir = std::env::temp_dir().join(format!("gos-engine-broken-{}", std::process::id()));
        p.save(&dir).unwrap();
        let broken = dir.join(Shelf::Models.folder()).join("mine.json");
        fs::create_dir_all(broken.parent().unwrap()).unwrap();
        fs::write(&broken, "{ half of it").unwrap();
        let (back, wrong) = Project::load(&dir).unwrap();
        assert_eq!(wrong.len(), 1);
        back.save(&dir).unwrap();
        assert_eq!(fs::read_to_string(&broken).unwrap(), "{ half of it");
        fs::remove_dir_all(&dir).unwrap();
    }
}
