//! DUFFEL: a city seen from above, a duffel bag on your back, and everyone wants it.
//!
//! [`place`] makes the city, [`city`] holds who lives and hunts in it, [`walker`] is one player, and
//! [`shots`] is what flies between them. [`items`] and [`kit`] are what stays at home. [`round`] ties
//! them to the menus, to the player's hands and to the other machines; [`scene`] and [`art`],
//! [`board`] and [`heard`] show and sound them, and [`pages`] is the hideout.

pub mod art;
pub mod board;
pub mod city;
pub mod heard;
pub mod items;
pub mod job;
pub mod kit;
pub mod pages;
pub mod place;
pub mod ride;
pub mod round;
pub mod scene;
pub mod shots;
pub mod walker;

use bevy::{input::gamepad::GamepadButton as G, prelude::*};
use heard::S;
use oz_arcade::{
    app::{self, GameSet, playing},
    game::{Deed, Game},
    room::Room,
    shell::{Act, Page},
};
use oz_input::bind::Bind;

const fn key(k: KeyCode) -> Option<Bind> {
    Some(Bind::Key(k))
}

/// Which build this is, for the main menu: one more for every one that is given to players.
pub const BUILD: u32 = 3;

pub static GAME: Game = Game {
    title: "DUFFEL",
    id: "duffel",
    tagline: "GO IN. FILL THE BAG. GET OUT",
    port: 27_683,
    version: 2,
    endless: false,
    most: 4,
    accent: Vec3::new(1.0, 0.72, 0.25),
    deeds: &[
        Deed { id: "fire", title: "FIRE", about: "WHERE THE CROSSHAIR IS. THE WIDER IT STANDS OPEN, THE MORE SHOTS STRAY", keys: [Some(Bind::Mouse(MouseButton::Left)), None], pad: Some(G::RightTrigger2) },
        Deed { id: "focus", title: "AIM", about: "SLOWER, BUT SHOTS STRAY HALF AS MUCH AND YOU SEE FARTHER", keys: [Some(Bind::Mouse(MouseButton::Right)), None], pad: Some(G::LeftTrigger2) },
        Deed { id: "touch", title: "SEARCH", about: "HOLD IT: LOOK THROUGH THINGS, DO THE JOB, CUT THE VAULT OPEN, TAKE OR SWAP STASH BAGS, HELP A FRIEND UP", keys: [key(KeyCode::KeyE), None], pad: Some(G::South) },
        Deed { id: "run", title: "RUN", about: "UNTIL YOU ARE OUT OF BREATH. IT CAN BE HEARD", keys: [key(KeyCode::ShiftLeft), None], pad: Some(G::LeftThumb) },
        Deed { id: "reload", title: "RELOAD", about: "BY ITSELF TOO, WHEN THE MAGAZINE IS EMPTY", keys: [key(KeyCode::KeyR), None], pad: Some(G::West) },
        Deed { id: "heal", title: "MEDKIT", about: "TAKES A MOMENT. DO NOT FIRE WHILE YOU DO IT", keys: [key(KeyCode::KeyQ), None], pad: Some(G::East) },
        Deed { id: "next", title: "NEXT GUN", about: "WHEN YOU CARRY MORE THAN ONE", keys: [key(KeyCode::KeyF), None], pad: Some(G::North) },
        Deed { id: "slot1", title: "PRIMARY", about: "", keys: [key(KeyCode::Digit1), None], pad: None },
        Deed { id: "slot2", title: "SECOND PRIMARY", about: "", keys: [key(KeyCode::Digit2), None], pad: None },
        Deed { id: "slot3", title: "SIDEARM", about: "", keys: [key(KeyCode::Digit3), None], pad: None },
        Deed { id: "map", title: "MAP", about: "THE WHOLE CITY, AND WHERE THE VANS WAIT", keys: [key(KeyCode::KeyM), None], pad: Some(G::DPadDown) },
        Deed { id: "lay", title: "DROP A BAG", about: "THE ONE THAT IS MARKED: THE POOREST, OR THE ONE YOU CHOSE", keys: [key(KeyCode::KeyG), None], pad: Some(G::DPadLeft) },
        Deed { id: "pick", title: "CHOOSE A BAG", about: "WHICH ONE YOU DROP, OR SWAP FOR ONE ON THE GROUND", keys: [key(KeyCode::KeyX), None], pad: Some(G::DPadRight) },
    ],
    options: &[],
    songs: heard::SONGS,
    sounds: heard::SOUNDS,
    hums: heard::HUMS,
    clicks: [S::MOVE as usize, S::ACCEPT as usize, S::BACK as usize, S::DENY as usize],
    colors: &[Vec3::new(1.0, 0.55, 0.15), Vec3::new(0.20, 0.65, 1.0), Vec3::new(0.40, 0.90, 0.35), Vec3::new(0.95, 0.40, 0.75), Vec3::new(0.95, 0.90, 0.35), Vec3::new(0.80, 0.82, 0.85)],
    setup: pages::setup,
    own: pages::own,
    brief: pages::brief,
    page: pages::page,
    extras: &[("HIDEOUT", Act::Go(Page::Game(pages::HIDEOUT)))],
    act: pages::act,
    pack: pages::pack,
    unpack: pages::unpack,
};

