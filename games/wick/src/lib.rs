//! WICK: under the old church it is dark, the gate is shut, and the lantern burns down.
//!
//! [`place`] reads the plan of the undercroft, [`delve`] holds the rules. [`round`] ties them to
//! the menus and to the player's hands; [`scene`], [`board`] and [`heard`] show and sound them.

pub mod board;
pub mod delve;
pub mod heard;
pub mod pages;
pub mod place;
pub mod round;
pub mod scene;

use bevy::{input::gamepad::GamepadButton as G, prelude::*};
use heard::S;
use oz_arcade::{
    app::{self, GameSet, playing},
    game::{Deed, Game},
    options::slide,
};
use oz_input::bind::Bind;

pub static GAME: Game = Game {
    title: "WICK",
    id: "wick",
    tagline: "LIGHT WHAT IS COLD. DO NOT LET IT GO OUT",
    port: 27_681,
    version: 1,
    endless: false,
    most: 1,
    accent: Vec3::new(1.0, 0.62, 0.25),
    deeds: &[
        Deed { id: "touch", title: "TOUCH", about: "LIGHT A BRAZIER, FILL THE LANTERN AT ONE THAT BURNS, TAKE A FLASK OF OIL", keys: [Some(Bind::Key(KeyCode::KeyE)), Some(Bind::Mouse(MouseButton::Left))], pad: Some(G::South) },
        Deed { id: "hood", title: "HOOD", about: "HARDLY ANY LIGHT, BUT THE OIL LASTS FIVE TIMES AS LONG", keys: [Some(Bind::Key(KeyCode::KeyQ)), Some(Bind::Mouse(MouseButton::Right))], pad: Some(G::West) },
    ],
    options: &[slide("sway", 0, "SWAY OF THE HEAD", (0.0, 1.5, 0.25), 1.0, "HOW MUCH THE VIEW MOVES WITH EACH STEP")],
    songs: heard::SONGS,
    sounds: heard::SOUNDS,
    hums: heard::HUMS,
    clicks: [S::MOVE as usize, S::ACCEPT as usize, S::BACK as usize, S::DENY as usize],
    colors: &[Vec3::new(1.0, 0.62, 0.25)],
    setup: |_| Vec::new(),
    own: |_| Vec::new(),
    brief: pages::brief,
    page: pages::page,
    extras: &[],
    act: |_, _, _| {},
    pack: |_| Vec::new(),
    unpack: |_, _| {},
};

pub fn run() {
    app::run(&GAME, |app| {
        app.init_resource::<round::Round>()
            .init_resource::<scene::Scene>()
            .add_systems(Update, (round::run.run_if(playing), scene::draw, board::show, heard::play).chain().in_set(GameSet));
        let mut words = oz_arcade::script::Words::default();
        // For `OZ_SCRIPT`. `bot`: it plays by itself. `oil 0.1`: that much is left.
        words.0.push(("bot", |w, n| w.resource_mut::<round::Round>().bot = n.first() != Some(&0.0)));
        words.0.push(("oil", |w, n| w.resource_mut::<round::Round>().delve.oil = n.first().copied().unwrap_or(1.0)));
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
