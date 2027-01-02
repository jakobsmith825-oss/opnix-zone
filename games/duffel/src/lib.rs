//! DUFFEL: a city seen from above, a duffel bag on your back, and everyone wants it.
//!
//! [`place`] makes the city, [`city`] holds who lives and hunts in it, [`walker`] is one player, and
//! [`shots`] is what flies between them. [`items`] and [`kit`] are what stays at home. [`round`] ties
//! them to the menus, to the player's hands and to the other machines; [`scene`] and [`art`],
//! [`board`] and [`heard`] show and sound them, and [`pages`] is the hideout.

pub mod art;
pub mod board;
pub mod cars;
pub mod chart;
pub mod city;
pub mod goals;
pub mod guns;
pub mod heard;
pub mod hideout;
pub mod home;
pub mod house;
pub mod insides;
pub mod items;
pub mod job;
pub mod kit;
pub mod land;
pub mod looks;
pub mod pages;
pub mod people;
pub mod pictures;
pub mod place;
pub mod quarter;
pub mod ride;
pub mod round;
pub mod scene;
pub mod shelf;
pub mod shots;
pub mod show;
pub mod walker;
pub mod wheel;

use bevy::{input::gamepad::GamepadButton as G, prelude::*};
use heard::S;
use oz_arcade::{
    app::{self, GameSet, playing},
    game::{Deed, Game},
    room::Room,
    shell::{Act, Page, PauseMenu},
};
use oz_input::bind::Bind;

const fn key(k: KeyCode) -> Option<Bind> {
    Some(Bind::Key(k))
}

/// Which build this is, for the main menu: one more for every one that is given to players.
/// Only the same builds play together: what they tell each other changes from one to the next.
pub const BUILD: u16 = 29;

pub static GAME: Game = Game {
    title: "DUFFEL",
    id: "duffel",
    tagline: "GO IN. FILL THE BAG. GET OUT",
    port: 27_683,
    version: BUILD,
    endless: false,
    most: 4,
    accent: Vec3::new(1.0, 0.72, 0.25),
    deeds: &[
        Deed { id: "fire", title: "FIRE", about: "WHERE THE CROSSHAIR IS. THE WIDER IT STANDS OPEN, THE MORE SHOTS STRAY", keys: [Some(Bind::Mouse(MouseButton::Left)), None], pad: Some(G::RightTrigger2) },
        Deed { id: "focus", title: "AIM", about: "SLOWER, BUT SHOTS STRAY HALF AS MUCH AND YOU SEE FARTHER", keys: [Some(Bind::Mouse(MouseButton::Right)), None], pad: Some(G::LeftTrigger2) },
        Deed { id: "touch", title: "SEARCH", about: "HOLD IT: LOOK THROUGH THINGS, DO THE JOB, KICK DOORS IN, CUT THE VAULT OPEN, TAKE OR SWAP STASH BAGS, HELP OR CURE A FRIEND. AT A VAN: ON TO THE NEXT DISTRICT", keys: [key(KeyCode::KeyE), None], pad: Some(G::South) },
        Deed { id: "run", title: "RUN", about: "UNTIL YOU ARE OUT OF BREATH. IT CAN BE HEARD", keys: [key(KeyCode::ShiftLeft), None], pad: Some(G::LeftThumb) },
        Deed { id: "reload", title: "RELOAD", about: "BY ITSELF TOO, WHEN THE MAGAZINE IS EMPTY", keys: [key(KeyCode::KeyR), None], pad: Some(G::West) },
        Deed { id: "heal", title: "HEAL, OR HOLD FOR ALL", about: "SHORT: THE MEDKIT THAT FITS. HOLD: A WHEEL WITH SMALL AND BIG MEDKITS AND CURES. THERE, AIM (PAD: DROP) PUTS ONE DOWN. DO NOT FIRE WHILE YOU TAKE ONE", keys: [key(KeyCode::KeyQ), None], pad: Some(G::East) },
        Deed { id: "next", title: "NEXT GUN", about: "WHEN YOU CARRY MORE THAN ONE", keys: [key(KeyCode::KeyF), None], pad: Some(G::North) },
        Deed { id: "slot1", title: "PRIMARY", about: "", keys: [key(KeyCode::Digit1), None], pad: None },
        Deed { id: "slot2", title: "SECOND PRIMARY", about: "", keys: [key(KeyCode::Digit2), None], pad: None },
        Deed { id: "slot3", title: "SIDEARM", about: "", keys: [key(KeyCode::Digit3), None], pad: None },
        Deed { id: "map", title: "MAP", about: "THE WHOLE CITY. AIM TO MOVE THE CURSOR, FIRE TO PUT A WAYPOINT THERE. YOUR FRIENDS SEE IT TOO", keys: [key(KeyCode::KeyM), None], pad: Some(G::DPadDown) },
        Deed { id: "lay", title: "DROP", about: "WHAT IS MARKED: A STASH BAG OR THE VAN KEY. FRIENDS CAN PICK IT UP", keys: [key(KeyCode::KeyG), None], pad: Some(G::DPadLeft) },
        Deed { id: "pick", title: "CHOOSE A BAG", about: "THE MOUSE WHEEL DOES IT TOO, BOTH WAYS: STASH BAGS, THEN THE VAN KEY. THE MARKED BAG IS ALSO THE ONE YOU SWAP", keys: [key(KeyCode::KeyX), None], pad: Some(G::DPadRight) },
        Deed { id: "home", title: "VAN: DRIVE HOME", about: "AT A VAN, WITH A KEY: ENDS THE TRIP, AND YOU KEEP ALL YOU HAVE", keys: [key(KeyCode::KeyH), None], pad: Some(G::RightThumb) },
        Deed { id: "holster", title: "HOLSTER", about: "PUTS ALL GUNS AWAY: YOU RUN FASTER, AND LONGER. FIRE OR AIM TO DRAW AGAIN", keys: [key(KeyCode::KeyZ), None], pad: Some(G::LeftTrigger) },
        Deed { id: "light", title: "FLASHLIGHT", about: "IN THE HOUSE WITH THE HOSTAGE: ON AND OFF. MANY LAMPS THERE HARDLY WORK", keys: [key(KeyCode::KeyV), None], pad: Some(G::RightTrigger) },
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
            .init_resource::<shelf::Shelf>()
            .add_systems(Startup, heard::records)
            .add_systems(Update, (round::run.run_if(playing), show::run.run_if(not(|room: Res<Room>| room.playing())), scene::draw, board::show, heard::play).chain().in_set(GameSet));
        app.insert_resource(words());
        // (The only way back to the title is to end the raid.)
        app.insert_resource(PauseMenu { on: "CONTINUE RAID", again: "RESTART RAID", title: false, brief: Some(pages::raid) });
        oz_arcade::face::soften(app);
        oz_arcade::snap::develop(app, pictures::all);
    });
}

