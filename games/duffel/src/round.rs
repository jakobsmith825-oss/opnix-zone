//! One trip into the city as this machine sees it: the place, all who are in it, and its own player.
//!
//! Alone or together is the same here. This machine moves its own player and [`Room::say`]s what
//! they did; whoever hosts hears it, moves the city on and [`Room::tell`]s everyone what came of it.
//! Alone, one hosts a room with nobody else in it.

use crate::{
    chart,
    city::{City, Did, News},
    job::STREET_DOOR,
    kit::{Kit, Outcome},
    pages::RESULT,
    place::{Place, Tile},
    quarter::Quarter,
    ride::RIDE_SECONDS,
    shots::{Landed, Shot, Who, fly},
    walker::{Autopilot, Busy, Drive, End, Fx, Hands, Pose, State, Walker},
    wheel::{self, Turn, Wheel},
};
use std::collections::HashMap;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use oz_arcade::{controls::Menu, prelude::*};

pub const FIRE: Do = Do::first(0);
pub const FOCUS: Do = Do::first(1);
pub const TOUCH: Do = Do::first(2);
pub const RUN: Do = Do::first(3);
pub const RELOAD: Do = Do::first(4);
pub const HEAL: Do = Do::first(5);
pub const NEXT: Do = Do::first(6);
pub const DRAW: [Do; 3] = [Do::first(7), Do::first(8), Do::first(9)];
pub const MAP: Do = Do::first(10);
pub const LAY: Do = Do::first(11);
pub const PICK: Do = Do::first(12);
pub const HOME: Do = Do::first(13);
pub const HOLSTER: Do = Do::first(14);
pub const LIGHT: Do = Do::first(15);

/// How much of the city is seen from top to bottom, in metres.
pub const VIEW_METRES: f32 = 17.0;
/// How far behind the camera stands for each metre it is up.
pub const TILT: f32 = 0.90;
/// How long the end is looked at before the page about it comes.
const END_SECONDS: f32 = 3.5;
/// What [`Play::look`] counts for a pixel, and for a full stick in a second.
const LOOK_A_PIXEL: f32 = 0.0022;
pub const LOOK_A_SECOND: Vec2 = Vec2::new(3.6, 2.6);
/// The city behind the title.
pub const TITLE_SEED: u64 = 11;

/// What the host chose.
#[derive(Resource, Clone, Copy, Default, PartialEq, Debug)]
pub struct Rules {
    /// Everyone against everyone.
    pub free: bool,
}

/// How the last trip went, for the page after it.
#[derive(Clone)]
pub struct Last {
    pub end: End,
    pub by: Option<String>,
    pub seconds: f32,
    pub xp: i32,
    pub kills: u32,
    pub looters: u32,
    /// How many districts were seen, and jobs done.
    pub depth: u32,
    pub jobs: u32,
    pub bags: Vec<crate::items::Rarity>,
    /// Bags that vans took home before.
    pub sent: Vec<crate::items::Rarity>,
    pub lost_bags: usize,
    /// So many van keys came home, or were lost; and it was a van that brought one there.
    pub keys: u8,
    pub lost_keys: u8,
    pub by_van: bool,
    /// Dollars brought home, or lost.
    pub cash: u32,
    pub outcome: Outcome,
}

#[derive(Resource)]
pub struct Round {
    no: u32,
    pub place: Place,
    pub city: City,
    /// A guest: the newest copy the host sent. Until the first one nobody knows which city it is.
    newest: Option<City>,
    known: bool,
    pub me: Walker,
    pub others: Vec<(u8, Pose)>,
    /// What flies, as far as eyes can tell.
    pub shots: Vec<Shot>,
    /// What happened in this frame: to this player, to everyone, and where shots landed.
    pub fx: Vec<Fx>,
    pub news: Vec<News>,
    pub landed: Vec<Landed>,
    pub bot: Option<Autopilot>,
    /// Always the same city, for scripts.
    pub seed: Option<u64>,
    pub map: bool,
    /// The wheel of medicine, while its button is down.
    pub wheel: Option<Wheel>,
    /// Where on the map the cursor is, in metres of the city.
    pub cursor: Vec2,
    /// Seconds since the van drove off, while it does; and in the frame before.
    pub rode: f32,
    pub rode_before: f32,
    /// The same for the way home.
    pub home_before: f32,
    /// Since one arrived in this district.
    pub here: f32,
    pub on_road: bool,
    /// How many bags the last van took to the hideout.
    pub sent_now: usize,
    /// What is played behind the menus.
    pub show: Option<crate::show::Show>,
    /// The host: how everybody else was seen last, and whose things lie in the street because they were gone.
    seen: HashMap<u8, Pose>,
    emptied: Vec<u8>,
    /// Seconds since this player's end, and since everybody's.
    pub after: f32,
    over: f32,
    pub last: Option<Last>,
}

impl FromWorld for Round {
    fn from_world(world: &mut World) -> Self {
        let kit = world.get_resource::<Kit>().cloned().unwrap_or_default();
        Self::new(&kit)
    }
}

impl Round {
    pub fn new(kit: &Kit) -> Self {
        let place = Place::new(TITLE_SEED);
        Self {
            no: 0, city: City::new(&place, 1, false, TITLE_SEED, 1), newest: None, known: false, me: Walker::new(&place, kit, 0, 0), place, others: Vec::new(), shots: Vec::new(), fx: Vec::new(), news: Vec::new(), landed: Vec::new(),
            bot: None, seed: None, map: false, wheel: None, cursor: Vec2::ZERO, rode: 0.0, rode_before: 0.0, home_before: 0.0, here: 0.0, on_road: false, sent_now: 0, show: None, seen: HashMap::new(), emptied: Vec::new(), after: 0.0, over: 0.0, last: None,
        }
    }
    /// Whether what is looked at is in the house: then one looks out of somebody's eyes.
    pub fn indoors(&self) -> bool {
        self.place.in_house(self.watched().0)
    }
    /// Where that is on a map: whoever is in the house is at its door in the street.
    pub fn on_map(&self, at: Vec2) -> Vec2 {
        if self.place.in_house(at) { self.city.job.sites[STREET_DOOR] } else { at }
    }
    /// The host looks who is gone without having got out or died: what they had is there for the others.
    fn miss(&mut self, room: &mut Room) {
        let here: Vec<u8> = room.here().collect();
        self.emptied.retain(|id| {
            let back = here.contains(id);
            if back {
                room.tell(&News::Emptied(*id));
            }
            !back
        });
        let gone: Vec<u8> = self.seen.keys().copied().filter(|id| !here.contains(id)).collect();
        for (id, pose) in gone.into_iter().filter_map(|id| Some((id, self.seen.remove(&id)?))) {
            if pose.load != default() {
                self.city.abandon(&self.place, &pose);
                self.emptied.push(id);
                room.tell(&News::Left(id, pose.at));
            }
        }
        // (On the road nobody is anywhere yet.)
        if self.city.ride <= 0.0 {
            self.seen.extend(self.others.iter().copied());
        }
    }
    /// Whom one looks at: oneself, or after that a friend who is still in there.
    pub fn watched(&self) -> (Vec2, Option<u8>) {
        if self.me.state == State::Gone && if self.me.home.is_some() { !self.me.rides() } else { self.after > 2.0 } && let Some((id, p)) = self.others.iter().find(|(_, p)| p.state != State::Gone) {
            return (p.at, Some(*id));
        }
        (self.me.at, None)
    }
    /// The first district of a trip, or the next one with all one has on.
    fn enter(&mut self, kit: &mut Kit, profile: &mut Profile, me: u8, (seed, depth): (u64, u32), free: bool, players: usize) {
        // (Against each other, everybody begins somewhere else: no road for one of them alone.)
        self.place = Place::of(seed, depth > 1 && !free);
        self.city = City::new(&self.place, players, free, seed, depth);
        let start = if free { me as usize } else { 0 };
        if self.known {
            let before = self.me.sent.len();
            self.me.arrive(&self.place, depth, start);
            self.fx.push(Fx::Onward(depth));
            // (Written down at once: whatever happens from here on, they are in the hideout.)
            let sent = &self.me.sent[before..];
            self.sent_now = sent.len();
            if !sent.is_empty() {
                kit.deposit(sent);
                kit.save(profile);
            }
        } else {
            self.me = Walker::new(&self.place, kit, me, start);
            self.me.depth = depth;
        }
        // (What a robot had in mind was somewhere in the district before.)
        self.bot = self.bot.take().map(|_| default());
        self.shots.clear();
        (self.map, self.here) = (false, 0.0);
        self.known = true;
    }
    pub fn name_of(&self, who: Who, room: &Room) -> String {
        match who {
            Who::Player(id) => room.name(id),
            Who::Body(id) => self.city.bodies.iter().find(|b| b.id == id).map_or("SOMEBODY", |b| b.kind.name()).into(),
        }
    }
}

/// Where the van goes from here.
pub fn next_seed(seed: u64, depth: u32) -> u64 {
    let mut next = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(17) ^ depth as u64;
    // (Never to one that looks like this.)
    while Quarter::of(next) == Quarter::of(seed) {
        next = next.wrapping_add(0x9e37_79b9);
    }
    next
}

/// What is counted over all trips; a new character begins them anew.
pub const RECORDS: [&str; 6] = ["trips", "homes", "kills", "jobs", "deepest", "longest"];

