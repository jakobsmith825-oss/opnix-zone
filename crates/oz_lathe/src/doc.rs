//! What a documented thing is. Nothing a maker of games can use exists without its line of
//! explanation: the macros that declare properties, signals and functions ask for one.

use crate::value::Value;

/// One property of a kind of node: what the inspector shows, files keep and scripts read.
pub struct Prop {
    /// Its name, in the inspector and in scripts.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// What it can hold.
    pub sort: Sort,
    /// What it is unless somebody changes it.
    pub usual: fn() -> Value,
}

/// What a property can hold, and how it is edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// On or off.
    Flag,
    /// A number: lowest, highest, and one step of the slider.
    Number(f32, f32, f32),
    /// Three numbers.
    Vec,
    /// Red, green and blue, each 0 to 1.
    Color,
    /// Words.
    Text,
    /// One of these words.
    Pick(&'static [&'static str]),
    /// The name of one of the project's things.
    Of(Shelf),
    /// The name of another node in the scene.
    Node,
    /// Places, one after another.
    Points,
    /// The filled cells of a grid.
    Cells,
}

impl Sort {
    /// What scripts and the manual call it.
    pub fn word(self) -> String {
        match self {
            Sort::Flag => "boolean".into(),
            Sort::Number(..) => "number".into(),
            Sort::Vec => "vector".into(),
            Sort::Color => "color".into(),
            Sort::Text => "string".into(),
            Sort::Pick(of) => of.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(" | "),
            Sort::Of(shelf) => format!("name of a {}", shelf.one()),
            Sort::Node => "name of a node".into(),
            Sort::Points => "{vector}".into(),
            Sort::Cells => "cells".into(),
        }
    }
}

/// The shelves of a project: what can be made besides nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Shelf {
    /// Trees of nodes.
    Scenes,
    /// Luau.
    Scripts,
    /// Things in 3D.
    Models,
    /// Pictures of pixels.
    Sprites,
    /// Short sounds.
    Sounds,
    /// Music.
    Songs,
    /// What grids are laid with.
    Tiles,
}

impl Shelf {
    /// All of them, in the order they are listed.
    pub const ALL: [Shelf; 7] = [Shelf::Scenes, Shelf::Scripts, Shelf::Models, Shelf::Sprites, Shelf::Sounds, Shelf::Songs, Shelf::Tiles];
    /// The folder it is kept in, and its name on the screen.
    pub fn folder(self) -> &'static str {
        ["scenes", "scripts", "models", "sprites", "sounds", "songs", "tiles"][self as usize]
    }
    /// One thing on it.
    pub fn one(self) -> &'static str {
        ["scene", "script", "model", "sprite", "sound", "song", "tile set"][self as usize]
    }
}

/// Something that happens to a node. A function of the same name in its script is called.
pub struct Signal {
    /// Its name.
    pub name: &'static str,
    /// When it happens.
    pub about: &'static str,
    /// What is told with it: a name and a type each.
    pub args: &'static [(&'static str, &'static str)],
}

/// A function scripts can call.
pub struct Deed {
    /// Whose it is: `world`, `sound`, a kind of node, or nothing for one that stands alone.
    pub home: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does. The first line says it all; the rest may show an example.
    pub about: &'static str,
    /// What it takes: a name and a type each.
    pub args: Vec<(&'static str, String)>,
    /// The type of what it gives back; empty for nothing.
    pub gives: String,
    /// Written `home:name()`, on one thing, rather than `home.name()`.
    pub method: bool,
}

impl Deed {
    /// How it is written: `world.spawn(scene: string, at: vector?): Node`.
    pub fn line(&self) -> String {
        let args = self.args.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ");
        let dot = if self.home.is_empty() { "" } else if self.method { ":" } else { "." };
        let home = if self.method { self.home.to_lowercase() } else { self.home.into() };
        let gives = if self.gives.is_empty() { String::new() } else { format!(": {}", self.gives) };
        format!("{home}{dot}{}({args}){gives}", self.name)
    }
    /// Its first line.
    pub fn brief(&self) -> &'static str {
        self.about.lines().next().unwrap_or("").trim()
    }
}

/// A Rust type that scripts know under a name of theirs. The manual gets its types from here, so
/// they are what the compiler checked and not what somebody wrote down.
pub trait Word {
    /// That name.
    fn word() -> String;
}

macro_rules! word {
    ($($t:ty => $w:literal),* $(,)?) => { $(impl Word for $t { fn word() -> String { $w.into() } })* };
}

word!(() => "", (f32, f32) => "(number, number)", bool => "boolean", f32 => "number", f64 => "number", i32 => "number", u32 => "number", usize => "number", String => "string", mlua::Function => "function", mlua::Table => "table", mlua::Value => "any", mlua::MultiValue => "...any");

impl<T: Word> Word for Option<T> {
    fn word() -> String {
        format!("{}?", T::word())
    }
}

impl<T: Word> Word for Vec<T> {
    fn word() -> String {
        format!("{{{}}}", T::word())
    }
}

/// Declares properties. Each needs a `///` line, a sort and a usual value.
#[macro_export]
macro_rules! props {
    ($($(#[doc = $about:literal])+ $name:ident: $sort:expr => $usual:expr),* $(,)?) => {
        &[$($crate::doc::Prop { name: stringify!($name), about: concat!($($about, "\n"),+).trim_ascii(), sort: $sort, usual: || $crate::value::Value::from($usual) }),*]
    };
}

/// Declares signals. Each needs a `///` line.
#[macro_export]
macro_rules! signals {
    ($($(#[doc = $about:literal])+ $name:ident($($arg:ident: $t:literal),*)),* $(,)?) => {
        &[$($crate::doc::Signal { name: stringify!($name), about: concat!($($about, "\n"),+).trim_ascii(), args: &[$((stringify!($arg), $t)),*] }),*]
    };
}
