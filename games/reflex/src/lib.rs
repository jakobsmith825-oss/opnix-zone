//! REFLEX: eighteen keepers took the lamps, and you have a mirror. First person, one to four
//! players.
//!
//! The rules are plain structs that know nothing of a window: [`plays`] reads the keepers'
//! [`book`], [`shards`] says where everything that flies is, [`hall`] is what the host runs and
//! [`warden`] what every player runs for themselves. [`round`] ties them to the room; [`scene`],
//! [`board`] and [`heard`] show and sound them.

pub mod board;
pub mod book;
pub mod hall;
pub mod heard;
pub mod keepers;
pub mod pages;
pub mod panes;
pub mod plays;
pub mod round;
pub mod scene;
pub mod shards;
pub mod warden;

use bevy::{input::gamepad::GamepadButton as G, prelude::*};
use oz_arcade::{
    app::{self, GameSet, playing},
    game::{Deed, Game},
    shell::{Act, Page},
};
use oz_input::bind::Bind;

pub static GAME: Game = Game {
    title: "REFLEX",
    id: "reflex",
    tagline: "EIGHTEEN KEEPERS TOOK THE LAMPS. YOU HAVE A MIRROR",
    port: 27_671,
    version: 1,
    most: 4,
    accent: Vec3::new(1.0, 0.66, 0.2),
    deeds: &[
        Deed { id: "ward", title: "WARD AND PARRY", about: "TAP JUST AS A SHARD ARRIVES: IT GOES BACK, GOLD OR RED. HOLD: GOLD BOUNCES OFF, RED DOES NOT", keys: [Some(Bind::Mouse(MouseButton::Left)), Some(Bind::Key(KeyCode::KeyJ))], pad: Some(G::RightTrigger2) },
        Deed { id: "dash", title: "DASH", about: "NOTHING HURTS DURING ONE, AND IT CUTS WEBS", keys: [Some(Bind::Key(KeyCode::ShiftLeft)), Some(Bind::Key(KeyCode::KeyK))], pad: Some(G::East) },
        Deed { id: "flare", title: "FLARE", about: "FILLED BY WHAT YOU SEND BACK: EVERYTHING NEAR YOU GOES BACK AT ONCE", keys: [Some(Bind::Mouse(MouseButton::Right)), Some(Bind::Key(KeyCode::KeyE))], pad: Some(G::LeftTrigger2) },
        Deed { id: "jump", title: "JUMP", about: "OVER WHAT COMES LOW ALONG THE FLOOR", keys: [Some(Bind::Key(KeyCode::Space)), None], pad: Some(G::South) },
    ],
    options: &[],
    songs: heard::SONGS,
    sounds: heard::SOUNDS,
    hums: heard::HUMS,
    clicks: [heard::S::MOVE as usize, heard::S::ACCEPT as usize, heard::S::BACK as usize, heard::S::DENY as usize],
    colors: &[Vec3::new(0.35, 0.6, 1.0), Vec3::new(1.0, 0.45, 0.25), Vec3::new(0.4, 1.0, 0.5), Vec3::new(1.0, 0.85, 0.3), Vec3::new(0.85, 0.45, 1.0), Vec3::new(0.3, 0.95, 0.95), Vec3::new(1.0, 0.5, 0.75), Vec3::new(0.9, 0.9, 0.95)],
    setup: pages::setup,
    brief: pages::brief,
    page: pages::page,
    extras: &[("THE KEEPERS", Act::Go(Page::Game(pages::BOOK)))],
    act: pages::act,
    pack: pages::pack,
    unpack: pages::unpack,
};

pub fn run() {
    app::run(&GAME, |app| {
        app.init_resource::<hall::Plan>()
            .init_resource::<round::Round>()
            .init_resource::<scene::Scene>()
            .add_systems(Update, (round::run.run_if(playing), round::after, scene::draw, heard::play).chain().in_set(GameSet));
        let mut words = oz_arcade::script::Words::default();
        // `bot`: it plays by itself. `keeper 7`: practice with that one. `act 2`.
        words.0.push(("bot", |w, _| w.resource_mut::<round::Round>().bot = Some(default())));
        words.0.push(("keeper", |w, n| *w.resource_mut::<hall::Plan>() = hall::Plan { mode: hall::Mode::Practice, keeper: n.first().map_or(0, |k| *k as u8), ..default() }));
        words.0.push(("show", |w, n| w.resource_mut::<scene::Scene>().show = n.first().map(|k| *k as u8)));
        words.0.push(("act", |w, n| *w.resource_mut::<hall::Plan>() = hall::Plan { act: n.first().map_or(0, |k| *k as u8), ..default() }));
        app.insert_resource(words);
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_sounds_right() {
        oz_arcade::speaker::check(&super::GAME);
    }
}
