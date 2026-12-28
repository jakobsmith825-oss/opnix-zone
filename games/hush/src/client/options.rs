//! What a player can change, and the file it is kept in.

use crate::sim::menu::{Row, Shape, Tone, View};
use bevy::prelude::*;
use oz_input::{Action, ActionMap, Bind, Devices, map::Slot};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Do {
    North, South, West, East, Sprint, Light, Heavy, Block, Dodge, Act, Cast, Item, Swap, Lamp, Lock, SpellNext, SpellBack, ItemNext, Pack, Map, Pause,
}

const fn k(key: KeyCode) -> Option<Bind> {
    Some(Bind::Key(key))
}
const fn m(button: MouseButton) -> Option<Bind> {
    Some(Bind::Mouse(button))
}
const fn p(button: GamepadButton) -> Option<Bind> {
    Some(Bind::Pad(button))
}

impl Action for Do {
    #[rustfmt::skip]
    fn all() -> &'static [Self] {
        &[
            Do::North, Do::South, Do::West, Do::East, Do::Sprint, Do::Light, Do::Heavy, Do::Block, Do::Dodge, Do::Act, Do::Cast, Do::Item, Do::Swap,
            Do::Lamp, Do::Lock, Do::SpellNext, Do::SpellBack, Do::ItemNext, Do::Pack, Do::Map, Do::Pause,
        ]
    }
    fn id(self) -> &'static str {
        [
            "north", "south", "west", "east", "sprint", "light", "heavy", "block", "dodge", "act", "cast", "item", "swap", "lamp", "lock", "spell_next",
            "spell_back", "item_next", "pack", "map", "pause",
        ][self as usize]
    }
    fn title(self) -> &'static str {
        [
            "WALK FORWARD", "WALK BACK", "STEP LEFT", "STEP RIGHT", "RUN", "STRIKE", "HEAVY STRIKE", "BLOCK", "DODGE", "USE, OPEN, SPEAK", "CAST THE SPELL",
            "USE THE THING READY", "OTHER WEAPON", "LAMP", "LOCK ON", "NEXT SPELL", "LAST SPELL", "NEXT THING", "PACK", "MAP", "PAUSE",
        ][self as usize]
    }
    fn defaults(self) -> [Option<Bind>; 2] {
        use GamepadButton as G;
        use KeyCode as K;
        match self {
            Do::North => [k(K::KeyW), None],
            Do::South => [k(K::KeyS), None],
            Do::West => [k(K::KeyA), None],
            Do::East => [k(K::KeyD), None],
            Do::Sprint => [k(K::ShiftLeft), p(G::LeftThumb)],
            Do::Light => [m(MouseButton::Left), p(G::RightTrigger)],
            Do::Heavy => [k(K::KeyR), p(G::RightTrigger2)],
            Do::Block => [m(MouseButton::Right), p(G::LeftTrigger)],
            Do::Dodge => [k(K::Space), p(G::East)],
            Do::Act => [k(K::KeyE), p(G::South)],
            Do::Cast => [k(K::KeyQ), p(G::LeftTrigger2)],
            Do::Item => [k(K::KeyF), p(G::West)],
            Do::Swap => [k(K::KeyX), p(G::North)],
            Do::Lamp => [k(K::KeyL), p(G::DPadUp)],
            Do::Lock => [m(MouseButton::Middle), p(G::RightThumb)],
            Do::SpellNext => [k(K::Digit2), p(G::DPadRight)],
            Do::SpellBack => [k(K::Digit1), p(G::DPadLeft)],
            Do::ItemNext => [k(K::KeyG), p(G::DPadDown)],
            Do::Pack => [k(K::Tab), p(G::Select)],
            Do::Map => [k(K::KeyM), None],
            Do::Pause => [k(K::Escape), p(G::Start)],
        }
    }
}

#[derive(Resource, Clone, Debug)]
pub struct Options {
    pub volume: u8,
    pub music: u8,
    pub fov: u8,
    /// Rows of pixels the world is drawn in; 0 is as many as the window has.
    pub rows: u16,
    pub dither: bool,
    pub shadows: bool,
    pub shake: u8,
    pub numbers: bool,
    pub mouse: u8,
    pub stick: u8,
    pub deadzone: u8,
    pub invert: bool,
    pub rumble: u8,
    pub full: bool,
    pub vsync: bool,
    pub binds: ActionMap<Do>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            volume: 80, music: 60, fov: 78, rows: 240, dither: true, shadows: true, shake: 100, numbers: true, mouse: 50, stick: 50, deadzone: 14, invert: false, rumble: 100,
            full: false, vsync: true, binds: ActionMap::default(),
        }
    }
}