pub fn run() {
    app::run(&GAME, |app| {
        let kit = kit::Kit::load(app.world().resource::<oz_arcade::save::Profile>());
        app.insert_resource(kit)
            .init_resource::<round::Rules>()
            .init_resource::<round::Round>()
            .init_resource::<scene::Scene>()
            .add_systems(Update, (round::run.run_if(playing), round::idle.run_if(not(|room: Res<Room>| room.playing())), scene::draw, board::show, heard::play).chain().in_set(GameSet));
        app.insert_resource(words());
    });
}

/// For `OZ_SCRIPT`.
fn words() -> oz_arcade::script::Words {
    let mut words = oz_arcade::script::Words::default();
    // `bot`: it plays by itself. `seed 3`: the same city every time.
    words.0.push(("bot", |w, n| w.resource_mut::<round::Round>().bot = (n.first() != Some(&0.0)).then(default)));
    words.0.push(("seed", |w, n| w.resource_mut::<round::Round>().seed = n.first().map(|n| *n as u64)));
    // `arm 9 3`: that gun, that rare, in hand.
    words.0.push(("arm", |w, n| {
        let me = &mut w.resource_mut::<round::Round>().me;
        let arm = items::Arm { gun: n.first().map_or(0, |n| *n as u8).min(items::GUNS.len() as u8 - 1), rarity: items::Rarity::of(n.get(1).map_or(0, |n| *n as usize)), parts: [None; 4] };
        me.guns[me.drawn] = Some(walker::Held::new(arm, Some(arm.rarity.lasts() as f32)));
    }));
    // `call 1 6 0`: one of that kind, so many metres to the right and down. `quiet`: nobody else.
    words.0.push(("call", |w, n| {
        let kinds = [city::Kind::Folk, city::Kind::Thug, city::Kind::Bruiser, city::Kind::Gunner, city::Kind::Looter, city::Kind::Guard, city::Kind::Boss];
        let r = &mut *w.resource_mut::<round::Round>();
        let at = r.me.at + Vec2::new(n.get(1).copied().unwrap_or(6.0), n.get(2).copied().unwrap_or(0.0));
        r.city.call(kinds[n.first().map_or(1, |n| *n as usize).min(6)], at);
    }));
    words.0.push(("quiet", |w, _| w.resource_mut::<round::Round>().city.bodies.clear()));
    // `exit 0`: to that way out. `shop 3`: into the first shop of that trade, by its number.
    words.0.push(("exit", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        r.me.at = r.place.exits[n.first().map_or(0, |n| *n as usize).min(4)].at;
    }));
    words.0.push(("shop", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let trade = n.first().map_or(0, |n| *n as usize);
        if let Some(b) = r.place.buildings.iter().find(|b| b.trade as usize == trade) {
            r.me.at = b.door - b.front * 2.0;
            r.me.aim = -b.front * 4.0;
        }
    }));
    // `site`: to where the job is. `vault`: in front of its steel door. `vankey`: has one. `iron`: hard to kill. `lies 3`: a bag.
    words.0.push(("site", |w, _| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some(at) = r.city.job.marks().first() {
            r.me.at = r.place.stand_near(*at, 1.5, &mut oz_core::rng::Rng::new(1)).unwrap_or(*at);
        }
    }));
    words.0.push(("vault", |w, _| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some(b) = r.place.buildings.iter().find(|b| b.trade == place::Trade::Vault) {
            (r.me.at, r.me.aim) = (r.place.vault.door_at + b.front * 1.6, -b.front * 5.0);
        }
    }));
    words.0.push(("iron", |w, _| w.resource_mut::<round::Round>().me.health = 1e6));
    words.0.push(("vankey", |w, _| w.resource_mut::<round::Round>().me.key = true));
    words.0.push(("lies", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let at = r.me.at + Vec2::new(1.0, 0.4);
        r.city.drops.push(city::Drop { id: 60_000, at, loot: city::Loot::Bag(items::Rarity::of(n.first().map_or(3, |n| *n as usize))) });
    }));
    // `bags 3 4`: carries those. `hurt 60`. `level 20`: that high, with bags of each kind at home.
    words.0.push(("bags", |w, n| w.resource_mut::<round::Round>().me.bags = n.iter().map(|n| items::Rarity::of(*n as usize)).collect()));
    words.0.push(("hurt", |w, n| w.resource_mut::<round::Round>().me.health -= n.first().copied().unwrap_or(50.0)));
    words.0.push(("level", |w, n| {
        let mut kit = w.resource_mut::<kit::Kit>();
        (kit.level, kit.bags) = (n.first().map_or(10, |n| *n as u32).clamp(1, kit::TOP_LEVEL), [5; 5]);
    }));
    words
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_sounds_right() {
        oz_arcade::speaker::check(&super::GAME);
    }
}
