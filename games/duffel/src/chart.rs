//! The map: the large one with a cursor on it, the small one in the corner, what is marked on both,
//! and the waypoints players put there.

use crate::{
    board::{DIM, GOLD, GREEN, PALE, lean},
    job::Task,
    items::Rarity,
    city::{Kind, Loot, Mood},
    place::{Place, Trade, Way},
    round::{FIRE, Round, TOUCH},
    scene::{NEST, NEXT_ONE, WORK, map_color},
    walker::State,
};
use oz_arcade::{controls::Menu, hud::Pixels, prelude::*};

/// Tiles for a pixel of the map, and how wide it is drawn.
const MAP_TILES: i32 = 1;
const MAP_WIDE: f32 = 600.0;
/// The small one: how wide it is drawn, how far it stands from the corner, and how much of the city it shows.
pub const MINI_WIDE: f32 = 220.0;
const MINI_OFF: Vec2 = Vec2::new(-MINI_WIDE - 18.0, 16.0);
const MINI_METRES: f32 = 80.0;
/// An enemy the police scanner hears of.
const FOE: Vec3 = Vec3::new(1.0, 0.22, 0.16);
/// How near the cursor has to be to something, as a share of the map.
const HOVER: f32 = 0.028;
/// The cursor crosses the whole map with so many radians of looking (a mouse), or in so many seconds (a stick).
const ACROSS_RADIANS: f32 = 1.9;
const ACROSS_SECONDS: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Exit,
    Vault,
    Nest,
    Job,
    Shop,
    Friend,
    Waypoint,
}

/// Something on the map.
#[derive(Clone, Debug)]
pub struct Spot {
    pub at: Vec2,
    pub sort: Sort,
    pub ink: Vec3,
    pub name: String,
    pub about: String,
}

/// Whose waypoints this player sees, and where they are: one's own, and those of friends.
pub fn waypoints(r: &Round, room: &Room) -> Vec<(u8, Vec2)> {
    let mine = r.me.waypoint.filter(|_| r.me.state != State::Gone).map(|at| (room.me, at));
    let theirs = r.others.iter().filter(|(_, p)| !r.city.free && p.state != State::Gone).filter_map(|(id, p)| p.waypoint.map(|at| (*id, at)));
    theirs.chain(mine).collect()
}

/// All there is to point at. What comes later lies on top.
pub fn spots(r: &Round, room: &Room) -> Vec<Spot> {
    let place = &r.place;
    let mut all: Vec<Spot> = Vec::new();
    let mut add = |at: Vec2, sort: Sort, ink: Vec3, name: String, about: String| all.push(Spot { at, sort, ink, name, about });
    for b in place.buildings.iter().filter(|b| !b.sign.is_empty()) {
        let about = match b.trade {
            Trade::Pharmacy if r.city.outbreak() => "THE BEST PLACE TO LOOK FOR CURES",
            Trade::Bank => "CASH MACHINES, FOR WHO CAN HACK THEM",
            _ => "SOMEWHERE TO SEARCH",
        };
        add(b.lot.middle(), Sort::Shop, b.trade.light(), b.sign.into(), about.into());
    }
    for e in &place.exits {
        let (ink, about) = if e.way == Way::Van { (NEXT_ONE, "NEEDS A VAN KEY. TO THE NEXT DISTRICT, OR HOME") } else { (GREEN, "A WAY HOME. NEEDS NO KEY") };
        add(e.at, Sort::Exit, ink, e.name.into(), about.into());
    }
    add(place.vault.lot.middle(), Sort::Vault, GOLD, "VAULT".into(), "GUARDED. LEGENDARY AND EXOTIC BAGS INSIDE".into());
    for b in r.city.nests() {
        add(b.at, Sort::Nest, NEST, "NEST".into(), "THE DEAD CRAWL OUT OF IT UNTIL IT IS DESTROYED".into());
    }
    let job = &r.city.job;
    for at in job.marks() {
        add(at, Sort::Job, WORK, if job.task == Task::Boss { job.boss_name(r.city.depth) } else { "JOB" }.into(), format!("{}. PAYS A STASH BAG AND A VAN KEY", job.words(r.city.depth)));
    }
    for (id, p) in r.others.iter().filter(|(_, p)| p.state != State::Gone && !r.city.free) {
        add(r.on_map(p.at), Sort::Friend, room.color(*id), room.name(*id), match p.state {
            State::Down => "IS DOWN, AND NEEDS HELP",
            State::Turned => "HAS TURNED, AND NEEDS A CURE",
            _ => "YOUR FRIEND",
        }.into());
    }
    for (id, at) in waypoints(r, room) {
        let mine = id == room.me;
        add(at, Sort::Waypoint, room.color(id), if mine { "YOUR WAYPOINT".into() } else { format!("WAYPOINT OF {}", room.name(id)) }, if mine { "CHOOSE IT AGAIN TO TAKE IT AWAY" } else { "GO AND SEE" }.into());
    }
    all
}