/// Where delvers and settings live.
pub fn home() -> PathBuf {
    if let Some(dir) = std::env::var_os("HUSH_HOME") {
        return dir.into();
    }
    oz_client::settings::config_dir().map_or_else(|| PathBuf::from("hush-saves"), |dir| dir.join("hush"))
}

const ROWS: [u16; 5] = [240, 360, 480, 720, 0];

impl Options {
    fn file() -> PathBuf {
        home().join("options.txt")
    }

    pub fn load() -> Self {
        let mut o = Self::default();
        let Ok(text) = std::fs::read_to_string(Self::file()) else { return o };
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let (key, value) = (key.trim(), value.trim());
            let small = |old: u8, low: u8, high: u8| value.parse::<u8>().map_or(old, |v| v.clamp(low, high));
            let yes = value == "true";
            match key {
                "volume" => o.volume = small(o.volume, 0, 100),
                "music" => o.music = small(o.music, 0, 100),
                "fov" => o.fov = small(o.fov, 60, 110),
                "rows" => o.rows = value.parse().ok().filter(|v| ROWS.contains(v)).unwrap_or(o.rows),
                "dither" => o.dither = yes,
                "shadows" => o.shadows = yes,
                "shake" => o.shake = small(o.shake, 0, 100),
                "numbers" => o.numbers = yes,
                "mouse" => o.mouse = small(o.mouse, 5, 200),
                "stick" => o.stick = small(o.stick, 5, 200),
                "deadzone" => o.deadzone = small(o.deadzone, 2, 40),
                "invert" => o.invert = yes,
                "rumble" => o.rumble = small(o.rumble, 0, 100),
                "full" => o.full = yes,
                "vsync" => o.vsync = yes,
                _ => o.binds.load_line(key, value),
            }
        }
        o
    }

    pub fn save(&self) {
        let o = self;
        let text = format!(
            "volume={}\nmusic={}\nfov={}\nrows={}\ndither={}\nshadows={}\nshake={}\nnumbers={}\nmouse={}\nstick={}\ndeadzone={}\ninvert={}\nrumble={}\nfull={}\nvsync={}\n{}",
            o.volume, o.music, o.fov, o.rows, o.dither, o.shadows, o.shake, o.numbers, o.mouse, o.stick, o.deadzone, o.invert, o.rumble, o.full, o.vsync, o.binds.save_lines(),
        );
        let path = Self::file();
        let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&path, text));
        if let Err(error) = written {
            warn!("Could not keep the settings: {error}");
        }
    }

    fn rows_of_settings(&self) -> Vec<(&'static str, String)> {
        let yes = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        vec![
            ("SOUND", self.volume.to_string()), ("MUSIC", self.music.to_string()), ("VIEW, DEGREES", self.fov.to_string()),
            ("PIXELS, TOP TO BOTTOM", if self.rows == 0 { "ALL OF THEM".into() } else { self.rows.to_string() }), ("DITHER", yes(self.dither)), ("LAMP SHADOWS", yes(self.shadows)),
            ("SHAKE", self.shake.to_string()), ("NUMBERS ON HITS", yes(self.numbers)), ("MOUSE SPEED", self.mouse.to_string()), ("STICK SPEED", self.stick.to_string()),
            ("STICK DEAD ZONE", self.deadzone.to_string()), ("UP IS DOWN", yes(self.invert)), ("RUMBLE", self.rumble.to_string()), ("WHOLE SCREEN", yes(self.full)), ("WAIT FOR THE SCREEN", yes(self.vsync)),
            ("BUTTONS", String::new()),
        ]
    }

    /// Turns one setting one notch.
    fn turn(&mut self, at: usize, way: i32) {
        let notch = |v: u8, by: i32, low: i32, high: i32| (i32::from(v) + way * by).clamp(low, high) as u8;
        match at {
            0 => self.volume = notch(self.volume, 10, 0, 100),
            1 => self.music = notch(self.music, 10, 0, 100),
            2 => self.fov = notch(self.fov, 2, 60, 110),
            3 => {
                let now = ROWS.iter().position(|r| *r == self.rows).unwrap_or(1) as i32;
                self.rows = ROWS[(now + way).rem_euclid(ROWS.len() as i32) as usize];
            }
            4 => self.dither = !self.dither,
            5 => self.shadows = !self.shadows,
            6 => self.shake = notch(self.shake, 10, 0, 100),
            7 => self.numbers = !self.numbers,
            8 => self.mouse = notch(self.mouse, 5, 5, 200),
            9 => self.stick = notch(self.stick, 5, 5, 200),
            10 => self.deadzone = notch(self.deadzone, 2, 2, 40),
            11 => self.invert = !self.invert,
            12 => self.rumble = notch(self.rumble, 10, 0, 100),
            13 => self.full = !self.full,
            _ => self.vsync = !self.vsync,
        }
    }
}