/// When `pace` was last asked for: which frame it was, and when.
#[derive(Resource)]
struct Paced(u32, std::time::Instant);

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
        me.guns[me.drawn] = Some(walker::Held::new(arm, Some(arm.rarity.lasts())));
    }));
    // `call 1 6 0`: one of that kind, so many metres to the right and down. `quiet`: nobody else.
    words.0.push(("call", |w, n| {
        let kinds = [city::Kind::Folk, city::Kind::Thug, city::Kind::Bruiser, city::Kind::Gunner, city::Kind::Looter, city::Kind::Guard, city::Kind::Boss, city::Kind::Zombie, city::Kind::Runner, city::Kind::Nest];
        let r = &mut *w.resource_mut::<round::Round>();
        let at = r.me.at + Vec2::new(n.get(1).copied().unwrap_or(6.0), n.get(2).copied().unwrap_or(0.0));
        r.city.call(kinds[n.first().map_or(1, |n| *n as usize).min(8)], at);
    }));
    // `cast 0 3.5 0`: everybody side by side before the camera, so many metres away, turned so far.
    // 1: all that people do; 2: the dead; 3: how they go, at four paces; 4: all ways to fall. `cast`: no more.
    words.0.push(("cast", |w, n| w.resource_mut::<scene::Scene>().cast = n.first().map(|row| (*row as u8, n.get(1).copied().unwrap_or(3.5), n.get(2).copied().unwrap_or(0.0)))));
    // `pace`: says in the log how many frames there were since it was last asked, and how long each took.
    // (By the clock on the wall: a script has a clock of its own.)
    words.0.push(("pace", |w, _| {
        let (frame, now) = (w.resource::<bevy::diagnostic::FrameCount>().0, std::time::Instant::now());
        if let Some(Paced(before, then)) = w.get_resource::<Paced>() {
            let frames = frame.wrapping_sub(*before);
            warn!("pace: {frames} frames, {:.1} ms each", (now - *then).as_secs_f32() * 1000.0 / frames.max(1) as f32);
        }
        w.insert_resource(Paced(frame, now));
    }));
    words.0.push(("quiet", |w, _| w.resource_mut::<round::Round>().city.bodies.clear()));
    // `looter 1 6 0`: one who wants no trouble (0: one who does), so many metres to the right and down.
    words.0.push(("looter", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let temper = if n.first() == Some(&1.0) { city::Temper::Peaceful } else { city::Temper::Hostile };
        r.city.call_looter(temper, r.me.at + Vec2::new(n.get(1).copied().unwrap_or(6.0), n.get(2).copied().unwrap_or(0.0)));
    }));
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
    // `park 1`: into the second park. `car 3`: beside the fourth car.
    words.0.push(("park", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some(lot) = r.place.greens.get(n.first().map_or(0, |n| *n as usize)) {
            r.me.at = r.place.stand_near(lot.middle(), 4.0, &mut oz_core::rng::Rng::new(1)).unwrap_or(lot.middle());
        }
    }));
    // `onward`: the van takes everybody to the next district, now.
    words.0.push(("onward", |w, _| {
        let depth = w.resource::<round::Round>().city.depth;
        w.resource_mut::<Room>().say(&city::Did::Drive(depth));
    }));
    // `awning 2`: under the awning of the third shop.
    words.0.push(("awning", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some(b) = r.place.buildings.iter().filter(|b| b.trade != place::Trade::Tower).nth(n.first().map_or(0, |n| *n as usize)) {
            r.me.at = b.door + b.front * 0.8;
        }
    }));
    // `behind 1 3`: right behind the fourth tower (0: a house one can go into), where it hides one.
    words.0.push(("behind", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let (tower, which) = (n.first() == Some(&1.0), n.get(1).map_or(0, |n| *n as usize));
        let place = &r.place;
        let spots = place.buildings.iter().filter(|b| (b.trade == place::Trade::Tower) == tower).map(|b| b.lot.middle() - Vec2::Y * (b.lot.size().y * 0.5 + 0.7));
        if let Some(at) = spots.filter(|at| place.fits_at(*at)).nth(which) {
            r.me.at = at;
        }
    }));
    words.0.push(("car", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some(car) = r.place.props.iter().filter(|p| p.kind == place::Kind::Car).nth(n.first().map_or(0, |n| *n as usize)) {
            r.me.at = r.place.stand_near(car.at, 2.5, &mut oz_core::rng::Rng::new(1)).unwrap_or(car.at);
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
    // `gohome 0`: got out by sewer. `gohome 1`: by van. `gohome 1 6`: and is so many seconds on the way already.
    words.0.push(("gohome", |w, n| {
        let me = &mut w.resource_mut::<round::Round>().me;
        let way = if n.first() == Some(&1.0) { place::Way::Van } else { place::Way::Sewer };
        me.drive = (way == place::Way::Van).then_some(walker::Drive::Home);
        (me.state, me.end, me.home) = (walker::State::Gone, Some(walker::End::Out), Some((way, n.get(1).copied().unwrap_or(0.0))));
    }));
    // `rescue`: to the door of the house with the hostage. `rescue 1`: into it. `rescue 2`: to the hostage, with nobody
    // left. `rescue 3 n`: into that room of it. `rescue 4`: in front of the first shut door.
    words.0.push(("rescue", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        if r.city.job.task != job::Task::Rescue {
            return warn!("no hostage in this district: try another seed");
        }
        let street = r.city.job.sites[job::STREET_DOOR];
        let what = n.first().map_or(0, |n| *n as usize);
        r.me.outside = (what > 0).then_some(street);
        let house = &r.place.house;
        let rng = &mut oz_core::rng::Rng::new(4);
        let to = |from: Vec2, to: Vec2| (from, (to - from).normalize_or(Vec2::Y) * 4.0);
        (r.me.at, r.me.aim) = match what {
            0 => (street, Vec2::Y * 4.0),
            1 => (house.entry, Vec2::NEG_Y * 4.0),
            2 => to((0..30).filter_map(|_| r.place.stand_in_room(&house.rooms[house.cell], rng)).min_by(|a, b| (a.distance(house.hostage) - 2.4).abs().total_cmp(&(b.distance(house.hostage) - 2.4).abs())).unwrap_or(house.entry), house.hostage),
            3 => {
                let room = &house.rooms[n.get(1).map_or(1, |n| *n as usize).min(house.rooms.len() - 1)];
                to((0..30).filter_map(|_| r.place.stand_in_room(room, rng)).max_by(|a, b| a.distance(room.lot.middle()).total_cmp(&b.distance(room.lot.middle()))).unwrap_or(house.entry), room.lot.middle())
            }
            _ => {
                let d = house.doors.iter().min_by(|a, b| a.at.distance(house.entry).total_cmp(&b.at.distance(house.entry)));
                let d = d.copied().map_or((house.entry, house.front), |d| (if house.room(d.at + d.through()) == Some(0) { d.at + d.through() * 1.3 } else { d.at - d.through() * 1.3 }, d.at));
                to(d.0, d.1)
            }
        };
        if what == 2 {
            r.city.bodies.retain(|b| !r.place.in_house(b.at));
        }
    }));
    words.0.push(("iron", |w, _| w.resource_mut::<round::Round>().me.health = 1e6));
    // `cures 2`: has so many. `skill 10 3`: that one, that good, from now on. `homekeys 2`: so many at home.
    // `den 4`: that page of the hideout at once.
    words.0.push(("den", |w, n| w.resource_mut::<oz_arcade::shell::Shell>().go(Page::Game(n.first().map_or(pages::HIDEOUT, |n| *n as u8)))));
    // `loot 30`: so many things in the stash, of all sorts.
    words.0.push(("loot", |w, n| {
        let mut rng = oz_core::rng::Rng::new(4);
        let mut things = (0..).flat_map(|i| items::open(items::Rarity::of(i % 5), &mut rng));
        let mut kit = w.resource_mut::<kit::Kit>();
        (0..(n.first().map_or(20, |n| *n as usize)).min(kit::STASH)).for_each(|p| kit.stash[p] = things.next());
    }));
    // `doses 2`: small cures.
    words.0.push(("doses", |w, n| w.resource_mut::<round::Round>().me.doses = n.first().map_or(1, |n| *n as u8)));
    // `infect 0.6`: so far gone.
    words.0.push(("infect", |w, n| w.resource_mut::<round::Round>().me.infection = n.first().copied().unwrap_or(0.5)));
    words.0.push(("cures", |w, n| w.resource_mut::<round::Round>().me.cures = n.first().map_or(1, |n| *n as u8)));
    words.0.push(("skill", |w, n| {
        let mut kit = w.resource_mut::<kit::Kit>();
        let which = n.first().map_or(9, |n| *n as usize).min(kit::MANY_SKILLS - 1);
        kit.skills[which] = n.get(1).map_or(1, |n| *n as u8).min(kit::RANKS);
        let perks = kit.perks();
        w.resource_mut::<round::Round>().me.perks = perks;
    }));
    words.0.push(("homekeys", |w, n| w.resource_mut::<kit::Kit>().keys = n.first().map_or(1, |n| *n as u32)));
    // `built 2`: every station of the hideout, that far. `tally 60`: so many of everything that is counted.
    words.0.push(("built", |w, n| w.resource_mut::<kit::Kit>().built = [n.first().map_or(1, |n| *n as u8).min(goals::TOP_STAGE); goals::MANY_STATIONS]));
    words.0.push(("tally", |w, n| w.resource_mut::<kit::Kit>().tally = goals::Tally([n.first().map_or(60, |n| *n as u32); goals::MANY_COUNTS])));
    // `cash 500`: so much at home, and in the pocket.
    words.0.push(("cash", |w, n| {
        let dollars = n.first().map_or(500, |n| *n as u32);
        w.resource_mut::<kit::Kit>().cash = dollars;
        w.resource_mut::<round::Round>().me.cash = dollars;
    }));
    // `worn 9 4 1`: has that gun on, that rare, for so many more extracts. `worn 9 4 1 3`: with all four parts, that rare.
    words.0.push(("worn", |w, n| {
        let mut kit = w.resource_mut::<kit::Kit>();
        let n = |i: usize, or: usize| n.get(i).map_or(or, |n| *n as usize);
        let thing = |what, rarity, left| Some(items::Item { left, ..items::Item::new(what, rarity) });
        kit.stash[0] = thing(items::What::Gun(n(0, 0).min(items::FOUND as usize - 1) as u8), items::Rarity::of(n(1, 3)), n(2, 1) as i32);
        kit.stash[1] = thing(items::What::Part(items::Part::ALL[0]), items::Rarity::Rare, 1);
        kit.stash[2] = thing(items::What::Part(items::Part::ALL[1]), items::Rarity::Uncommon, 2);
        if n(3, 9) < 5 {
            for (i, part) in items::Part::ALL.into_iter().enumerate() {
                kit.stash[i + 1] = thing(items::What::Part(part), items::Rarity::of(n(3, 0)), 2);
            }
            (0..5).for_each(|i| { kit.wear(i); });
            return;
        }
        (0..3).for_each(|i| { kit.wear(i); });
        // (And two more sights and a grip in the stash.)
        for (place, part) in [(3, 0), (4, 0), (5, 1)] {
            kit.stash[place] = thing(items::What::Part(items::Part::ALL[part]), items::Rarity::ALL[place - 3], 2);
        }
    }));
    // `turns`: bitten to death, with a friend there. `mate 1.2`: next to the first of the others.
    words.0.push(("turns", |w, _| {
        w.resource_mut::<round::Round>().me.state = walker::State::Turned;
        w.resource_mut::<Room>().say(&city::Did::Turns);
    }));
    words.0.push(("mate", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        if let Some((_, p)) = r.others.first() {
            r.me.at = r.place.stand_near(p.at, n.first().copied().unwrap_or(1.2), &mut oz_core::rng::Rng::new(3)).unwrap_or(p.at);
        }
    }));
    // `nest 5`: to the first nest, that near to it. `nest 5 1`: and it is as good as destroyed.
    words.0.push(("nest", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let Some(b) = r.city.bodies.iter_mut().find(|b| b.kind == city::Kind::Nest && b.mood != city::Mood::Dead) else { return };
        if n.len() > 1 {
            b.health = 0.01;
        }
        let (at, far) = (b.at, n.first().copied().unwrap_or(5.0));
        let mut rng = oz_core::rng::Rng::new(4);
        let spot = (0..200).filter_map(|_| r.place.stand_near(at, far, &mut rng)).filter(|p| r.place.clear_shot(*p, at)).max_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        if let Some(spot) = spot {
            (r.me.at, r.me.aim) = (spot, at - spot);
        }
    }));
    // `locked 6`: to the first thing of that kind, by its number.
    words.0.push(("locked", |w, n| {
        let r = &mut *w.resource_mut::<round::Round>();
        let find = n.first().map_or(6, |n| *n as usize);
        let spot = r.place.spots.iter().filter(|s| s.find as usize == find).find_map(|s| r.place.stand_near(s.at, 1.6, &mut oz_core::rng::Rng::new(2)).filter(|at| r.place.sees(*at, s.at) || s.at.distance(*at) < 1.7));
        if let Some(at) = spot {
            r.me.at = at;
        }
    }));
    words.0.push(("vankey", |w, n| w.resource_mut::<round::Round>().me.keys = n.first().map_or(1, |n| *n as u8)));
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
    /// Nothing is on a button that already does something else.
    #[test]
    fn every_button_does_one_thing() {
        let all = || oz_arcade::controls::COMMON.iter().chain(super::GAME.deeds);
        let mut pads: Vec<_> = all().filter_map(|d| d.pad).map(|p| format!("{p:?}")).collect();
        let mut keys: Vec<_> = all().flat_map(|d| d.keys).flatten().map(|k| format!("{k:?}")).collect();
        for buttons in [&mut pads, &mut keys] {
            let many = buttons.len();
            buttons.sort();
            buttons.dedup();
            assert_eq!(buttons.len(), many);
        }
    }

    /// The recording can be read, all of it, and begins again at its end.
    #[cfg(feature = "audio")]
    #[test]
    fn the_menu_record_goes_round() {
        use bevy::audio::{AudioSource, Decodable, Source};
        const SECONDS: usize = 183;
        let source = || AudioSource { bytes: super::heard::MENU_RECORD.into() }.decoder();
        let whole = source().count();
        let a_second = source().sample_rate().get() as usize * source().channels().get() as usize;
        assert!(whole.abs_diff(SECONDS * a_second) < a_second, "{whole} samples");
        let (first, again): (Vec<_>, Vec<_>) = (source().skip(a_second * 5).take(a_second).collect(), source().repeat_infinite().skip(whole + a_second * 5).take(a_second).collect());
        assert!(first == again && first.iter().any(|v| v.abs() > 0.02));
    }

    #[test]
    fn it_sounds_right() {
        oz_arcade::speaker::check(&super::GAME);
    }
}