/// What is in hand this frame, as the player wants it.
fn hands(play: &Play, menu: &Menu, settings: &Settings, me: &Walker, place: &Place, city: &City, dt: f32) -> Hands {
    let step = Vec2::new(play.step.x, -play.step.y);
    let mut hands = Hands {
        step, fire: play.held(FIRE), focus: play.held(FOCUS), run: play.held(RUN), reload: play.hit(RELOAD), touch: play.hit(TOUCH), holds: play.held(TOUCH), heal: play.hit(HEAL), next: play.hit(NEXT), lay: play.hit(LAY), pick: play.hit(PICK) as i32, home: play.hit(HOME), holster: play.hit(HOLSTER), light: play.hit(LIGHT), cure: false, take: None, drop: None,
        draw: DRAW.iter().position(|d| play.hit(*d)), aim: Vec2::ZERO, point: None, pitch: None,
    };
    if me.outside.is_some() {
        by_eye(&mut hands, play, menu, settings, me, place, city, dt);
        return hands;
    }
    if !menu.device.is_pad() {
        // (As far on the ground as the mouse went on a screen 1080 pixels high.)
        hands.aim = Vec2::new(play.look.x, -play.look.y) * (VIEW_METRES / 1080.0 / LOOK_A_PIXEL);
        // (One looks at the ground at a slant: what is a metre up the screen is more of one down there.)
        hands.aim.y *= (1.0 + TILT * TILT).sqrt();
        if settings.on("mouse_flip") {
            hands.aim.y *= -1.0;
        }
        return hands;
    }
    // The stick points: how far it is pushed is how far away.
    let speed = LOOK_A_SECOND * Vec2::new(settings.get("look_x"), settings.get("look_y") * if settings.on("look_flip") { -1.0 } else { 1.0 });
    let push = Vec2::new(play.look.x, -play.look.y) / (speed * dt.max(1e-4));
    const PUSHED: f32 = 0.25;
    if push.length() > PUSHED {
        let mut to = push.normalize() * (4.0 + 9.0 * push.length().min(1.0));
        // And a little help: it means whoever is nearly in that direction.
        let wide = 0.20 * settings.get("aim_help");
        let off = |at: Vec2| to.angle_to(at - me.at).abs();
        let meant = city
            .bodies
            .iter()
            .filter(|b| b.mood != crate::city::Mood::Dead && b.kind != crate::city::Kind::Folk)
            .map(|b| b.at)
            .filter(|at| at.distance(me.at) < 20.0 && off(*at) < wide && place.sees(me.at, *at))
            .min_by(|a, b| off(*a).total_cmp(&off(*b)));
        if let Some(at) = meant {
            to = at - me.at;
        }
        hands.point = Some(to);
    } else if step.length() > 0.3 && !hands.fire && !hands.focus {
        hands.point = Some(step.normalize() * 6.0);
    }
    hands
}

/// In the house one looks out of one's own eyes: what aimed turns the head, and ahead is where one looks.
#[expect(clippy::too_many_arguments, reason = "as the one it is a part of")]
fn by_eye(hands: &mut Hands, play: &Play, menu: &Menu, settings: &Settings, me: &Walker, place: &Place, city: &City, dt: f32) {
    /// Slower while one aims steadily.
    const STEADY: f32 = 0.55;
    /// A pad is helped towards whoever is so near to where it aims, in radians, so much of the way in a second.
    const HELP: (f32, f32) = (0.16, 5.0);
    const CHEST_METRES: f32 = 1.35;
    let look = play.look * (1.0 - (1.0 - STEADY) * me.focus);
    // (Yaw grows to the left of who looks along it.)
    let (mut yaw, mut pitch) = (me.yaw() - look.x, me.pitch + look.y);
    if menu.device.is_pad() && (hands.fire || hands.focus || look != Vec2::ZERO) {
        let wide = HELP.0 * settings.get("aim_help");
        let off = |at: Vec2| crate::walker::turn(yaw, (at.x - me.at.x).atan2(at.y - me.at.y));
        let meant = city.bodies.iter().filter(|b| b.mood != crate::city::Mood::Dead && b.at.distance(me.at) < 20.0 && off(b.at).abs() < wide && place.sees(me.at, b.at)).map(|b| b.at).min_by(|a, b| off(*a).abs().total_cmp(&off(*b).abs()));
        if let Some(at) = meant {
            let k = (HELP.1 * dt).min(1.0);
            let level = ((CHEST_METRES - crate::shots::EYE_METRES) / at.distance(me.at).max(0.5)).atan();
            (yaw, pitch) = (yaw + off(at) * k, pitch + (level - pitch) * k * 0.5);
        }
    }
    let ahead = crate::shots::ahead(yaw);
    // Left and right of that, and to and fro.
    hands.step = ahead.perp() * hands.step.x + ahead * -hands.step.y;
    // (What bursts is thrown as far as one sees, or to where one looks at the floor.)
    const FAR_METRES: f32 = 17.0;
    let wall = place.ray(me.at, me.at + ahead * FAR_METRES, Tile::stops_shots).map_or(FAR_METRES, |(far, _)| far);
    let floor = if pitch < -0.05 { crate::shots::EYE_METRES / (-pitch).tan() } else { FAR_METRES };
    (hands.aim, hands.point, hands.pitch) = (Vec2::ZERO, Some(ahead * wall.min(floor).max(1.5)), Some(pitch));
}

/// What a mouse wheel has turned that is not a whole notch yet, and for how long it is not listened to.
#[derive(Default)]
pub struct Turned(f32, f32);

/// How many things further the wheel was turned: towards oneself is on. One at a time, or some would be jumped over:
/// there are mice, and systems (X11), that tell of one notch twice.
fn notches(wheel: &AccumulatedMouseScroll, turned: &mut Turned, dt: f32) -> i32 {
    /// Touchpads count pixels.
    const PIXELS_A_NOTCH: f32 = 60.0;
    /// Nobody turns it on purpose twice within so short a time.
    const ECHO_SECONDS: f32 = 0.035;
    turned.1 -= dt;
    let by = -wheel.delta.y / if wheel.unit == MouseScrollUnit::Pixel { PIXELS_A_NOTCH } else { 1.0 };
    if turned.1 > 0.0 || by == 0.0 {
        return 0;
    }
    if by * turned.0 < 0.0 {
        turned.0 = 0.0;
    }
    turned.0 += by;
    if turned.0.abs() < 1.0 {
        return 0;
    }
    let way = turned.0.signum() as i32;
    *turned = Turned(0.0, ECHO_SECONDS);
    way
}

#[expect(clippy::too_many_arguments, reason = "a system asks for what it needs")]
pub fn run(mut round: ResMut<Round>, mut room: ResMut<Room>, mut kit: ResMut<Kit>, rules: Res<Rules>, shell: Option<ResMut<Shell>>, mut profile: ResMut<Profile>, play: Res<Play>, menu: Res<Menu>, settings: Res<Settings>, time: Res<Time>, wheel: Option<Res<AccumulatedMouseScroll>>, mut turned: Local<Turned>) {
    let notches = wheel.filter(|_| shell.as_ref().is_none_or(|s| !s.busy())).map_or(0, |w| notches(&w, &mut turned, time.delta_secs()));
    let r = &mut *round;
    r.fx.clear();
    r.landed.clear();
    r.show = None;
    if r.no != room.round() {
        // Another city each time.
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64);
        (r.no, r.after, r.over, r.newest, r.last, r.map, r.wheel) = (room.round(), 0.0, 0.0, None, None, false, None);
        r.others.clear();
        r.seen.clear();
        r.emptied.clear();
        r.known = false;
        if room.hosting() {
            r.enter(&mut kit, &mut profile, room.me, (r.seed.unwrap_or(seed), 1), rules.free, room.here().count());
        }
    }
    // (After a hitch nobody is suddenly somewhere else.)
    let dt = time.delta_secs().min(0.05);
    if !room.hosting()
        && let Some((_, newest)) = room.learn::<City>()
    {
        if !r.known || newest.seed != r.city.seed {
            r.enter(&mut kit, &mut profile, room.me, (newest.seed, newest.depth), newest.free, 1);
        }
        newest.catch_up(&mut r.place);
        r.newest = Some(newest);
    }
    if !r.known {
        r.news = room.news();
        return;
    }
    r.others = room.others::<Pose>();
    let friends = !r.city.free;

    // This player.
    if play.hit(MAP) && r.me.asks.is_none() && r.me.home.is_none() {
        (r.map, r.cursor) = (!r.map, r.on_map(r.me.at));
    }
    let mut hands = match &mut r.bot {
        Some(bot) => bot.hands(&r.me, &r.place, &r.city, &r.others, dt),
        None => {
            // (With a menu in front, a button that goes up there means nothing here.)
            r.wheel = r.wheel.filter(|_| shell.as_ref().is_none_or(|s| !s.busy()));
            // (The map has the mouse and the sticks for itself: there the button only ever is pressed shortly.)
            let mut play = play.clone();
            let presses = (play.hit(HEAL), play.held(HEAL) && !r.map);
            let turn = wheel::turn(&mut r.wheel, &mut play, presses, notches, &menu, &settings, &r.me, time.delta_secs());
            let open = r.wheel.is_some_and(|w| w.open());
            let mut hands = hands(&play, &menu, &settings, &r.me, &r.place, &r.city, time.delta_secs());
            // (A question is answered at once.)
            hands.heal = if r.me.asks.is_some() { hands.heal } else { turn == Turn::Tapped };
            hands.take = if let Turn::Takes(extra) = turn { Some(extra) } else { None };
            hands.drop = if let Turn::Drops(extra) = turn { Some(extra) } else { None };
            (hands.fire, hands.focus, hands.lay) = (hands.fire && !open, hands.focus && !open, hands.lay && !open);
            hands
        }
    };
    // (While the wheel of medicine is open, the mouse's own turns that.)
    if r.bot.is_none() && !r.map && !r.wheel.is_some_and(|w| w.open()) {
        hands.pick += notches;
    }
    // (With the map open, what aims moves the cursor on it, and what fires puts a waypoint there. Legs go on.)
    if r.map && r.bot.is_none() {
        r.cursor = (r.cursor + chart::steps(&play, &menu, &settings, time.delta_secs()) * r.place.metres()).clamp(Vec2::ZERO, Vec2::splat(r.place.metres()));
        (hands.aim, hands.point, hands.pitch, hands.fire, hands.focus, hands.touch, hands.home) = (Vec2::ZERO, None, None, false, false, false, false);
        hands.holds &= r.me.busy != Busy::No;
        if play.hit(FIRE) || play.hit(TOUCH) {
            let on = chart::pin(r, &room);
            r.fx.push(Fx::Pins(on));
        }
    }
    let me = Who::Player(room.me);
    r.home_before = r.me.home.map_or(0.0, |h| h.1);
    let (fx, dids) = r.me.step(&r.place, &r.city, &r.others, &hands, dt);
    // (One's own shots are seen at once, not when the host has heard of them.)
    r.shots.extend(fx.iter().filter_map(|fx| if let Fx::Fire(fire) = fx { Some(fire.shots(me)) } else { None }).flatten());
    r.fx.extend(fx);
    room.pose(&r.me.pose());
    dids.iter().for_each(|did| room.say(did));

    // The city.
    if room.hosting() {
        r.miss(&mut room);
        let dids = room.hear::<Did>();
        let mut players = r.others.clone();
        players.push((room.me, r.me.pose()));
        for news in r.city.step(&mut r.place, &players, dids, dt) {
            room.tell(&news);
        }
        // The van takes everybody to the next district.
        if r.city.drives() {
            let next = (next_seed(r.city.seed, r.city.depth), r.city.depth + 1);
            r.enter(&mut kit, &mut profile, room.me, next, r.city.free, players.len());
            room.pose(&r.me.pose());
            players.retain(|(id, _)| *id == room.me);
            r.seen.clear();
        }
        room.publish(|| r.city.told(&players));
    } else if let Some(newest) = &r.newest {
        r.city.follow(newest, dt);
    }

    oz_arcade::crash::doing(format!("DISTRICT {} OF CITY {}, {:?}, {} PEOPLE, {} THINGS ON THE GROUND, {} SHOTS{}{}", r.city.depth, r.city.seed, r.me.state, r.city.bodies.len(), r.city.drops.len(), r.shots.len(), if r.city.ride > 0.0 { ", ON THE ROAD" } else { "" }, if r.me.home.is_some() { ", GOING HOME" } else { "" }));

    r.rode_before = r.rode;
    r.rode = if r.city.ride > 0.0 { RIDE_SECONDS - r.city.ride } else { 0.0 };
    // (Through the gate, it begins anew.)
    let on_road = r.place.on_road(r.me.at);
    r.here = if r.city.ride > 0.0 || r.on_road && !on_road { 0.0 } else { r.here + dt };
    r.on_road = on_road;

    // What came of it all.
    r.news = room.news();
    let mut said = Vec::new();
    for news in &r.news {
        if let News::Fire(who, fire) = news && *who != me {
            r.shots.extend(fire.shots(*who));
        }
        if let News::Shatter(tile) = news {
            r.place.shatter(*tile as usize);
        }
        let (fx, dids) = r.me.hear(news, &r.others, friends);
        r.fx.extend(fx);
        said.extend(dids);
    }
    said.iter().for_each(|did| room.say(did));

    // What is seen to fly.
    let mut players = r.others.clone();
    players.push((room.me, r.me.pose()));
    let marks = r.city.marks(&players);
    let (city, place) = (&r.city, &r.place);
    r.landed = fly(&mut r.shots, place, &marks, |a, b| city.spares(a, b), &mut Vec::new(), dt);

    if let Some(end) = r.me.end {
        if r.after == 0.0 {
            settle(r, end, &room, &mut kit, &mut profile);
            if let Some(mut shell) = shell {
                shell.results = Some(RESULT);
            }
        }
        r.after += dt.max(f32::EPSILON);
    }
    // It is over when nobody is left in there.
    let gone = r.me.state == State::Gone && !r.me.rides() && room.here().filter(|id| *id != room.me).all(|id| r.others.iter().any(|(other, p)| *other == id && p.state == State::Gone && !p.rides));
    r.over = if gone { r.over + dt } else { 0.0 };
    if r.over > END_SECONDS && room.hosting() {
        room.finish();
    }
}