/// The settings pages, drawn like every other page.
#[derive(Default)]
pub struct Panel {
    pub open: bool,
    buttons: bool,
    pub at: usize,
    /// Waiting for the button this action is to have.
    waiting: bool,
}

/// What the buttons said to a page this frame.
#[derive(Clone, Copy, Default)]
pub struct Said {
    pub step: Option<(i32, i32)>,
    pub accept: bool,
    pub back: bool,
    pub point: Option<usize>,
}

impl Panel {
    pub fn show(&mut self) {
        *self = Self { open: true, ..Self::default() };
    }

    pub fn is_waiting(&self) -> bool {
        self.waiting
    }

    pub fn view(&self, o: &Options, d: &Devices) -> View {
        if self.buttons {
            let rows = Do::all().iter().map(|a| {
                let name = |slot| o.binds.get(*a, slot).map_or("-".to_string(), |b| d.label(b));
                Row { text: a.title().into(), right: format!("{:>12} {:>8}", name(Slot::Keys), name(Slot::Pad)), ..Row::default() }
            });
            return View {
                shape: Shape::List, title: "BUTTONS".into(), rows: rows.collect(), at: self.at,
                detail: vec![if self.waiting { ("PRESS WHAT IT SHOULD BE. ESCAPE LEAVES IT AS IT IS.".into(), Tone::Gold) } else { ("KEYS AND THE PAD ARE KEPT APART: PRESS EITHER AND THAT ONE CHANGES. IF SOMETHING ELSE HAD IT, THE TWO TRADE.".into(), Tone::Dim) }],
                hint: "(A) CHANGE   (B) BACK".into(), ..View::default()
            };
        }
        View {
            shape: Shape::List, title: "SETTINGS".into(), at: self.at,
            rows: o.rows_of_settings().into_iter().map(|(text, right)| Row { text: text.into(), right, ..Row::default() }).collect(),
            detail: vec![(
                match self.at {
                    3 => "FEWER IS OLDER, AND FASTER.",
                    5 => "THE LAMP IN YOUR HAND THROWS THEM. TURN IT OFF ON A SLOW MACHINE.",
                    11 => "FOR THOSE WHO LEARNED IT THE OTHER WAY ROUND.",
                    15 => "WHAT EVERY KEY AND BUTTON DOES.",
                    _ => "",
                }.into(),
                Tone::Dim,
            )],
            hint: "LEFT AND RIGHT CHANGE IT   (B) BACK".into(), ..View::default()
        }
    }

    /// Says whether anything was changed.
    pub fn step(&mut self, said: Said, o: &mut Options, d: &Devices) -> bool {
        if self.waiting {
            if d.key(KeyCode::Escape) || d.hit(Bind::Key(KeyCode::Escape)) {
                self.waiting = false;
                return false;
            }
            if let Some(bind) = d.first_hit(false).or_else(|| d.first_hit(true)) {
                o.binds.set(Do::all()[self.at], bind);
                self.waiting = false;
                return true;
            }
            return false;
        }
        let len = if self.buttons { Do::all().len() } else { o.rows_of_settings().len() };
        if let Some(point) = said.point.filter(|p| *p < len) {
            self.at = point;
        }
        if said.back {
            if self.buttons {
                (self.buttons, self.at) = (false, 15);
            } else {
                self.open = false;
            }
            return false;
        }
        if let Some((x, y)) = said.step {
            if y != 0 {
                self.at = (self.at as i32 + y).rem_euclid(len as i32) as usize;
            } else if !self.buttons && self.at < 15 {
                o.turn(self.at, x);
                return true;
            }
        }
        if said.accept {
            if self.buttons {
                self.waiting = true;
            } else if self.at == 15 {
                (self.buttons, self.at) = (true, 0);
            } else {
                o.turn(self.at, 1);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_things_share_a_button() {
        for slot in 0..2 {
            let mut all: Vec<Bind> = Do::all().iter().filter_map(|a| a.defaults()[slot]).collect();
            let many = all.len();
            all.sort_by_key(|b| b.name());
            all.dedup();
            assert_eq!(all.len(), many);
        }
        assert!(Do::all().iter().enumerate().all(|(i, a)| *a as usize == i));
    }
}