/// What the cursor is on. (A shop only if nothing more important is as near.)
pub fn hovered(r: &Round, room: &Room) -> Option<Spot> {
    let near = HOVER * r.place.metres();
    let far = |s: &Spot| s.at.distance(r.cursor) + if s.sort == Sort::Shop { near * 0.5 } else { 0.0 };
    // (Of two in the same place, the one on top.)
    spots(r, room).into_iter().rev().filter(|s| far(s) < near).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Puts this player's waypoint where the cursor is, or right on what it is on; or takes it away if it is
/// there already. Whether there is one now.
pub fn pin(r: &mut Round, room: &Room) -> bool {
    let near = HOVER * r.place.metres();
    r.me.waypoint = if r.me.waypoint.is_some_and(|at| at.distance(r.cursor) < near) { None } else { Some(hovered(r, room).map_or(r.cursor, |s| s.at)) };
    r.me.waypoint.is_some()
}

/// How far the cursor goes this frame, as a share of the map.
pub fn steps(play: &Play, menu: &Menu, settings: &Settings, dt: f32) -> Vec2 {
    let look = Vec2::new(play.look.x, -play.look.y);
    if menu.device.is_pad() {
        // (However fast one likes to look around, a cursor is a cursor.)
        let speed = crate::round::LOOK_A_SECOND * Vec2::new(settings.get("look_x"), settings.get("look_y") * if settings.on("look_flip") { -1.0 } else { 1.0 });
        return look / (speed * dt.max(1e-4)) * dt / ACROSS_SECONDS;
    }
    look * Vec2::new(1.0, if settings.on("mouse_flip") { -1.0 } else { 1.0 }) / ACROSS_RADIANS
}

/// A filled arrowhead by its middle, that way. (Things hung from a share of the screen are not moved apart
/// when all is drawn larger; so that is done here.)
pub fn arrow(hud: &mut Hud, at: At, off: Vec2, way: Vec2, size: f32, ink: Vec3, alpha: f32) {
    /// The shape leaves some air around it.
    const AIR: f32 = 1.5;
    let grown = if matches!(at, At::Share(_)) { hud.grow() } else { 1.0 };
    for (size, ink, alpha) in [(size + 3.5, Vec3::splat(0.01), alpha * 0.75), (size, ink, alpha)] {
        hud.dart(at, off * grown, size * AIR, ink, alpha, way.y.atan2(way.x));
    }
}

/// What stands for something that matters, the same on both maps: a letter on its color, with a dark rim.
fn badge(hud: &mut Hud, at: At, off: Vec2, s: &Spot, size: f32) {
    let dark = Vec3::splat(0.01);
    let letter = match s.sort {
        Sort::Job => "!",
        Sort::Nest => "N",
        // (Gold, and nothing on it: a $ looks like an S.)
        Sort::Vault => "",
        Sort::Exit if s.ink == NEXT_ONE => "V",
        _ => "S",
    };
    if matches!(s.sort, Sort::Exit | Sort::Vault) {
        hud.diamond(at, off, size * 1.25 + 3.0, dark, 0.9);
        hud.diamond(at, off, size * 1.25, s.ink, 1.0);
    } else {
        hud.disc(at, off, size + 2.5, dark, 0.9, 0.0);
        hud.disc(at, off, size, s.ink, 1.0, 0.0);
    }
    let tall = size * 1.45;
    hud.rise();
    lean(hud, at, off - Vec2::Y * tall * 0.62, tall, dark, 1.0, letter, true, 0.5);
}

/// The city from above, a pixel for a tile, so that even thin walls are on it.
fn picture(place: &Place) -> (u64, u32) {
    (place.seed ^ 0x3a9 ^ (place.land as u64) << 48, (place.land / MAP_TILES) as u32)
}
fn paint(place: &Place, side: u32) -> Pixels {
    Pixels { size: UVec2::splat(side), all: (0..side * side).map(|i| map_color(place, (i % side) as i32 * MAP_TILES, (i / side) as i32 * MAP_TILES)).collect() }
}

/// The large one.
pub fn map(r: &Round, room: &Room, menu: &Menu, settings: &Settings, hud: &mut Hud) {
    let half = MAP_WIDE * 0.5;
    let place = &r.place;
    hud.rise();
    hud.plate(At::Middle, Vec2::splat(-half - 12.0), Vec2::new(MAP_WIDE + 24.0, MAP_WIDE + 24.0), Vec3::splat(0.01), 0.90, 10.0);
    let (key, side) = picture(place);
    hud.picture(At::Middle, Vec2::splat(-half), Vec2::splat(MAP_WIDE), 1.0, key, || paint(place, side));
    hud.smooth();
    hud.rounded(6.0);
    hud.rise();
    let on = |p: Vec2| p / place.metres() * MAP_WIDE - half;
    let over = hovered(r, room);
    for d in r.city.drops.iter().filter(|d| d.at.distance(r.me.at) < 60.0 && !place.in_house(d.at)) {
        if let Loot::Bag(rarity) = d.loot {
            hud.disc(At::Middle, on(d.at), 4.0, Rarity::color(rarity), 1.0, 0.0);
        }
    }
    for s in spots(r, room) {
        let at = on(s.at);
        match s.sort {
            Sort::Shop => hud.disc(At::Middle, at, 3.0, s.ink, 0.9, 0.0),
            Sort::Friend => hud.disc(At::Middle, at, 6.0, s.ink, 1.0, 0.0),
            Sort::Waypoint => {
                arrow(hud, At::Middle, at - Vec2::Y * 9.0, Vec2::Y, 16.0, s.ink, 1.0);
                hud.disc(At::Middle, at, 7.0, s.ink, 1.0, 2.0);
            }
            Sort::Exit | Sort::Vault | Sort::Nest | Sort::Job => {
                badge(hud, At::Middle, at, &s, 10.0);
                lean(hud, At::Middle, at + Vec2::new(0.0, 13.0), 12.0, s.ink, 1.0, if s.sort == Sort::Job { "JOB".into() } else { s.name }, true, 0.5);
            }
        }
    }
    let me = on(r.on_map(r.me.at));
    hud.disc(At::Middle, me, 11.0, Vec3::ONE, 1.0, 2.0);
    arrow(hud, At::Middle, me, r.me.aim.normalize_or(Vec2::Y), 13.0, room.color(room.me), 1.0);

    // The cursor, and what it is on.
    hud.rise();
    let at = on(r.cursor);
    let held = over.as_ref().map_or(at, |s| on(s.at));
    if over.is_some() {
        hud.disc(At::Middle, held, 15.0, Vec3::ONE, 1.0, 2.5);
    }
    for turn in 0..4 {
        let way = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_2);
        hud.tick(At::Middle, at + way * 10.0, if turn % 2 == 0 { Vec2::new(11.0, 4.0) } else { Vec2::new(4.0, 11.0) }, Vec3::splat(0.01), 0.8, 0.0);
        hud.tick(At::Middle, at + way * 10.0, if turn % 2 == 0 { Vec2::new(9.0, 2.0) } else { Vec2::new(2.0, 9.0) }, Vec3::ONE, 1.0, 0.0);
    }
    hud.disc(At::Middle, at, 2.0, Vec3::ONE, 1.0, 0.0);
    if let Some(s) = over {
        // (On the side where there is room.)
        let wide = (s.name.len() as f32 * 11.0 + 80.0).max(s.about.len() as f32 * 7.6) + 24.0;
        let corner = Vec2::new((held.x - wide * 0.5).clamp(-half, half - wide), if held.y > 0.0 { held.y - 84.0 } else { held.y + 30.0 });
        hud.plate(At::Middle, corner, Vec2::new(wide, 54.0), Vec3::splat(0.01), 0.94, 7.0);
        hud.rim(At::Middle, corner, Vec2::new(wide, 54.0), s.ink, 0.9, 7.0, 1.5);
        lean(hud, At::Middle, corner + Vec2::new(12.0, 7.0), 17.0, s.ink, 1.0, s.name, true, 0.0);
        lean(hud, At::Middle, corner + Vec2::new(wide - 12.0, 9.0), 14.0, PALE, 1.0, format!("{:.0} M", s.at.distance(r.on_map(r.me.at))), false, 1.0);
        lean(hud, At::Middle, corner + Vec2::new(12.0, 31.0), 13.0, PALE, 1.0, s.about, false, 0.0);
    }
    hud.plate(At::Middle, Vec2::new(-half, half - 26.0), Vec2::new(MAP_WIDE, 26.0), Vec3::splat(0.01), 0.85, 0.0);
    let (moves, puts) = if menu.device.is_pad() { ("RIGHT STICK", TOUCH) } else { ("MOUSE", FIRE) };
    lean(hud, At::Middle, Vec2::new(0.0, half - 20.0), 13.0, PALE, 1.0, format!("{moves}: CURSOR   {}: WAYPOINT, OR TAKE IT AWAY   {}: CLOSE", menu.prompt(settings, puts), menu.prompt(settings, crate::round::MAP)), false, 0.5);
}

