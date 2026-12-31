//! WICK: a dark house in a storm, a flashlight that runs down, and small ones who come to its light.
//!
//! [`place`] reads the plan of the house, [`house`] holds what all players share, [`walker`] one
//! player, and [`small`] the small ones. [`loose`] is what falls and swings. [`round`] ties them to the menus, to the player's hands
//! and to the other machines; [`scene`], [`storm`], [`board`]
//! and [`heard`] show and sound them.

pub mod board;
pub mod heard;
pub mod house;
pub mod loose;
pub mod pages;
pub mod pictures;
pub mod place;
pub mod round;
pub mod scene;
pub mod small;
pub mod storm;
pub mod stuff;
pub mod walker;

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
    tagline: "YOU NEED THE LIGHT. SO DO THEY",
    port: 27_681,
    version: 5,
    endless: false,
    most: 4,
    accent: Vec3::new(1.0, 0.62, 0.25),
    deeds: &[
        Deed { id: "touch", title: "TOUCH", about: "CHARGE THE FLASHLIGHT AT A LAMP, TAKE BATTERIES AND WEAPONS. OPEN AND SHUT DOORS. HOLD IT TO UNLOCK A CAGE OR TO GET A FRIEND UP", keys: [Some(Bind::Key(KeyCode::KeyE)), None], pad: Some(G::South) },
        Deed { id: "light", title: "FLASHLIGHT", about: "ON AND OFF. WITHOUT IT THEY SEE YOU ONLY FROM CLOSE BY, AND YOU SEE NOTHING", keys: [Some(Bind::Key(KeyCode::KeyQ)), Some(Bind::Mouse(MouseButton::Right))], pad: Some(G::West) },
        Deed { id: "run", title: "RUN", about: "UNTIL YOU ARE OUT OF BREATH. THEY HEAR IT THROUGH WALLS", keys: [Some(Bind::Key(KeyCode::ShiftLeft)), None], pad: Some(G::LeftThumb) },
        Deed { id: "strike", title: "STRIKE", about: "WITH WHAT IS IN YOUR HAND. EACH IS GOOD FOR ONE TIME, EVEN WHEN ONE HAS HOLD OF YOU", keys: [Some(Bind::Mouse(MouseButton::Left)), Some(Bind::Key(KeyCode::KeyF))], pad: Some(G::RightTrigger2) },
        Deed { id: "slot1", title: "FIRST WEAPON", about: "TAKE IT IN YOUR HAND", keys: [Some(Bind::Key(KeyCode::Digit1)), None], pad: None },
        Deed { id: "slot2", title: "SECOND WEAPON", about: "TAKE IT IN YOUR HAND", keys: [Some(Bind::Key(KeyCode::Digit2)), None], pad: None },
        Deed { id: "slot3", title: "THIRD WEAPON", about: "TAKE IT IN YOUR HAND", keys: [Some(Bind::Key(KeyCode::Digit3)), None], pad: None },
        Deed { id: "next", title: "NEXT WEAPON", about: "TAKE THE NEXT ONE IN YOUR HAND", keys: [Some(Bind::Key(KeyCode::KeyR)), None], pad: Some(G::RightTrigger) },
    ],
    options: &[slide("sway", 0, "SWAY OF THE HEAD", (0.0, 1.5, 0.25), 1.0, "HOW MUCH THE VIEW MOVES WITH EACH STEP")],
    songs: heard::SONGS,
    sounds: heard::SOUNDS,
    hums: heard::HUMS,
    clicks: [S::MOVE as usize, S::ACCEPT as usize, S::BACK as usize, S::DENY as usize],
    colors: &[Vec3::new(1.0, 0.62, 0.25), Vec3::new(0.3, 0.75, 1.0), Vec3::new(0.45, 0.95, 0.45), Vec3::new(0.95, 0.45, 0.85)],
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
        // For `OZ_SCRIPT`. `bot`: it plays by itself. `charge 0.1`: that much is left.
        words.0.push(("bot", |w, n| w.resource_mut::<round::Round>().bot = n.first() != Some(&0.0)));
        words.0.push(("charge", |w, n| w.resource_mut::<round::Round>().me.charge = n.first().copied().unwrap_or(1.0)));
        // `seed 3`: the same night every time. `near 3`: one of the small ones, so many metres ahead.
        words.0.push(("seed", |w, n| w.resource_mut::<round::Round>().seed = n.first().map(|n| *n as u64)));
        words.0.push(("near", |w, n| {
            let r = &mut *w.resource_mut::<round::Round>();
            let at = r.me.at + r.me.ahead() * n.first().copied().unwrap_or(3.0);
            r.house.small.push(small::Small::standing(at, r.me.yaw + std::f32::consts::PI));
        }));
        // `arm 1`: a knife, `arm 2`: a poker. `go 4 5`: to that tile of the plan. `doors 1`: all open.
        words.0.push(("arm", |w, n| w.resource_mut::<round::Round>().me.carry(if n.first() == Some(&2.0) { place::Weapon::Poker } else { place::Weapon::Knife })));
        words.0.push(("go", |w, n| {
            if let [x, y, ..] = n {
                w.resource_mut::<round::Round>().me.at = place::middle(*x as i32, *y as i32);
            }
        }));
        // `cage 0`: before the lock of that cage.
        words.0.push(("cage", |w, n| {
            let r = &mut *w.resource_mut::<round::Round>();
            let stand = r.place.stands[n.first().map_or(0, |n| *n as usize).min(r.place.stands.len() - 1)];
            let front = r.place.front(stand);
            (r.me.at, r.me.yaw, r.me.pitch) = (stand + front * 1.25, f32::atan2(front.x, front.y), -0.25);
        }));
        words.0.push(("doors", |w, n| w.resource_mut::<round::Round>().house.doors.fill(n.first() != Some(&0.0))));
        // `level 2`: the next night begins in that part of the mansion. `tall`: she comes.
        words.0.push(("level", |w, n| w.resource_mut::<round::Round>().begins = n.first().map_or(0, |n| (*n as usize).saturating_sub(1))));
        words.0.push(("tall", |w, n| {
            let r = &mut *w.resource_mut::<round::Round>();
            let at = r.me.at + r.me.ahead() * n.first().copied().unwrap_or(5.0);
            r.house.small[0] = small::Small::tall_at(at, r.me.yaw + std::f32::consts::PI);
        }));
        // `fall`: this player goes down.
        words.0.push(("fall", |w, _| w.resource_mut::<round::Round>().me.dread = 2.0));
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