/// Home, or not: what one had along is counted, and kept.
fn settle(r: &mut Round, end: End, room: &Room, kit: &mut Kit, profile: &mut Profile) {
    let haul = r.me.haul();
    let keys = if haul.alive { haul.keys } else { 0 };
    let outcome = kit.settle(&haul);
    let by = r.me.by.filter(|_| end == End::Dead).map(|by| r.name_of(by, room));
    r.last = Some(Last { end, by, seconds: r.me.seconds, xp: haul.xp, kills: r.me.kills, looters: r.me.looters, depth: r.me.depth, jobs: r.me.jobs, lost_bags: if end == End::Dead { r.me.bags.len() } else { 0 }, bags: haul.bags, sent: r.me.sent.clone(), cash: r.me.cash, outcome, keys, lost_keys: if end == End::Dead { r.me.had_keys } else { 0 }, by_van: r.me.drive == Some(Drive::Home) });
    let more = |profile: &mut Profile, key: &str, n: i64| {
        let had = profile.get(key);
        profile.set(key, had + n);
    };
    more(profile, "trips", 1);
    more(profile, "homes", (end == End::Out) as i64);
    more(profile, "kills", r.me.kills as i64);
    more(profile, "jobs", r.me.jobs as i64);
    profile.most("deepest", r.me.depth as i64);
    profile.most("longest", r.me.seconds as i64);
    kit.save(profile);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{city::{Loot, Shout, Temper}, items::{Arm, Rarity}, shots::Fire};
    use oz_core::rng::Rng;
    use oz_arcade::pair::{Pair, once};

    fn dress(w: &mut World) {
        let kit = Kit::default();
        let mut round = Round::new(&kit);
        (round.bot, round.seed) = (Some(default()), Some(4));
        w.insert_resource(round);
        w.insert_resource(kit);
        w.insert_resource(Rules::default());
    }
    fn frame(w: &mut World) {
        if w.resource::<Room>().playing() {
            once(w, run);
        }
    }

    /// Two machines, real sockets, one city.
    #[test]
    fn host_and_guest_share_one_city() {
        let mut pair = Pair::new(&crate::GAME, dress);
        pair.until(300, frame, |p| p.host.resource::<Round>().others.len() == 1 && p.guest.resource::<Round>().others.len() == 1);
        assert_eq!(pair.host.resource::<Round>().place.seed, pair.guest.resource::<Round>().place.seed);
        // The guest finds something, and both know it.
        pair.until(3000, frame, |p| !p.guest.resource::<Round>().city.opened.is_empty() && !p.host.resource::<Round>().city.opened.is_empty());
        // One goes down, a friend gets them up again.
        for w in [&mut pair.host, &mut pair.guest] {
            w.resource_mut::<Round>().city.bodies.clear();
        }
        let at = pair.host.resource::<Round>().me.at;
        pair.guest.resource_mut::<Round>().me.at = at;
        pair.guest.resource_mut::<Round>().me.health = 1.0;
        let hit = News::Hurt { who: Who::Player(pair.guest.resource::<Room>().me), amount: 5.0, by: Who::Body(1), at, bite: false };
        pair.host.resource_mut::<Room>().tell(&hit);
        pair.until(200, frame, |p| p.guest.resource::<Round>().me.state == State::Down);
        pair.until(900, frame, |p| p.guest.resource::<Round>().me.state == State::Up);
        // Bitten once too often, a guest walks with the dead; a cure brings them back with all they had.
        {
            let mut r = pair.guest.resource_mut::<Round>();
            (r.bot, r.me.health, r.me.keys, r.me.infection) = (None, 1e6, 1, 0.9);
            r.me.bags = vec![crate::items::Rarity::Exotic];
        }
        pair.host.resource_mut::<Round>().bot = None;
        pair.host.resource_mut::<Round>().me.health = 1e6;
        let guest = pair.guest.resource::<Room>().me;
        let at = pair.guest.resource::<Round>().me.at;
        let bite = News::Hurt { who: Who::Player(guest), amount: 50.0, by: Who::Body(1), at, bite: true };
        pair.host.resource_mut::<Room>().tell(&bite);
        pair.until(300, frame, |p| p.guest.resource::<Round>().me.state == State::Turned && p.host.resource::<Round>().city.turned(guest).is_some() && p.guest.resource::<Round>().city.turned(guest).is_some());
        (0..40).for_each(|_| pair.until(5, frame, |_| true));
        assert!(pair.host.resource::<Round>().city.turned(guest).is_some(), "the turned body is gone");
        pair.host.resource_mut::<Room>().say(&Did::Cures(guest, false));
        pair.until(300, frame, |p| p.guest.resource::<Round>().me.state == State::Up);
        let back = pair.guest.resource::<Round>();
        assert!(back.me.bags == [crate::items::Rarity::Exotic] && back.me.keys == 1 && back.me.infection == 0.0 && back.me.end.is_none());
        pair.until(100, frame, |p| p.host.resource::<Round>().city.turned(guest).is_none());
        // The guest has a key: the van waits for both, and then both are in the next district.
        let first = pair.host.resource::<Round>().place.seed;
        let van = pair.host.resource::<Round>().place.exits[1].at;
        for w in [&mut pair.host, &mut pair.guest] {
            let mut r = w.resource_mut::<Round>();
            (r.bot, r.me.health) = (None, 1e6);
        }
        pair.guest.resource_mut::<Round>().me.at = van;
        pair.guest.resource_mut::<Round>().me.keys = 2;
        pair.guest.resource_mut::<Round>().me.drive = Some(Drive::Onward);
        pair.until(400, frame, |p| p.guest.resource::<Round>().me.waiting);
        pair.host.resource_mut::<Round>().me.at = van;
        pair.until(1500, frame, |p| p.host.resource::<Round>().city.depth == 2 && p.guest.resource::<Round>().city.depth == 2);
        for w in [&pair.host, &pair.guest] {
            let r = w.resource::<Round>();
            assert!(r.place.seed == next_seed(first, 1) && r.me.depth == 2 && r.me.keys <= 1 && r.me.end.is_none() && r.me.at.distance(r.place.starts[0]) < 4.0);
        }
        // What the guest carried is in their hideout by now, written down, and out of their hands.
        let (r, kit) = (pair.guest.resource::<Round>(), pair.guest.resource::<Kit>());
        assert!(r.me.bags.is_empty() && r.sent_now == 1 && r.me.sent == [crate::items::Rarity::Exotic] && kit.bags[4] == 1);
        assert_eq!(Kit::load(pair.guest.resource::<Profile>()).bags[4], 1);
        for w in [&pair.host, &pair.guest] {
            let r = w.resource::<Round>();
            assert!(r.sent_now == r.me.sent.len());
        }
        // Both take the sewer, and the round is over.
        for w in [&mut pair.host, &mut pair.guest] {
            let mut r = w.resource_mut::<Round>();
            r.me.health = 1e6;
            r.me.at = r.place.exits[0].at;
            r.me.bags = vec![crate::items::Rarity::Rare; r.me.perks.bags];
            r.me.depth = 2;
        }
        // (Each sees the whole way home first.)
        pair.until(1500, frame, |p| p.host.resource::<Round>().last.is_some() && p.guest.resource::<Round>().last.is_some() && !p.guest.resource::<Room>().playing());
        for w in [&pair.host, &pair.guest] {
            assert!(w.resource::<Round>().last.as_ref().is_some_and(|l| l.end == End::Out));
            // (Once, not again at the end.)
            let gold = w.resource::<Round>().me.sent.iter().filter(|b| **b == crate::items::Rarity::Exotic).count();
            assert_eq!(w.resource::<Kit>().bags[4] as usize, gold);
            assert!(w.resource::<Kit>().bags[2] >= 2 && w.resource::<Profile>().get("homes") == 1);
        }
    }

    /// Who closes the game leaves all they had for the others; who comes back does not have it twice.
    #[test]
    fn who_is_gone_leaves_everything_there() {
        use crate::{city::Loot, items::Rarity};
        let mut pair = Pair::new(&crate::GAME, dress);
        for w in [&mut pair.host, &mut pair.guest] {
            w.resource_mut::<Round>().bot = None;
        }
        pair.until(300, frame, |p| p.host.resource::<Round>().others.len() == 1 && p.host.resource::<Round>().city.ride <= 0.0 && p.guest.resource::<Round>().known);
        {
            let mut r = pair.guest.resource_mut::<Round>();
            (r.me.keys, r.me.medkits, r.me.bandages, r.me.cures, r.me.doses, r.me.health) = (2, 1, 0, 1, 1, 1e6);
            r.me.bags = vec![Rarity::Exotic, Rarity::Common];
        }
        pair.host.resource_mut::<Round>().me.health = 1e6;
        let at = pair.guest.resource::<Round>().me.at;
        pair.until(300, frame, |p| p.host.resource::<Round>().others[0].1.load.loot().len() == 7);
        let before = pair.host.resource::<Round>().city.drops.len();
        let (token, port) = (pair.guest.resource::<Settings>().token, pair.host.resource::<Room>().port().unwrap());
        pair.guest.resource_mut::<Room>().leave();
        pair.until(300, frame, |p| p.host.resource::<Round>().city.drops.len() >= before + 7);
        let r = pair.host.resource::<Round>();
        let near = |loot: Loot| r.city.drops.iter().filter(|d| d.loot == loot && d.at.distance(at) < 6.0).count();
        assert!(near(Loot::Bag(Rarity::Exotic)) == 1 && near(Loot::Key) >= 2 && near(Loot::Cure) >= 1 && near(Loot::Dose) >= 1 && near(Loot::Medkit) >= 1);
        // The same one again, whose game still has all of it.
        assert_eq!(pair.guest.resource::<Settings>().token, token);
        pair.guest.resource_scope(|w, mut room: Mut<Room>| room.join(&format!("127.0.0.1:{port}"), &mut w.resource_mut::<Settings>()));
        pair.until(600, frame, |p| p.guest.resource::<Round>().me.bags.is_empty() && p.guest.resource::<Round>().me.keys == 0);
        (0..30).for_each(|_| pair.until(5, frame, |_| true));
        assert!(pair.host.resource::<Round>().city.drops.len() <= before + 8, "it lies there twice");
    }

    /// Whole trips by themselves, over and over: most get somewhere, and none breaks anything.
    #[test]
    fn one_can_live_and_die_in_there() {
        let tune = std::env::var("TUNE").is_ok();
        let trips = if tune { 24 } else { 8 };
        let all: Vec<_> = std::thread::scope(|s| {
            let trips: Vec<_> = (0..trips).map(|seed| s.spawn(move || trip(seed))).collect();
            trips.into_iter().map(|t| t.join().unwrap()).collect()
        });
        if tune {
            all.iter().for_each(|(end, w, opened)| eprintln!("{end:?} in district {}, {} jobs, after {:.0}s: {} XP, {} kills ({} looters), {} bags, {opened} opened, {} medkits, ${}", w.depth, w.jobs, w.seconds, w.xp(), w.kills, w.looters, w.bags.len(), w.medkits, w.cash));
        }
        assert!(all.iter().all(|(end, ..)| end.is_some()), "somebody never got out nor died");
        assert!(all.iter().map(|(_, w, _)| w.kills).sum::<u32>() > trips as u32, "nobody shoots straight");
        assert!(all.iter().map(|(_, w, _)| w.bags.len()).sum::<usize>() > 0, "nobody finds a bag");
    }

    fn trip(seed: u64) -> (Option<End>, Walker, usize) {
        let mut place = Place::new(seed);
        let mut city = City::new(&place, 1, false, seed, 1);
        let mut me = Walker::new(&place, &Kit::default(), 0, 0);
        let mut bot = Autopilot::default();
        let mut heard: Vec<(u8, Did)> = Vec::new();
        const DT: f32 = 1.0 / 30.0;
        for _ in 0..(16.0 * 60.0 / DT) as u32 {
            let hands = bot.hands(&me, &place, &city, &[], DT);
            let (_, dids) = me.step(&place, &city, &[], &hands, DT);
            heard.extend(dids.into_iter().map(|d| (0, d)));
            let news = city.step(&mut place, &[(0, me.pose())], std::mem::take(&mut heard), DT);
            for n in &news {
                heard.extend(me.hear(n, &[], true).1.into_iter().map(|d| (0, d)));
            }
            assert!(me.at.is_finite() && city.bodies.iter().all(|b| b.at.is_finite()) && city.bodies.len() < 220);
            if city.drives() {
                let (seed, depth) = (next_seed(city.seed, city.depth), city.depth + 1);
                place = Place::of(seed, true);
                city = City::new(&place, 1, false, seed, depth);
                me.arrive(&place, depth, 0);
                bot = Autopilot::default();
            }
            if me.end.is_some() {
                break;
            }
        }
        (me.end, me, city.opened.len())
    }

    /// The poorest bag goes for a better one, and the player can choose another.
    #[test]
    fn a_bag_can_be_put_down_and_swapped() {
        use crate::{city::{Drop, Loot}, items::Rarity::*};
        let mut place = Place::new(3);
        let mut city = City::new(&place, 1, false, 3, 1);
        let mut me = Walker::new(&place, &Kit::default(), 0, 0);
        city.bodies.clear();
        me.bags = vec![Rare, Common];
        city.drops.push(Drop { id: 900, at: me.at, loot: Loot::Bag(Legendary) });
        let mut heard = Vec::new();
        let mut go = |me: &mut Walker, city: &mut City, hands: Hands| {
            let (_, dids) = me.step(&place, city, &[], &hands, 0.1);
            heard.extend(dids.into_iter().map(|d| (0, d)));
            city.bodies.clear();
            for n in city.step(&mut place, &[(0, me.pose())], std::mem::take(&mut heard), 0.1) {
                heard.extend(me.hear(&n, &[], true).1.into_iter().map(|d| (0, d)));
            }
        };
        go(&mut me, &mut city, Hands { touch: true, holds: true, ..default() });
        (0..12).for_each(|_| go(&mut me, &mut city, Hands { holds: true, ..default() }));
        assert_eq!(me.bags, [Rare, Legendary]);
        assert!(city.drops.len() == 1 && city.drops[0].loot == Loot::Bag(Common));
        go(&mut me, &mut city, Hands { pick: 1, ..default() });
        go(&mut me, &mut city, Hands { lay: true, ..default() });
        assert!(me.bags == [Rare] && city.drops.iter().any(|d| d.loot == Loot::Bag(Legendary)));
    }

    /// One player, one city, a tenth of a second at a time.
    struct Alone {
        place: Place,
        city: City,
        me: Walker,
        heard: Vec<(u8, Did)>,
        /// Whether anybody else is there.
        quiet: bool,
    }
    impl Alone {
        fn new(seed: u64, kit: &Kit) -> Self {
            let place = Place::new(seed);
            Self { city: City::new(&place, 1, false, seed, 1), me: Walker::new(&place, kit, 0, 0), place, heard: Vec::new(), quiet: true }
        }
        fn go(&mut self, hands: Hands) -> Vec<Fx> {
            // (Whom a test makes too strong to die does not turn either.)
            if self.me.health > 1e5 {
                self.me.infection = 0.0;
            }
            let (mut fx, dids) = self.me.step(&self.place, &self.city, &[], &hands, 0.1);
            self.heard.extend(dids.into_iter().map(|d| (0, d)));
            if self.quiet {
                self.city.bodies.clear();
            }
            for n in self.city.step(&mut self.place, &[(0, self.me.pose())], std::mem::take(&mut self.heard), 0.1) {
                let (more, dids) = self.me.hear(&n, &[], true);
                fx.extend(more);
                self.heard.extend(dids.into_iter().map(|d| (0, d)));
            }
            fx
        }
        fn wait(&mut self, seconds: f32) {
            (0..(seconds * 10.0) as u32).for_each(|_| { self.go(Hands::default()); });
        }
    }

    /// A van does nothing until it is told where to; home keeps the key, onward uses it.
    #[test]
    fn a_van_goes_where_it_is_told() {
        let kit = Kit { keys: 1, ..default() };
        for home in [true, false] {
            let mut a = Alone::new(3, &kit);
            a.me.at = a.place.exits[1].at;
            a.wait(12.0);
            assert!(a.me.keys == 1 && a.me.end.is_none() && !a.city.drives());
            // (First the one, and then the other: the last word counts.)
            a.go(Hands { home: !home, touch: home, ..default() });
            a.wait(2.0);
            a.go(Hands { home, touch: !home, ..default() });
            a.wait(8.0);
            assert!(a.me.end.is_none() && !a.city.drives(), "the clock did not begin anew");
            a.wait(2.0);
            assert_eq!((a.me.end, a.city.drives(), a.me.keys), (home.then_some(End::Out), !home, home as u8));
            let mut after = kit.clone();
            after.settle(&a.me.haul());
            assert_eq!(after.keys, home as u32);
        }
        // A sewer takes one home at once, and the key too.
        let mut a = Alone::new(3, &kit);
        a.me.at = a.place.exits[0].at;
        a.wait(7.0);
        assert!(a.me.end == Some(End::Out) && a.me.haul().keys == 1);
    }

    /// With all guns away one gets farther in the same time, and before one is out of breath; and a pull of
    /// the trigger is enough to have one in hand again.
    #[test]
    fn free_hands_run_faster_and_longer() {
        let run = |holster: bool| {
            let mut a = Alone::new(3, &Kit::default());
            let to = (Vec2::splat(a.place.town_metres() * 0.5) - a.me.at).normalize();
            a.go(Hands { holster, ..default() });
            assert!(a.me.holstered == holster && a.me.pose().empty == holster);
            let (mut seconds, mut fastest) = (0.0, 0.0f32);
            // (There and back again, so that no wall is in the way for long.)
            while !a.me.winded && seconds < 60.0 {
                let was = a.me.at;
                a.go(Hands { run: true, step: if seconds % 2.0 < 1.0 { to } else { -to }, ..default() });
                fastest = fastest.max(was.distance(a.me.at));
                seconds += 0.1;
            }
            (a, seconds, fastest)
        };
        let ((_, short, slow), (mut a, long, fast)) = (run(false), run(true));
        assert!(long > short * 1.5 && fast > slow * 1.1, "{short} s, {slow} and {long} s, {fast}");
        // The first pull draws, and it goes off as soon as it is out.
        assert!(!a.go(Hands { fire: true, ..default() }).iter().any(|f| matches!(f, Fx::Fire(_))) && !a.me.holstered);
        assert!((0..8).any(|_| a.go(Hands { fire: true, ..default() }).iter().any(|f| matches!(f, Fx::Fire(_)))));
    }

    /// With empty bags the first press only chooses; and touchpads need some way for a step.
    #[test]
    fn nothing_is_dropped_by_mistake() {
        let mut a = Alone::new(3, &Kit { keys: 1, ..default() });
        a.go(Hands { lay: true, ..default() });
        assert!(a.me.keys == 1 && a.me.marked == Some(crate::walker::Extra::Key));
        a.go(Hands { lay: true, ..default() });
        assert_eq!(a.me.keys, 0);
        let turn = |unit, y| AccumulatedMouseScroll { unit, delta: Vec2::new(0.0, y) };
        let mut turned = Turned::default();
        const LONG: f32 = 0.1;
        assert_eq!(notches(&turn(MouseScrollUnit::Line, -1.0), &mut turned, LONG), 1);
        // (Told twice, in one frame or in two, it is still one.)
        assert_eq!(notches(&turn(MouseScrollUnit::Line, 2.0), &mut turned, LONG), -1);
        assert_eq!(notches(&turn(MouseScrollUnit::Line, 1.0), &mut turned, 0.007), 0);
        assert_eq!(notches(&turn(MouseScrollUnit::Line, 1.0), &mut turned, LONG), -1);
        let steps: i32 = (0..13).map(|_| notches(&turn(MouseScrollUnit::Pixel, -10.0), &mut turned, LONG)).sum();
        assert_eq!(steps, 2);
    }

    /// From the wheel exactly the one that is meant is dropped, and nobody uses what they dropped.
    #[test]
    fn the_wheel_drops_what_is_meant() {
        use crate::walker::{Busy, Extra};
        let mut a = Alone::new(3, &Kit { keys: 1, ..default() });
        let (big, small, keys) = (a.me.medkits, a.me.bandages, a.me.keys);
        let lies = |a: &Alone| a.city.drops.iter().filter(|d| d.loot == Extra::Bandage.loot() && d.at.distance(a.me.at) < 3.0).count();
        let before = lies(&a);
        a.me.health = 20.0;
        a.go(Hands { take: Some(Extra::Bandage), ..default() });
        assert_eq!(a.me.busy, Busy::Heal);
        a.go(Hands { drop: Some(Extra::Bandage), ..default() });
        assert!((a.me.medkits, a.me.bandages, a.me.keys) == (big, small - 1, keys) && a.me.busy == Busy::No);
        a.go(Hands::default());
        assert_eq!(lies(&a), before + 1);
        assert!(a.go(Hands { drop: Some(Extra::Dose), ..default() }).contains(&Fx::Useless(Extra::Dose)));
        assert_eq!(lies(&a), before + 1);
    }

    /// Three keys go into the pocket, a fourth stays where it is; and a van takes one.
    #[test]
    fn keys_are_carried_in_a_stack() {
        use crate::city::{Drop, Loot};
        let mut a = Alone::new(3, &Kit::default());
        (0..4).for_each(|i| a.city.drops.push(Drop { id: 900 + i, at: a.me.at, loot: Loot::Key }));
        a.wait(6.0);
        assert!(a.me.keys == 3 && a.city.drops.iter().filter(|d| d.loot == Loot::Key).count() == 1);
        a.me.at = a.place.exits[1].at;
        a.go(Hands { touch: true, ..default() });
        for _ in 0..200 {
            if a.city.drives() {
                break;
            }
            a.go(Hands::default());
        }
        assert!(a.city.drives() && a.me.keys == 2);
    }

    /// Bites add up, whatever medkits do; only a cure takes them away; and at the end of it one turns.
    #[test]
    fn bites_infect_and_cures_help() {
        let bite = |a: &mut Alone, bite: bool, friend: bool| {
            let news = News::Hurt { who: Who::Player(0), amount: 26.0, by: Who::Body(1), at: a.me.at, bite };
            let others: Vec<(u8, Pose)> = friend.then(|| (1, a.me.pose())).into_iter().collect();
            a.me.hear(&news, &others, true).0
        };
        let mut a = Alone::new(3, &Kit::default());
        bite(&mut a, false, false);
        assert_eq!(a.me.infection, 0.0);
        let fx = [bite(&mut a, true, false), bite(&mut a, true, false), bite(&mut a, true, false)].concat();
        assert!(fx.contains(&Fx::Infected(0)) && (0.5..0.7).contains(&a.me.infection) && a.me.state == State::Up);
        // A medkit, and time, do nothing for it.
        let had = a.me.infection;
        a.go(Hands { heal: true, ..default() });
        a.wait(20.0);
        assert!(a.me.infection == had && a.me.health > 50.0);
        // A cure does; also with the button for medkits, when one is well otherwise.
        for hands in [Hands { cure: true, ..default() }, Hands { heal: true, ..default() }] {
            (a.me.cures, a.me.infection, a.me.health) = (1, had, a.me.perks.health);
            a.go(hands);
            a.wait(3.0);
            assert!(a.me.infection == 0.0 && a.me.cures == 0);
        }
        // All of it, with a friend there: turned, however well one was. Alone it is the end, or takes a cure.
        for (friend, cures, state) in [(true, 1, State::Turned), (false, 1, State::Up), (false, 0, State::Gone)] {
            let mut a = Alone::new(3, &Kit::default());
            (a.me.infection, a.me.cures) = (0.9, cures);
            bite(&mut a, true, friend);
            assert_eq!(a.me.state, state);
        }
        // Shot down with some of it in the blood one only falls.
        (a.me.infection, a.me.health, a.me.state) = (0.3, 1.0, State::Up);
        bite(&mut a, false, true);
        assert!(a.me.state == State::Down && a.me.infection == 0.3);
    }

    /// Small ones do less, and sooner; a short press takes the one that fits, and the wheel the one that is meant.
    #[test]
    fn nobody_gets_xp_for_standing_around() {
        let mut a = Alone::new(3, &Kit::default());
        for _ in 0..1200 {
            a.go(Hands::default());
        }
        assert_eq!(a.me.xp(), 0);
        // (But for looking through things.)
        let i = (0..a.place.street_spots).find(|i| a.place.spots[*i].find.lock().is_none() && a.place.stand_near(a.place.spots[*i].at, 1.2, &mut Rng::new(1)).is_some_and(|at| a.place.reaches(at, a.place.spots[*i].at, 1.4))).unwrap();
        a.me.at = a.place.stand_near(a.place.spots[i].at, 1.2, &mut Rng::new(1)).unwrap();
        for n in 0..80 {
            a.go(Hands { touch: n == 0, holds: true, ..default() });
        }
        assert!(a.me.xp() > 5, "{} XP for a search", a.me.xp());
    }

    #[test]
    fn shooting_the_harmless_costs_xp_but_never_a_level() {
        let kit = Kit { level: 4, xp: 130, ..default() };
        let mut a = Alone::new(3, &kit);
        a.city.bodies.clear();
        let me = a.me.id;
        let mut fx = Vec::new();
        for kind in [crate::city::Kind::Folk, crate::city::Kind::Looter] {
            fx.extend(a.me.hear(&News::Wronged(me, kind), &[], true).0);
            fx.extend(a.me.hear(&News::Wronged(me + 1, kind), &[], true).0);
        }
        let lost: Vec<u32> = fx.iter().filter_map(|f| if let Fx::Wronged(_, xp) = f { Some(*xp) } else { None }).collect();
        // (100 of the 130, and then what is left.)
        assert_eq!((lost, a.me.xp(), a.me.level()), (vec![100, 30], -130, (4, 0.0)));
        let mut kit = kit;
        kit.gain(a.me.xp());
        assert_eq!((kit.level, kit.xp), (4, 0));
    }

    #[test]
    fn a_peaceful_looter_is_one_until_shot_at() {
        let shots = |a: &Alone| a.city.bodies.iter().map(|b| (b.temper, b.mood)).collect::<Vec<_>>();
        for (temper, shout) in [(Temper::Peaceful, Shout::Peace), (Temper::Hostile, Shout::Bags)] {
            let mut a = Alone::new(3, &Kit::default());
            a.city.bodies.clear();
            (a.quiet, a.me.health) = (false, 1e6);
            let at = a.place.stand_near(a.me.at + Vec2::X * 5.0, 1.5, &mut Rng::new(4)).unwrap();
            a.city.call_looter(temper, at);
            let id = a.city.bodies[0].id;
            a.city.bodies[0].yaw = (a.me.at.x - at.x).atan2(a.me.at.y - at.y);
            let (mut said, mut hit) = (Vec::new(), false);
            // (One who stands with their back to somebody needs a while.)
            for _ in 0..if temper == Temper::Peaceful { 30 } else { 130 } {
                if hit {
                    break;
                }
                a.city.bodies.retain(|b| b.id == id);
                for n in a.city.step(&mut a.place, &[(0, a.me.pose())], Vec::new(), 0.1) {
                    match n {
                        News::Says(_, s) => said.push(s),
                        News::Hurt { who: Who::Player(0), .. } => hit = true,
                        _ => {}
                    }
                }
            }
            assert_eq!(said, [shout], "{:?}", shots(&a));
            assert_eq!(hit, temper == Temper::Hostile, "{temper:?}");
            if temper == Temper::Peaceful {
                let b = &a.city.bodies[0];
                let to = b.at - a.me.at;
                let arm = Arm::plain(crate::items::PISTOL);
                let fire = Fire { at: b.at - to.normalize() * 1.5, yaw: to.x.atan2(to.y), reach: 20.0, arm, spread: 0.0, seed: 1, rise: None };
                let mut news = a.city.step(&mut a.place, &[(0, a.me.pose())], vec![(0, Did::Fire(fire))], 0.1);
                news.extend(a.city.step(&mut a.place, &[(0, a.me.pose())], vec![(0, Did::Fire(fire))], 0.1));
                for _ in 0..3 {
                    news.extend(a.city.step(&mut a.place, &[(0, a.me.pose())], Vec::new(), 0.1));
                }
                assert!(news.iter().any(|n| matches!(n, News::Says(_, Shout::Bags))) && a.city.bodies[0].temper == Temper::Hostile, "{:?}", shots(&a));
                // (It costs something, and only the first time.)
                assert_eq!(news.iter().filter(|n| matches!(n, News::Wronged(0, crate::city::Kind::Looter))).count(), 1);
            }
        }
    }

    #[test]
    fn a_friend_is_cured_on_their_feet() {
        let mut a = Alone::new(3, &Kit::default());
        let mut friend = a.me.pose();
        friend.infection = 0.9;
        (a.me.cures, a.me.doses) = (0, 1);
        let others = [(1u8, friend)];
        let mut told = Vec::new();
        for n in 0..80 {
            let (_, dids) = a.me.step(&a.place, &a.city, &others, &Hands { touch: n == 0, holds: true, ..default() }, 0.1);
            told.extend(dids);
        }
        assert!(told.iter().any(|d| matches!(d, Did::Cures(1, true))) && a.me.doses == 0, "{told:?}");
        // And on the other side of it.
        a.me.infection = 0.9;
        a.me.hear(&News::Eased(0, true), &[], true);
        assert!((a.me.infection - 0.55).abs() < 0.01, "{}", a.me.infection);
        a.me.hear(&News::Eased(0, false), &[], true);
        assert_eq!(a.me.infection, 0.0);
    }

    /// Fire burns on after the shot, and lightning finds the next one, but no citizen.
    #[test]
    fn special_guns_do_what_they_say() {
        use crate::{city::Kind, items::{DRAGON, STORMCALLER}};
        for (gun, special) in [(DRAGON, true), (crate::items::SHOTGUN, false), (STORMCALLER, true), (crate::items::RIFLE, false)] {
            let mut a = Alone::new(3, &Kit::default());
            a.city.bodies.clear();
            let at = a.me.at;
            let yaw = (0..16).map(|i| i as f32 * std::f32::consts::TAU / 16.0).find(|y| a.place.clear_shot(at, at + crate::shots::ahead(*y) * 9.0)).unwrap();
            let way = crate::shots::ahead(yaw);
            a.city.call(Kind::Boss, at + way * 4.0);
            a.city.call(Kind::Folk, at + way * 5.5);
            a.city.call(Kind::Boss, at + way * 7.0);
            let (near, folk, far) = (a.city.bodies[0].id, a.city.bodies[1].id, a.city.bodies[2].id);
            let fire = Fire { at: at + way * 0.5, yaw, reach: 8.0, arm: Arm::own(gun), spread: 0.0, seed: 1, rise: None };
            let (mut burnt, mut arcs, mut hurt) = (0, 0, Vec::new());
            for i in 0..60 {
                let dids = if i == 0 { vec![(0, Did::Fire(fire))] } else { vec![] };
                for news in a.city.step(&mut a.place, &[(0, a.me.pose())], dids, 1.0 / 30.0) {
                    match news {
                        News::Burns(..) => burnt += 1,
                        News::Arc(..) => arcs += 1,
                        News::Hurt { who: Who::Body(id), by: Who::Player(0), .. } => hurt.push(id),
                        _ => {}
                    }
                }
            }
            let hits = |id| hurt.iter().filter(|h| **h == id).count();
            assert!(hits(near) >= 1 && hits(folk) == 0, "{gun}: {hurt:?}");
            if gun == DRAGON {
                assert!(burnt == 1 && hits(near) >= 4, "{burnt} {hurt:?}");
            } else {
                assert_eq!((burnt, arcs, hits(far)), (0, (special as usize), special as usize), "{gun}");
            }
        }
    }

    #[test]
    fn the_last_nest_pays() {
        let seed = (0..200).find(|s| crate::city::is_outbreak(*s, 1)).unwrap();
        let mut a = Alone::new(seed, &Kit::default());
        let nests: Vec<Vec2> = a.city.nests().map(|b| b.at).collect();
        assert!(nests.len() >= 3);
        for (i, at) in nests.iter().enumerate() {
            let before = a.city.drops.iter().filter(|d| d.loot == Loot::Bag(Rarity::Legendary)).count();
            let rocket = Arm { rarity: Rarity::Exotic, ..Arm::plain(crate::items::FOUND - 1) };
            for _ in 0..40 {
                if a.city.nests().all(|b| b.at != *at) {
                    break;
                }
                let fire = Fire { at: *at + Vec2::X * 0.1, yaw: 0.0, reach: 0.2, arm: rocket, spread: 0.0, seed: 1, rise: None };
                for dids in [vec![(0, Did::Fire(fire))], vec![], vec![]] {
                    a.city.step(&mut a.place, &[(0, a.me.pose())], dids, 0.1);
                }
            }
            let more = a.city.drops.iter().filter(|d| d.loot == Loot::Bag(Rarity::Legendary)).count() - before;
            let last = i + 1 == nests.len();
            assert!(if last { more >= 3 } else { more < 3 }, "nest {i} of {}: {more} legendary bags", nests.len());
        }
    }

    #[test]
    fn small_and_big_medicine() {
        use crate::walker::Extra;
        let mut a = Alone::new(3, &Kit::default());
        let full = a.me.perks.health;
        let time = |a: &mut Alone, hands: Hands| {
            a.go(hands);
            let busy = a.me.busy;
            let mut frames = 0;
            while a.me.busy == busy && busy != Busy::No {
                a.go(Hands::default());
                frames += 1;
            }
            frames
        };
        (a.me.medkits, a.me.bandages, a.me.cures, a.me.doses) = (1, 2, 1, 2);
        // A scratch: the small one. Nearly dead: the big one. None of those left: the small one again.
        let mut took = Vec::new();
        for health in [full - 10.0, 10.0, 10.0] {
            a.me.health = health;
            took.push(time(&mut a, Hands { heal: true, ..default() }));
        }
        assert!((a.me.medkits, a.me.bandages) == (0, 0) && took[0] < took[1] && took[2] < took[1]);
        // (A little comes back by itself meanwhile.)
        assert!((39.0..47.0).contains(&a.me.health), "{}", a.me.health);
        // The small cure takes a part, the big one all of it.
        a.me.infection = 0.8;
        time(&mut a, Hands { take: Some(Extra::Dose), ..default() });
        assert!((0.44..0.46).contains(&a.me.infection) && (a.me.doses, a.me.cures) == (1, 1));
        time(&mut a, Hands { take: Some(Extra::Cure), ..default() });
        assert!(a.me.infection == 0.0 && (a.me.doses, a.me.cures) == (1, 0));
        // What one does not need, or has not got, is not used up, and one is told.
        for extra in [Extra::Dose, Extra::Cure, Extra::Medkit] {
            assert!(a.go(Hands { take: Some(extra), ..default() }).contains(&Fx::Useless(extra)));
        }
        assert!(a.me.doses == 1 && a.me.busy == Busy::No);
    }

    /// Medkits, cures and the key can be put down like bags, and do not jump back into the pocket.
    #[test]
    fn everything_can_be_put_down() {
        use crate::walker::Extra;
        let mut a = Alone::new(3, &Kit { keys: 1, ..default() });
        a.me.bags = vec![crate::items::Rarity::Rare];
        (a.me.cures, a.me.medkits, a.me.bandages) = (1, 2, 0);
        let mut seen = Vec::new();
        for _ in 0..4 {
            a.go(Hands { pick: 1, ..default() });
            seen.push(a.me.marked);
        }
        // (Only bags and the key: medkits and cures are dropped from their own wheel.)
        assert_eq!(seen, [Some(Extra::Key), None, Some(Extra::Key), None]);
        a.go(Hands { pick: -1, ..default() });
        assert_eq!(a.me.marked, Some(Extra::Key));
        a.go(Hands { lay: true, ..default() });
        for extra in [Extra::Medkit, Extra::Cure, Extra::Medkit] {
            a.go(Hands { drop: Some(extra), ..default() });
        }
        a.wait(2.0);
        assert_eq!((a.me.medkits, a.me.cures, a.me.keys, a.me.bags.len(), a.city.drops.len()), (0, 0, 0, 1, 4));
        let was = a.me.at;
        a.me.at = a.place.exits[0].at;
        a.wait(0.2);
        a.me.at = was;
        a.wait(3.0);
        assert_eq!((a.me.medkits, a.me.cures, a.me.keys), (2, 1, 1));
    }

    /// A safe stays shut for who has not learnt it, whatever their machine says.
    #[test]
    fn locks_want_a_skill() {
        use crate::{kit::Skill, place::Find, walker::Busy};
        let safe = |a: &Alone| (0..a.place.spots.len()).find(|i| a.place.spots[*i].find == Find::Safe).unwrap();
        let mut kit = Kit { level: 5, ..default() };
        for learnt in [false, true] {
            if learnt {
                assert!(kit.learn(Skill::Safecracking));
            }
            let mut a = Alone::new(3, &kit);
            let i = safe(&a);
            a.place.spots.swap(0, i);
            a.place.spots.truncate(1);
            a.me.at = a.place.spots[0].at;
            assert_eq!(a.me.at_hand(&a.place, &a.city, &[]) == Busy::Search(0), learnt);
            assert_eq!(a.me.locked_out(&a.place, &a.city).is_none(), learnt);
            a.heard.push((0, Did::Open(0)));
            a.go(Hands::default());
            assert_eq!(a.city.is_open(0), learnt);
        }
    }

    /// Gun cases and the vault's boxes are looked through from inside, not from the street or next door.
    #[test]
    fn nobody_searches_through_a_wall() {
        use crate::{kit::Skill, place::Find, walker::Busy};
        let mut kit = Kit { level: 20, ..default() };
        assert!(kit.learn(Skill::Lockpicking) && kit.learn(Skill::Safecracking));
        let (mut outside, mut inside) = (0, 0);
        for seed in 0..6 {
            let mut a = Alone::new(seed, &kit);
            a.city.drops.clear();
            for i in 0..a.place.spots.len() {
                let s = a.place.spots[i];
                if !matches!(s.find, Find::GunCase | Find::Strongbox | Find::Crate) {
                    continue;
                }
                for n in 0..32 {
                    a.me.at = s.at + Vec2::from_angle(n as f32 * 0.2) * 1.9;
                    if !a.place.fits_at(a.me.at) && s.find != Find::Strongbox {
                        continue;
                    }
                    let does = a.me.at_hand(&a.place, &a.city, &[]) == Busy::Search(i as u16);
                    if a.place.sees(a.me.at, s.at) {
                        inside += does as u32;
                    } else {
                        assert!(!does, "seed {seed}: {:?} at {} from {}", s.find, s.at, a.me.at);
                        outside += 1;
                    }
                }
            }
        }
        assert!(inside > 200 && outside > 50, "{inside} inside, {outside} outside");
    }

    /// Some districts belong to the dead: they come, they bite, and who they bite gets up again.
    #[test]
    fn the_dead_walk_in_some_districts() {
        use crate::city::{Kind, Mood, is_outbreak};
        let many = (0..300).filter(|s| is_outbreak(*s, 1)).count();
        assert!((70..130).contains(&many) && !(0..300).any(|s| is_outbreak(s, 5)), "{many} of 300");
        assert!(!is_outbreak(TITLE_SEED, 1));
        let seed = (0..).find(|s| is_outbreak(*s, 1)).unwrap();
        let mut a = Alone::new(seed, &Kit::default());
        let count = |c: &City, dead: bool| c.bodies.iter().filter(|b| b.kind.is_dead() == dead && matches!(b.kind, Kind::Zombie | Kind::Runner | Kind::Thug | Kind::Gunner | Kind::Bruiser)).count();
        assert!(count(&a.city, true) > 30 && count(&a.city, false) > 15, "{} dead, {} in gangs", count(&a.city, true), count(&a.city, false));
        a.quiet = false;
        a.city.bodies.clear();
        a.city.call(Kind::Zombie, a.me.at + Vec2::new(2.0, 0.0));
        a.me.cures = 1;
        let mut cured = false;
        for _ in 0..1200 {
            cured |= a.go(Hands::default()).contains(&Fx::Cured);
            if a.me.end.is_some() {
                break;
            }
        }
        assert!(cured && a.me.end == Some(End::Dead), "cured {cured}, {:?} with {} health", a.me.end, a.me.health);
        // A passer-by.
        let mut a = Alone::new(seed, &Kit::default());
        a.quiet = false;
        a.city.bodies.clear();
        a.me.at = a.place.exits[4].at;
        a.me.health = 1e6;
        a.city.call(Kind::Folk, a.me.at + Vec2::new(1.0, 0.0));
        let id = a.city.bodies[0].id;
        a.city.bodies[0].health = 0.1;
        for _ in 0..900 {
            if a.city.bodies.iter().all(|b| b.id == id || b.kind != Kind::Runner || b.mood == Mood::Dead)
                && let Some(at) = a.city.bodies.iter().find(|b| b.id == id && b.mood != Mood::Dead).map(|b| b.at)
            {
                a.city.call(Kind::Runner, at + Vec2::X);
            }
            a.go(Hands::default());
        }
        assert!(a.city.bodies.iter().any(|b| b.id == id && b.kind == Kind::Zombie), "nobody got up");
    }

    /// Out of a nest they come for as long as it is there, and not any more after that.
    #[test]
    fn nests_go_on_until_they_are_destroyed() {
        use crate::city::{Kind, Mood, is_outbreak};
        for seed in (0..60).filter(|s| is_outbreak(*s, 1)).take(12) {
            let a = Alone::new(seed, &Kit::default());
            let nests: Vec<Vec2> = a.city.nests().map(|b| b.at).collect();
            assert!(nests.len() == 3 && nests.iter().all(|n| a.place.building(*n).is_some() && n.distance(a.me.at) > 15.0), "seed {seed}: {nests:?}");
            // (One can walk in from the street.)
            let mut finder = crate::place::Finder::default();
            for n in &nests {
                let house = &a.place.buildings[a.place.building(*n).unwrap()];
                let way = finder.way(&a.place, house.door + house.front * 1.5, *n);
                assert!(way.last().is_some_and(|p| p.distance(*n) < 1.5), "seed {seed}: {n}");
            }
        }
        let calm = (0..).find(|s| !is_outbreak(*s, 1)).unwrap();
        assert_eq!(Alone::new(calm, &Kit::default()).city.nests().count(), 0);
        let mut a = Alone::new((0..).find(|s| is_outbreak(*s, 1)).unwrap(), &Kit::default());
        a.quiet = false;
        let nest = a.city.nests().next().unwrap().clone();
        a.city.bodies.retain(|b| b.id == nest.id);
        a.me.at = a.place.stand_near(nest.at, 2.5, &mut oz_core::rng::Rng::new(1)).unwrap();
        a.me.health = 1e9;
        let dead = |a: &Alone| a.city.bodies.iter().filter(|b| b.kind.is_dead() && b.mood != Mood::Dead).count();
        // Kill them, and there are more.
        let mut born = 0;
        for _ in 0..6 {
            (0..100).for_each(|_| { a.go(Hands::default()); });
            born += dead(&a);
            a.city.bodies.retain(|b| b.kind == Kind::Nest);
        }
        assert!(born >= 8, "only {born}");
        // But never without end. (Before a horde comes on top of them.)
        (0..400).for_each(|_| { a.go(Hands::default()); });
        assert!((4..=8).contains(&dead(&a)), "{}", dead(&a));
        a.city.bodies.retain(|b| b.kind == Kind::Nest);
        a.city.bodies[0].health = 0.01;
        let to = nest.at - a.me.at;
        let fire = crate::shots::Fire { at: a.me.at, yaw: to.x.atan2(to.y), reach: 5.0, arm: crate::items::Arm::plain(crate::items::RIFLE), spread: 0.0, seed: 1, rise: None };
        a.heard.push((0, Did::Fire(fire)));
        (0..10).for_each(|_| { a.go(Hands::default()); });
        assert_eq!(a.city.nests().count(), 0);
        a.city.bodies.clear();
        (0..900).for_each(|_| { a.go(Hands::default()); });
        assert_eq!(dead(&a), 0);
    }

    /// Jobs pay with a key, the vault with good bags, and both let one know.
    #[test]
    fn work_pays() {
        use crate::{city::Loot, items::Rarity, job::Task, place::Find};
        for seed in 0..6 {
            let mut place = Place::new(seed);
            let mut city = City::new(&place, 1, false, seed, 1);
            let me = Walker::new(&place, &Kit::default(), 0, 0);
            let who = [(0, me.pose())];
            if city.job.task == Task::Boss {
                let boss = city.bodies.iter_mut().find(|b| b.id == city.job.boss).unwrap();
                boss.health = 0.01;
                let at = boss.at;
                city.job.boss = boss.id;
                let arm = crate::items::Arm::plain(crate::items::RIFLE);
                let from = place.stand_near(at, 1.5, &mut oz_core::rng::Rng::new(1)).unwrap();
                let to = at - from;
                city.bodies.retain(|b| b.id == city.job.boss);
                let fire = crate::shots::Fire { at: from, yaw: to.x.atan2(to.y), reach: 5.0, arm, spread: 0.0, seed: 1, rise: None };
                city.step(&mut place, &who, vec![(0, Did::Fire(fire))], 0.05);
                (0..5).for_each(|_| { city.step(&mut place, &who, Vec::new(), 0.05); });
            } else {
                city.bodies.retain(|b| !place.in_house(b.at));
                while let Some(site) = city.job.next_site() {
                    city.step(&mut place, &who, vec![(0, Did::Job(site as u8))], 0.05);
                }
            }
            assert!(city.job.paid, "seed {seed}: {:?}", city.job.task);
            assert!(city.drops.iter().any(|d| d.loot == Loot::Key) && city.drops.iter().any(|d| matches!(d.loot, Loot::Bag(r) if r >= Rarity::Rare)));
            let news = city.step(&mut place, &who, vec![(0, Did::Breach)], 0.05);
            assert!(!place.vault_is_shut() && news.iter().any(|n| matches!(n, News::Alarm)));
            let boxes: Vec<_> = (0..place.spots.len()).filter(|i| place.spots[*i].find == Find::Strongbox).collect();
            for i in boxes {
                let news = city.step(&mut place, &who, vec![(0, Did::Open(i as u16))], 0.05);
                assert!(news.iter().any(|n| matches!(n, News::Opened { loot: Loot::Bag(r), .. } if *r >= Rarity::Legendary)));
            }
        }
    }

    /// A hostage: in at the door, through every room, and back to where one went in. Nobody gets them out as
    /// long as somebody still stands there.
    #[test]
    fn a_hostage_is_saved_and_one_is_back_in_the_street() {
        use crate::{city::Loot, job::{HOSTAGE, Task}, walker::Busy};
        let mut saved = 0;
        for seed in 0..26 {
            let mut a = Alone::new(seed, &Kit::default());
            if a.city.job.task != Task::Rescue {
                continue;
            }
            a.quiet = false;
            a.city.bodies.retain(|b| a.place.in_house(b.at));
            let many = a.city.captors(&a.place);
            assert!((5..=22).contains(&many), "seed {seed}: {many}");
            let street = a.place.stand_near(a.city.job.sites[STREET_DOOR], 1.2, &mut oz_core::rng::Rng::new(1)).unwrap();
            (a.me.at, a.me.health) = (street, 1e9);
            assert_eq!(a.me.at_hand(&a.place, &a.city, &[]), Busy::Enter);
            a.go(Hands { touch: true, holds: true, ..default() });
            (0..8).for_each(|_| { a.go(Hands { holds: true, ..default() }); });
            assert!(a.me.outside == Some(street) && a.place.in_house(a.me.at), "seed {seed}");
            // Too soon.
            a.heard.push((0, Did::Job(HOSTAGE as u8)));
            a.go(Hands::default());
            assert!(!a.city.job.paid && a.place.in_house(a.me.at));
            let bag = a.me.at + Vec2::new(0.3, 0.0);
            a.city.drops.push(crate::city::Drop { id: 901, at: bag, loot: Loot::Bag(crate::items::Rarity::Exotic) });
            let mut bot = Autopilot::default();
            for _ in 0..4000 {
                let hands = bot.hands(&a.me, &a.place, &a.city, &[], 0.1);
                a.me.medkits = 0;
                a.me.guns.iter_mut().flatten().for_each(|g| g.spare = 90);
                a.go(hands);
                if a.city.job.paid {
                    break;
                }
            }
            assert!(a.city.job.paid && a.city.captors(&a.place) == 0, "seed {seed}: {} of {many} left, at {} towards {}, {:?} {:?} {:?} {:?}", a.city.captors(&a.place), a.me.at, a.place.house.hostage, a.me.busy, a.me.at_hand(&a.place, &a.city, &[]), a.me.held(), a.city.bodies.iter().filter(|b| b.mood != crate::city::Mood::Dead).map(|b| (b.at, b.health, a.place.clear_shot(a.me.at, b.at))).collect::<Vec<_>>());
            assert!(a.me.outside.is_none() && a.me.at.distance(street) < 3.0 && a.me.jobs == 1);
            // The pay lies in the street, and so does the bag that was left in there, unless it was taken.
            assert!(a.city.drops.iter().all(|d| !matches!(d.loot, Loot::Bag(_) | Loot::Key) || !a.place.in_house(d.at)));
            assert!(a.me.keys > 0 || a.city.drops.iter().any(|d| d.loot == Loot::Key && d.at.distance(a.city.job.sites[STREET_DOOR]) < 4.0));
            assert_ne!(a.me.at_hand(&a.place, &a.city, &[]), Busy::Enter);
            saved += 1;
        }
        assert!(saved >= 6, "only {saved} of 26 districts have a hostage");
    }

    /// The hostage is not free before one says yes, and who did not say it is asked before they leave as well.
    #[test]
    fn nobody_leaves_the_house_unasked() {
        use crate::{job::{HOSTAGE, Task}, walker::Ask};
        let seed = (0..26).find(|s| Alone::new(*s, &Kit::default()).city.job.task == Task::Rescue).unwrap();
        let inside = || {
            let mut a = Alone::new(seed, &Kit::default());
            a.me.outside = Some(a.city.job.sites[STREET_DOOR]);
            let rng = &mut oz_core::rng::Rng::new(1);
            a.me.at = a.place.stand_near(a.place.house.hostage, 1.2, rng).unwrap();
            a.go(Hands::default());
            a
        };
        let press = Hands { touch: true, holds: true, ..default() };
        let mut a = inside();
        a.go(press);
        assert_eq!(a.me.asks, Some(Ask::Free));
        // No answer, and no steps nor shots either.
        let at = a.me.at;
        (0..60).for_each(|_| { a.go(Hands { holds: true, fire: true, step: Vec2::X, ..default() }); });
        assert!(a.me.asks.is_some() && !a.city.job.paid && a.me.at.distance(at) < 0.3);
        // Not yet: and no medkit is used for it.
        let medkits = a.me.medkits;
        a.go(Hands { heal: true, ..default() });
        (0..60).for_each(|_| { a.go(Hands { holds: true, ..default() }); });
        assert!(a.me.asks.is_none() && !a.city.job.paid && a.me.outside.is_some() && a.me.medkits == medkits && a.me.busy == crate::walker::Busy::No);
        // And yes: nothing needs to be held for it.
        a.go(press);
        a.go(Hands { touch: true, ..default() });
        (0..60).for_each(|_| { a.go(Hands::default()); });
        assert!(a.city.job.paid && a.me.outside.is_none() && !a.place.in_house(a.me.at));

        // A friend does it: one may stay, or go.
        for goes in [true, false] {
            let mut a = inside();
            // (Nobody here said yes, so it is as if somebody else did.)
            a.heard.push((0, Did::Job(HOSTAGE as u8)));
            (0..3).for_each(|_| { a.go(Hands::default()); });
            assert!(a.city.job.paid && a.me.asks == Some(Ask::Back) && a.place.in_house(a.me.at));
            a.go(Hands { touch: goes, heal: !goes, ..default() });
            assert!(a.me.asks.is_none() && a.me.outside.is_none() == goes && a.place.in_house(a.me.at) != goes);
            if !goes {
                a.me.at = a.place.house.entry;
                (0..3).for_each(|_| { a.go(Hands::default()); });
                a.go(press);
                (0..20).for_each(|_| { a.go(Hands { holds: true, ..default() }); });
                assert!(a.me.outside.is_none(), "no way out of the house afterwards");
            }
        }
    }

    /// Where the dead walk, they are in the house as well: in rooms of their own, and never with the hostage.
    #[test]
    fn the_dead_are_in_the_house_too() {
        let (mut houses, mut haunted) = (0, 0);
        for seed in 0..60 {
            let a = Alone::new(seed, &Kit::default());
            if a.city.job.task != crate::job::Task::Rescue {
                continue;
            }
            let dead: Vec<_> = a.city.bodies.iter().filter(|b| b.kind.is_dead() && a.place.in_house(b.at)).map(|b| b.at).collect();
            assert!(a.city.outbreak() || dead.is_empty(), "seed {seed}");
            assert!(dead.iter().all(|at| a.place.house.room(*at) != Some(a.place.house.cell)), "seed {seed}");
            houses += a.city.outbreak() as u32;
            haunted += !dead.is_empty() as u32;
        }
        assert!(houses > 3 && haunted * 10 >= houses * 9, "{haunted} of {houses}");
    }

    /// One can leave the house again without the hostage, and is where one was.
    #[test]
    fn one_can_leave_the_house() {
        use crate::{job::Task, walker::Busy};
        let seed = (0..).find(|s| Alone::new(*s, &Kit::default()).city.job.task == Task::Rescue).unwrap();
        let mut a = Alone::new(seed, &Kit::default());
        a.me.at = a.city.job.sites[STREET_DOOR];
        let hold = |a: &mut Alone| {
            a.go(Hands { touch: true, holds: true, ..default() });
            (0..8).for_each(|_| { a.go(Hands { holds: true, ..default() }); });
        };
        hold(&mut a);
        assert!(a.me.outside.is_some() && a.me.at_hand(&a.place, &a.city, &[]) == Busy::Exit);
        hold(&mut a);
        assert!(a.me.outside.is_none() && a.me.at.distance(a.city.job.sites[STREET_DOOR]) < 0.5 && !a.city.job.paid);
    }

    /// What the host has to work out in a frame, at the worst of it.
    #[test]
    fn a_full_city_is_moved_quickly() {
        let mut place = Place::new(9);
        let mut city = City::new(&place, 4, false, 9, 3);
        let me = Walker::new(&place, &Kit::default(), 0, 0);
        let mut pose = me.pose();
        let mut worst = Vec::new();
        for i in 0..900 {
            pose.at = place.spots[(i / 90) * 20].at;
            let t = std::time::Instant::now();
            city.step(&mut place, &[(0, pose)], Vec::new(), 1.0 / 30.0);
            worst.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        worst.sort_by(f32::total_cmp);
        let bytes = city.told(&[(0, pose)]);
        eprintln!("a step: {:.2} ms, one in a hundred {:.2} ms; {} bodies near", worst[450], worst[890], bytes.bodies.len());
        assert!(worst[450] < 4.0);
    }

    /// Buttons at random, everywhere, in many cities and far in: nothing of it may ever end the game.
    /// (`OZ_SOAK=200`: so many cities. By itself only a few.)
    #[test]
    fn no_button_ends_the_game() {
        let many: u64 = std::env::var("OZ_SOAK").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
        let next = std::sync::atomic::AtomicU64::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if n >= many {
                        return;
                    }
                    any_buttons(n + std::env::var("OZ_SOAK_FROM").ok().and_then(|n| n.parse().ok()).unwrap_or(0));
                });
            }
        });
    }
    fn any_buttons(n: u64) {
        use crate::walker::Extra;
        let mut rng = Rng::new(n ^ 0x5041);
        let mut kit = Kit { keys: 3, level: 40, ..default() };
        kit.skills = std::array::from_fn(|_| rng.below(6) as u8);
        let (seed, depth) = (n * 7 + 1, 1 + (n % 11) as u32);
        let place = Place::of(seed, depth > 1);
        let mut a = Alone { city: City::new(&place, 1, n.is_multiple_of(5), seed, depth), me: Walker::new(&place, &kit, 0, 0), place, heard: Vec::new(), quiet: false };
        let mut h = Hands::default();
        for step in 0..2500 {
            let some = |rng: &mut Rng, k: f32| rng.chance(k);
            if step % 7 == 0 {
                h = Hands { step: Vec2::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)), fire: some(&mut rng, 0.4), focus: some(&mut rng, 0.2), run: some(&mut rng, 0.4), holds: some(&mut rng, 0.8), ..default() };
            }
            h.aim = Vec2::new(rng.range(-2.0, 2.0), rng.range(-2.0, 2.0));
            (h.touch, h.reload, h.heal, h.next, h.lay) = (some(&mut rng, 0.2), some(&mut rng, 0.03), some(&mut rng, 0.05), some(&mut rng, 0.05), some(&mut rng, 0.05));
            (h.home, h.holster, h.light, h.pick) = (some(&mut rng, 0.01), some(&mut rng, 0.02), some(&mut rng, 0.02), rng.below(5) as i32 - 2);
            h.draw = some(&mut rng, 0.05).then(|| rng.below(3));
            h.take = some(&mut rng, 0.03).then(|| Extra::ALL[rng.below(5)]);
            h.drop = some(&mut rng, 0.03).then(|| Extra::ALL[rng.below(5)]);
            h.pitch = a.me.outside.map(|_| rng.range(-1.2, 1.2));
            if step % 60 == 0 {
                // (Where there is something to do; and with all one could have.)
                let places: Vec<Vec2> = a.place.spots.iter().map(|s| s.at).chain(a.place.exits.iter().map(|e| e.at)).chain(a.city.job.sites).collect();
                let at = places[rng.below(places.len())];
                if a.place.in_house(at) == a.place.in_house(a.me.at) && let Some(at) = a.place.stand_near(at, 1.5, &mut rng) {
                    a.me.at = at;
                }
                let arm = Arm { gun: rng.below(crate::items::GUNS.len()) as u8, rarity: Rarity::of(rng.below(5)), parts: std::array::from_fn(|_| rng.chance(0.5).then(|| Rarity::of(rng.below(5)))) };
                a.me.guns[a.me.drawn] = Some(crate::walker::Held::new(arm, Some(2)));
                (a.me.health, a.me.medkits, a.me.cures, a.me.keys) = (rng.range(1.0, 200.0), rng.below(4) as u8, rng.below(3) as u8, rng.below(4) as u8);
                a.me.bags = (0..rng.below(5)).map(|_| Rarity::of(rng.below(5))).collect();
                a.me.infection = rng.range(0.0, 1.0);
            }
            a.go(h);
            if a.me.end.is_some() || matches!(a.me.state, State::Turned) && rng.chance(0.02) {
                // (Another one comes, into the same city.)
                a.me = Walker::new(&a.place, &kit, 0, 0);
            }
            if a.city.drives() {
                let (seed, depth) = (next_seed(a.city.seed, a.city.depth), a.city.depth + 1);
                (a.place, a.city.seed) = (Place::of(seed, true), seed);
                a.city = City::new(&a.place, 1, a.city.free, seed, depth);
                a.me.arrive(&a.place, depth, 0);
            }
            assert!(a.me.at.is_finite() && a.me.aim.is_finite(), "city {n}, step {step}: {} {}", a.me.at, a.me.aim);
        }
    }
}