/// The part of the city the small one shows, so that it never looks past the edge.
fn window(place: &Place, at: Vec2) -> Rect {
    let half = Vec2::splat(MINI_METRES * 0.5);
    Rect::from_center_half_size(at.clamp(half, (Vec2::splat(place.metres()) - half).max(half)), half)
}

/// The small one, in the corner.
pub fn minimap(r: &Round, room: &Room, hud: &mut Hud) {
    let place = &r.place;
    let (watched, _) = r.watched();
    let seen = window(place, watched);
    hud.plate(At::TopRight, MINI_OFF - 4.0, Vec2::splat(MINI_WIDE + 8.0), Vec3::splat(0.01), 0.75, 8.0);
    let (key, side) = picture(place);
    let pixels = side as f32 / place.metres();
    hud.picture(At::TopRight, MINI_OFF, Vec2::splat(MINI_WIDE), 0.92, key, || paint(place, side));
    hud.smooth();
    hud.rounded(7.0);
    hud.cut(Rect::from_corners(seen.min * pixels, seen.max * pixels));
    hud.rise();
    // (What matters stays at the rim when it is farther away.)
    let on = |p: Vec2| (p - seen.min) / MINI_METRES * MINI_WIDE;
    let inside = |q: Vec2| q.cmpge(Vec2::ZERO).all() && q.cmple(Vec2::splat(MINI_WIDE)).all();
    let rim = |q: Vec2| q.clamp(Vec2::splat(7.0), Vec2::splat(MINI_WIDE - 7.0));
    for d in &r.city.drops {
        if let (Loot::Bag(rarity), true) = (d.loot, inside(on(d.at))) {
            hud.disc(At::TopRight, MINI_OFF + on(d.at), 3.5, Rarity::color(rarity), 1.0, 0.0);
        }
    }
    for s in spots(r, room) {
        let q = on(s.at);
        let stays = matches!(s.sort, Sort::Waypoint | Sort::Friend | Sort::Job | Sort::Nest);
        if !stays && !inside(q) {
            continue;
        }
        let at = MINI_OFF + rim(q);
        match s.sort {
            // (Faint: there are many of them.)
            Sort::Shop => hud.disc(At::TopRight, at, 2.0, s.ink, 0.55, 0.0),
            Sort::Friend => hud.disc(At::TopRight, at, 5.0, s.ink, 1.0, 0.0),
            // (Out of the picture: that way.)
            Sort::Waypoint if !inside(q) => arrow(hud, At::TopRight, at, (q - rim(q)).normalize_or(Vec2::Y), 13.0, s.ink, 1.0),
            Sort::Waypoint => {
                hud.disc(At::TopRight, at, 6.0, s.ink, 1.0, 2.0);
                hud.disc(At::TopRight, at, 2.0, s.ink, 1.0, 0.0);
            }
            Sort::Job | Sort::Nest if !inside(q) => {
                // (Its badge, a little in from the rim, and an arrow that way behind it.)
                let way = (q - Vec2::splat(MINI_WIDE * 0.5)).normalize_or(Vec2::Y);
                let size = if s.sort == Sort::Job { 9.5 } else { 7.5 };
                let at = MINI_OFF + q.clamp(Vec2::splat(21.0), Vec2::splat(MINI_WIDE - 21.0));
                arrow(hud, At::TopRight, at + way * (size + 6.0), way, 11.0, s.ink, 1.0);
                badge(hud, At::TopRight, at, &s, size);
            }
            Sort::Exit | Sort::Vault | Sort::Nest | Sort::Job => badge(hud, At::TopRight, at, &s, if s.sort == Sort::Job { 11.0 } else { 9.0 }),
        }
    }
    // (What the police scanner at home hears of.)
    if r.me.state == State::Up {
        let heard = r.city.bodies.iter().filter(|b| b.mood != Mood::Dead && b.kind != Kind::Folk && b.kind != Kind::Nest && !b.is_peaceful() && b.at.distance(r.me.at) < r.me.perks.scan);
        for q in heard.map(|b| on(b.at)).filter(|q| inside(*q)) {
            hud.disc(At::TopRight, MINI_OFF + q, 3.5, FOE, 1.0, 0.0);
        }
    }
    if r.me.state != State::Gone {
        arrow(hud, At::TopRight, MINI_OFF + on(r.me.at), r.me.aim.normalize_or(Vec2::Y), 13.0, room.color(room.me), 1.0);
    }
    hud.rim(At::TopRight, MINI_OFF - 4.0, Vec2::splat(MINI_WIDE + 8.0), DIM, 0.8, 8.0, 2.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Kit;

    #[test]
    fn a_waypoint_goes_where_the_cursor_is_and_away_again() {
        let (mut r, room) = (Round::new(&Kit::default()), Room::default());
        assert!(waypoints(&r, &room).is_empty());
        // On something: right on it. It is there for others too.
        let van = r.place.exits.iter().find(|e| e.way == Way::Van).copied().unwrap();
        r.cursor = van.at + Vec2::new(1.0, 0.5);
        assert_eq!(hovered(&r, &room).map(|s| s.at), Some(van.at));
        assert!(pin(&mut r, &room));
        assert_eq!((r.me.waypoint, r.me.pose().waypoint), (Some(van.at), Some(van.at)));
        // Somewhere else it is moved; where it is, it goes.
        r.cursor = r.place.starts[0];
        assert!(pin(&mut r, &room) && r.me.waypoint.unwrap().distance(r.cursor) < HOVER * r.place.metres());
        r.cursor = r.me.waypoint.unwrap();
        assert!(!pin(&mut r, &room) && r.me.waypoint.is_none());
        // It means nothing in the next city.
        assert!(pin(&mut r, &room));
        let place = r.place;
        r.me.arrive(&place, 2, 0);
        assert!(r.me.waypoint.is_none());
    }

    #[test]
    fn the_small_map_never_looks_past_the_edge() {
        let place = Place::new(5);
        for at in [Vec2::ZERO, Vec2::splat(place.metres()), Vec2::new(3.0, 90.0), Vec2::splat(-50.0)] {
            let seen = window(&place, at);
            assert!(seen.min.min_element() >= 0.0 && seen.max.max_element() <= place.metres() && (seen.width() - MINI_METRES).abs() < 0.01);
        }
    }

    /// The job, the ways out and friends' marks can all be pointed at, and say what they are.
    #[test]
    fn everything_marked_can_be_hovered() {
        let (mut r, room) = (Round::new(&Kit::default()), Room::default());
        for s in spots(&r, &room).into_iter().filter(|s| s.sort != Sort::Shop) {
            r.cursor = s.at;
            let over = hovered(&r, &room).unwrap();
            assert!(over.at.distance(s.at) < 1.0 && !over.name.is_empty() && !over.about.is_empty(), "{}", s.name);
        }
    }
}
