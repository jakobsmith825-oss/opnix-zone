//! Playing over the internet, straight from one computer to another. One player hosts a room;
//! everyone stays in it between races, and picks maps, readies up and races again from there.
//!
//! [`Room`] is the whole of it as plain rules: the host runs it, everyone else holds a copy that
//! is sent whenever it changes. Marbles are moved by the player they belong to.

use crate::{
    campaign::{self, LEVELS_PER_WORLD},
    controls::Hold,
    level::Level,
    marbles::{DESIGNS, Tailor, Wardrobe},
    menus::{Page, Pages},
    race::{Launch, Phase, Racer, Remote, Run, Scene, Source, line_up},
    save::Settings,
    sound::{Fx, Speaker},
    stage::{Kit, Stage},
};
use bevy::{prelude::*, render::view::RenderLayers};
use oz_net::{
    ClientEvent, HostEvent,
    lan::{Beacon, Finder, Found},
    meet::{Attempt, Lobby, Progress},
    rendezvous::Boards,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const PORT: u16 = 27_660;
/// Goes up when old and new games would not understand each other.
const VERSION: u16 = 2;
pub const MOST: usize = 8;
/// What the local network is asked for.
const GAME: &str = " SLIPSTONE";
/// How long the others get once someone is home, and how long the result stands.
const LAST_CALL: f32 = 45.0;
const RESULT: f32 = 9.0;
const POINTS: [u32; 8] = [10, 7, 5, 4, 3, 2, 1, 1];
pub const PHRASES: [&str; 8] = ["HELLO!", "NICE!", "GOOD RACE", "ONE MORE", "ANOTHER MAP?", "BACK IN A MINUTE", "OOPS", "BYE!"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Member {
    pub id: u32,
    pub name: String,
    pub design: u8,
    pub trail: u8,
    pub ready: bool,
    /// On the course of this round, not only in the room.
    pub racing: bool,
    pub loaded: bool,
    /// This round's time; 0 = gave up.
    pub time: Option<u32>,
    pub best: u32,
    pub wins: u32,
    pub points: u32,
    pub ping: u16,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum Part {
    #[default]
    Gathering,
    /// Everyone puts up the course.
    Loading,
    Racing,
    Results,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum After {
    /// Back to the room, to choose together.
    #[default]
    Room,
    NextLevel,
    SameAgain,
}

impl After {
    pub fn title(self) -> &'static str {
        ["CHOOSE AGAIN", "NEXT LEVEL", "SAME AGAIN"][self as usize]
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Room {
    pub members: Vec<Member>,
    pub part: Part,
    pub round: u32,
    pub level: String,
    pub world: u8,
    /// Its place in the campaign.
    pub number: Option<u16>,
    pub par: u32,
    /// Anyone may choose the map, not only the host.
    pub open: bool,
    /// Marbles have their own natures.
    pub powers: bool,
    pub after: After,
    /// Seconds in this part.
    pub time: f32,
    /// The last few things said.
    pub talk: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Up {
    Hello { version: u16, name: String, design: u8, trail: u8 },
    Look { design: u8, trail: u8 },
    Ready(bool),
    Pick { level: Vec<u8>, number: Option<u16> },
    Loaded(u32),
    Here(Spot),
    Finished { round: u32, ms: u32 },
    /// Off the course, back in the room.
    Left,
    Say(u8),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Down {
    Welcome(u32),
    Sorry(String),
    Room(Room),
    Level(Vec<u8>),
    /// Milliseconds until GO.
    Go { round: u32, ms: u32 },
    Spots(Vec<(u32, Spot)>),
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Spot {
    pub round: u32,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub progress: u32,
    pub cuts: u32,
}

/// Who hears it: one, or all.
type Letter = (Option<u32>, Down);

fn tidy(name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(12).collect();
    if name.trim().is_empty() { "PLAYER".into() } else { name.to_ascii_uppercase() }
}

/// The room as its host keeps it.
pub struct Keeper {
    pub room: Room,
    pub level: Level,
    bytes: Vec<u8>,
    out: Vec<Letter>,
    changed: bool,
    spots: Vec<(u32, Spot)>,
    first_home: Option<f32>,
    told: f32,
}

impl Keeper {
    pub fn new(name: &str, design: u8, trail: u8) -> Self {
        let mut k = Self { room: Room { open: true, powers: false, ..default() }, level: Level::default(), bytes: Vec::new(), out: Vec::new(), changed: true, spots: Vec::new(), first_home: None, told: 0.0 };
        k.room.members.push(Member { id: 0, name: tidy(name), design, trail, ..default() });
        k.choose(campaign::all()[0].level.clone(), Some(0));
        k
    }

    fn member(&mut self, id: u32) -> Option<&mut Member> {
        self.room.members.iter_mut().find(|m| m.id == id)
    }

    fn talk(&mut self, line: String) {
        self.room.talk.push(line);
        let more = self.room.talk.len().saturating_sub(6);
        self.room.talk.drain(..more);
        self.changed = true;
    }

    fn choose(&mut self, level: Level, number: Option<u16>) {
        self.bytes = level.to_bytes();
        (self.room.level, self.room.world, self.room.number, self.room.par) = (level.name.clone(), level.world, number, level.par);
        self.level = level;
        self.out.push((None, Down::Level(self.bytes.clone())));
        self.changed = true;
    }

    pub fn hear(&mut self, from: u32, up: Up) {
        if self.member(from).is_none() && !matches!(up, Up::Hello { .. }) {
            return;
        }
        match up {
            Up::Hello { version, name, design, trail } => {
                if version != VERSION {
                    self.out.push((Some(from), Down::Sorry("ONE OF YOU HAS AN OLDER VERSION OF THE GAME".into())));
                    return;
                }
                if self.room.members.len() >= MOST {
                    self.out.push((Some(from), Down::Sorry("THE ROOM IS FULL".into())));
                    return;
                }
                if self.member(from).is_some() {
                    return;
                }
                let mut name = tidy(&name);
                while self.room.members.iter().any(|m| m.name == name) {
                    name = format!("{} 2", name.chars().take(10).collect::<String>());
                    if self.room.members.iter().any(|m| m.name == name) {
                        name = format!("PLAYER {from}");
                    }
                }
                self.talk(format!("{name} CAME IN"));
                self.room.members.push(Member { id: from, name, design: design.min(DESIGNS.len() as u8 - 1), trail, ..default() });
                self.out.push((Some(from), Down::Welcome(from)));
                self.out.push((Some(from), Down::Level(self.bytes.clone())));
            }
            Up::Look { design, trail } => {
                let m = self.member(from).unwrap();
                (m.design, m.trail) = (design.min(DESIGNS.len() as u8 - 1), trail);
            }
            Up::Ready(on) => {
                self.member(from).unwrap().ready = on;
            }
            Up::Pick { level, number } => {
                if (from == 0 || self.room.open) && matches!(self.room.part, Part::Gathering | Part::Results)
                    && let Some(level) = Level::from_bytes(&level)
                {
                    let who = self.member(from).unwrap().name.clone();
                    self.talk(format!("{who} CHOSE {}", level.name));
                    self.choose(level, number);
                    // A new map: everyone says again that they want it.
                    self.room.members.iter_mut().for_each(|m| m.ready = m.id == from && m.ready);
                }
            }
            Up::Loaded(round) => {
                if round == self.room.round {
                    self.member(from).unwrap().loaded = true;
                }
            }
            Up::Here(spot) => {
                if spot.round == self.room.round {
                    match self.spots.iter_mut().find(|s| s.0 == from) {
                        Some(s) => s.1 = spot,
                        None => self.spots.push((from, spot)),
                    }
                }
                return;
            }
            Up::Finished { round, ms } => {
                if round == self.room.round && self.room.part == Part::Racing {
                    let now = self.room.time;
                    let m = self.member(from).unwrap();
                    if m.racing && m.time.is_none() {
                        m.time = Some(ms.max(1));
                        self.first_home.get_or_insert(now);
                    }
                }
            }
            Up::Left => {
                let m = self.member(from).unwrap();
                m.time = m.time.or(m.racing.then_some(0));
                m.ready = false;
            }
            Up::Say(n) => {
                let who = self.member(from).unwrap().name.clone();
                self.talk(format!("{who}: {}", PHRASES[n as usize % PHRASES.len()]));
            }
        }
        self.changed = true;
    }

    pub fn gone(&mut self, id: u32) {
        if let Some(i) = self.room.members.iter().position(|m| m.id == id) {
            let m = self.room.members.remove(i);
            self.talk(format!("{} LEFT", m.name));
        }
        self.spots.retain(|s| s.0 != id);
    }

    pub fn start(&mut self) {
        if matches!(self.room.part, Part::Gathering | Part::Results) {
            self.room.round += 1;
            self.enter(Part::Loading);
            self.spots.clear();
            self.first_home = None;
            for m in &mut self.room.members {
                (m.racing, m.loaded, m.time, m.ready) = (true, false, None, false);
            }
        }
    }

    fn enter(&mut self, part: Part) {
        self.room.part = part;
        self.room.time = 0.0;
        self.changed = true;
    }

    pub fn tick(&mut self, dt: f32) {
        let room = &mut self.room;
        room.time += dt;
        match room.part {
            Part::Gathering => {
                // Everyone ready, and someone to race: off it goes.
                if room.members.len() > 1 && room.members.iter().all(|m| m.ready) {
                    self.start();
                }
            }
            Part::Loading => {
                let late = room.time > 15.0;
                if room.members.iter().filter(|m| m.racing).all(|m| m.loaded) || late {
                    for m in room.members.iter_mut().filter(|m| m.racing && !m.loaded) {
                        m.racing = false;
                    }
                    let round = room.round;
                    self.out.push((None, Down::Go { round, ms: 3_600 }));
                    self.enter(Part::Racing);
                }
            }
            Part::Racing => {
                let racing = room.members.iter().any(|m| m.racing && m.time.is_none());
                if !racing || self.first_home.is_some_and(|t| self.room.time - t > LAST_CALL) {
                    self.score();
                    self.enter(Part::Results);
                }
            }
            Part::Results => {
                if room.time > RESULT {
                    for m in &mut room.members {
                        (m.racing, m.ready) = (false, false);
                    }
                    match room.after {
                        After::Room => self.enter(Part::Gathering),
                        After::SameAgain => self.start(),
                        After::NextLevel => {
                            let next = room.number.map_or(0, |n| (n as usize + 1) % campaign::all().len());
                            self.choose(campaign::all()[next].level.clone(), Some(next as u16));
                            self.start();
                        }
                    }
                }
            }
        }
        self.told += dt;
        if std::mem::take(&mut self.changed) || self.told > 2.0 {
            self.told = 0.0;
            self.out.insert(0, (None, Down::Room(self.room.clone())));
        }
    }

    fn score(&mut self) {
        for (place, i) in self.room.standings().into_iter().enumerate() {
            let m = &mut self.room.members[i];
            if let Some(ms) = m.time.filter(|t| *t > 0) {
                m.points += POINTS[place.min(7)];
                m.wins += (place == 0) as u32;
                m.best = if m.best == 0 { ms } else { m.best.min(ms) };
            }
        }
    }

    pub fn letters(&mut self) -> Vec<Letter> {
        std::mem::take(&mut self.out)
    }
}

impl Room {
    /// Who raced this round, first home first; whoever gave up last.
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.members.len()).filter(|i| self.members[*i].racing).collect();
        order.sort_by_key(|i| self.members[*i].time.filter(|t| *t > 0).unwrap_or(u32::MAX));
        order
    }

    pub fn number_text(&self) -> String {
        self.number.map_or("A LEVEL OF YOUR OWN".into(), |n| format!("{}  {}-{}", campaign::WORLDS[self.world as usize % 5].name, n as usize / LEVELS_PER_WORLD + 1, n as usize % LEVELS_PER_WORLD + 1))
    }
}

// ---- The wire and the game -----------------------------------------------------------------

enum Line {
    Off,
    Host { lobby: Box<Lobby<Up, Down>>, keeper: Box<Keeper>, beacon: Option<Beacon> },
    Guest { attempt: Box<Attempt<Down, Up>>, said_hello: bool },
}

#[derive(Resource)]
pub struct Club {
    /// (The router's answers come over a channel, which only one thread may hold at a time.)
    line: Mutex<Line>,
    pub room: Room,
    pub me: u32,
    level: Level,
    /// The course of the round being raced is up.
    up: u32,
    /// Racers of the others still to be put on it.
    waiting: u8,
    finished: u32,
    owed: f32,
    pub trouble: Option<String>,
    finder: Option<Mutex<Finder>>,
    pub near: Vec<Found>,
    /// Codes and progress, read once a frame for the menus.
    pub hosting: bool,
    pub joined: bool,
    pub code: Option<String>,
    pub invite: Option<String>,
    pub reply: Option<String>,
    pub progress: Progress,
}

impl Default for Club {
    fn default() -> Self {
        Self {
            line: Mutex::new(Line::Off),
            room: Room::default(),
            me: 0,
            level: Level::default(),
            up: 0,
            waiting: 0,
            finished: 0,
            owed: 0.0,
            trouble: None,
            finder: None,
            near: Vec::new(),
            hosting: false,
            joined: false,
            code: None,
            invite: None,
            reply: None,
            progress: Progress::LookingUp,
        }
    }
}

impl Club {
    /// In a room, or on the way into one.
    pub fn on(&self) -> bool {
        self.hosting || self.joined || self.trying()
    }

    pub fn trying(&self) -> bool {
        !self.hosting && !self.joined && matches!(*self.line.lock().unwrap(), Line::Guest { .. })
    }

    pub fn host(&mut self, settings: &Settings) {
        self.leave();
        // `SLIPSTONE_LOCAL` keeps off the internet (tests, screenshots).
        let boards = std::env::var_os("SLIPSTONE_LOCAL").is_none().then(Boards::public);
        match Lobby::open(PORT, boards) {
            Ok(lobby) => {
                let keeper = Keeper::new(&settings.name, settings.marbles[0], settings.trails[0]);
                (self.room, self.level) = (keeper.room.clone(), keeper.level.clone());
                *self.line.lock().unwrap() = Line::Host { lobby: Box::new(lobby), keeper: Box::new(keeper), beacon: Beacon::bind_for(GAME) };
                self.hosting = true;
                self.me = 0;
            }
            Err(e) => self.trouble = Some(format!("COULD NOT OPEN A ROOM: {e}").to_uppercase()),
        }
    }

    pub fn join(&mut self, target: &str) {
        self.leave();
        // An address without a port means this game's own.
        let target = target.trim();
        let target = if target.contains('.') && !target.contains(':') { format!("{target}:{PORT}") } else { target.into() };
        match Attempt::join(&target, Boards::public()) {
            Ok(attempt) => *self.line.lock().unwrap() = Line::Guest { attempt: Box::new(attempt), said_hello: false },
            Err(_) => self.trouble = Some("THAT IS NOT A CODE, AN INVITE OR AN ADDRESS".into()),
        }
    }

    pub fn leave(&mut self) {
        let near = std::mem::take(&mut self.near);
        *self = Self { near, ..default() };
    }

    pub fn look_around(&mut self) {
        self.finder = Finder::start_for(GAME).ok().map(Mutex::new);
        self.near.clear();
    }

    pub fn accept_reply(&mut self, text: &str) -> bool {
        if let Line::Host { lobby, .. } = &mut *self.line.lock().unwrap() { lobby.accept_reply(text) } else { false }
    }

    fn send(&self, up: Up) {
        match &mut *self.line.lock().unwrap() {
            Line::Host { keeper, .. } => keeper.hear(0, up),
            Line::Guest { attempt, .. } => {
                if matches!(up, Up::Here(_)) { attempt.client.send_latest(&up) } else { attempt.client.send(&up) }
            }
            Line::Off => {}
        }
    }

    pub fn mine(&self) -> Option<&Member> {
        self.room.members.iter().find(|m| m.id == self.me)
    }

    pub fn ready(&mut self) {
        let on = self.mine().is_some_and(|m| m.ready);
        self.send(Up::Ready(!on));
    }

    pub fn may_pick(&self) -> bool {
        (self.hosting || self.room.open) && matches!(self.room.part, Part::Gathering | Part::Results)
    }

    pub fn pick(&mut self, level: &Level, number: Option<usize>) {
        self.send(Up::Pick { level: level.to_bytes(), number: number.map(|n| n as u16) });
    }

    pub fn say(&mut self, n: usize) {
        self.send(Up::Say(n as u8));
    }

    pub fn look(&mut self, design: u8, trail: u8) {
        if self.on() {
            self.send(Up::Look { design, trail });
        }
    }

    /// Off the course but still in the room.
    pub fn sit_out(&mut self) {
        self.send(Up::Left);
        self.finished = self.room.round;
    }

    fn keeper(&mut self, f: impl FnOnce(&mut Keeper)) {
        if let Line::Host { keeper, .. } = &mut *self.line.lock().unwrap() {
            f(keeper);
            keeper.changed = true;
        }
    }

    pub fn start(&mut self) {
        self.keeper(Keeper::start);
    }

    pub fn set_open(&mut self, open: bool) {
        self.keeper(|k| k.room.open = open);
    }

    pub fn set_powers(&mut self, powers: bool) {
        self.keeper(|k| k.room.powers = powers);
    }

    pub fn set_after(&mut self, after: After) {
        self.keeper(|k| k.room.after = after);
    }
}

/// Reads the wire; what it says is acted on in [`follow`].
pub fn listen(mut club: ResMut<Club>, settings: Res<Settings>, time: Res<Time<Real>>, mut inbox: Local<Vec<Down>>, mut pages: ResMut<Pages>, mut run: ResMut<Run>, mut racers: Query<&mut Racer>, mut speaker: ResMut<Speaker>) {
    let club = &mut *club;
    if let Some(finder) = &club.finder {
        let mut finder = finder.lock().unwrap();
        let more = finder.poll();
        club.near.clone_from(&finder.found);
        if !more {
            drop(finder);
            club.finder = None;
        }
    }
    let mut lost = None;
    match &mut *club.line.lock().unwrap() {
        Line::Off => return,
        Line::Host { lobby, keeper, beacon } => {
            for event in lobby.poll() {
                match event {
                    HostEvent::Connected(_) => {}
                    HostEvent::Disconnected(id) => keeper.gone(id),
                    HostEvent::Message(id, up) => keeper.hear(id, up),
                }
            }
            for m in &mut keeper.room.members {
                m.ping = lobby.host.round_trip(m.id).map_or(0, |t| t.as_millis().min(9_999) as u16);
            }
            keeper.tick(time.delta_secs().min(0.25));
            if let Some(beacon) = beacon {
                beacon.poll(lobby.port(), &format!("{}'S ROOM", settings.name), &keeper.room.level, keeper.room.members.len() as u8);
            }
            for (to, down) in keeper.letters() {
                if to.is_none() {
                    inbox.push(down.clone());
                }
                for m in keeper.room.members.iter().filter(|m| m.id != 0 && to.is_none_or(|t| t == m.id)) {
                    match &down {
                        // It has been on its way for half a round trip when it arrives.
                        Down::Go { round, ms } => lobby.host.send(m.id, &Down::Go { round: *round, ms: ms.saturating_sub(m.ping as u32 / 2) }),
                        _ => lobby.host.send(m.id, &down),
                    }
                }
                // (Someone turned away was never a member.)
                if let (Some(id), Down::Sorry(_)) = (to, &down) {
                    lobby.host.send(id, &down);
                }
            }
            club.owed += time.delta_secs();
            if club.owed > 0.045 {
                club.owed = 0.0;
                if !keeper.spots.is_empty() {
                    let spots = Down::Spots(keeper.spots.clone());
                    lobby.host.broadcast_latest(&spots);
                    inbox.push(spots);
                }
            }
            lobby.host.flush();
            if club.code.is_none() {
                club.code = lobby.code().map(String::from).or(Some(format!("127.0.0.1:{}", lobby.port())));
            }
            if club.invite.is_none() {
                club.invite = lobby.invite();
            }
        }
        Line::Guest { attempt, said_hello } => {
            for event in attempt.poll() {
                match event {
                    ClientEvent::Message(down) => inbox.push(down),
                    ClientEvent::Disconnected => lost = Some("THE ROOM WAS CLOSED OR THE LINE WENT DEAD".to_string()),
                }
            }
            club.progress = attempt.progress();
            if let Progress::Failed(why) = club.progress {
                lost = Some(why.into());
            }
            club.reply = attempt.reply();
            if attempt.client.is_established() && !*said_hello {
                *said_hello = true;
                attempt.client.send(&Up::Hello { version: VERSION, name: settings.name.clone(), design: settings.marbles[0], trail: settings.trails[0] });
            }
            attempt.client.flush();
        }
    }
    for down in inbox.drain(..) {
        match down {
            Down::Welcome(id) => {
                club.me = id;
                club.joined = true;
                pages.home(Page::Room);
                speaker.play(Fx::Accept);
            }
            Down::Sorry(why) => lost = Some(why),
            Down::Room(room) => {
                if room.members.len() > club.room.members.len() && club.room.members.len() > 1 - club.joined as usize {
                    speaker.play(Fx::Took);
                }
                club.room = room;
            }
            Down::Level(bytes) => {
                if let Some(level) = Level::from_bytes(&bytes) {
                    club.level = level;
                }
            }
            Down::Go { round, ms } => {
                if round == club.up && run.source == Source::Online {
                    run.phase = Phase::Count(ms as f32 / 1000.0);
                }
            }
            Down::Spots(spots) => {
                for (id, spot) in spots.iter().filter(|(id, s)| *id != club.me && s.round == club.up) {
                    for mut racer in &mut racers {
                        if let Some(far) = racer.remote.as_mut().filter(|f| f.peer == *id) {
                            let (pos, vel) = (Vec3::from(spot.pos), Vec3::from(spot.vel));
                            if pos.is_finite() && vel.is_finite() {
                                (far.pos, far.vel, far.age, far.progress) = (pos, vel, 0.0, spot.progress);
                                racer.run.cuts = spot.cuts;
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(why) = lost {
        club.leave();
        club.trouble = Some(why);
        speaker.play(Fx::Deny);
    }
}

/// Puts up the course when a round starts, sends our marble, and goes back to the room after.
pub fn follow(
    mut commands: Commands,
    mut club: ResMut<Club>,
    mut run: ResMut<Run>,
    mut scene: ResMut<Scene>,
    mut pages: ResMut<Pages>,
    mut launch: EventWriter<Launch>,
    mut racers: Query<(Entity, &mut Racer)>,
    stage: Res<Stage>,
    time: Res<Time<Real>>,
    mut owed: Local<f32>,
    mut wardrobe: ResMut<Wardrobe>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let club = &mut *club;
    let here = *scene == Scene::Race && run.source == Source::Online;
    if !club.hosting && !club.joined {
        // Thrown out mid-race: back to the menus, which say why.
        if here || pages.at(&Page::Room) {
            *scene = Scene::Menu;
            pages.home(Page::Title);
            pages.push(Page::Online);
            run.source = Source::Demo;
        }
        return;
    }
    let round = club.room.round;
    let racing = club.mine().is_some_and(|m| m.racing);
    match club.room.part {
        Part::Loading if racing && club.up != round => {
            club.up = round;
            club.waiting = 2;
            pages.close();
            launch.write(Launch { source: Source::Online, level: club.level.clone(), players: vec![Hold::Anything], from: None, again: false });
            return;
        }
        Part::Results if here => {
            if !pages.at(&Page::Standings) {
                pages.home(Page::Standings);
            }
        }
        Part::Gathering if here || pages.at(&Page::Standings) => {
            *scene = Scene::Menu;
            run.source = Source::Demo;
            pages.home(Page::Room);
        }
        _ => {}
    }
    if !here || club.up != round {
        return;
    }
    // Whoever left the room leaves the course.
    for (e, racer) in &racers {
        if racer.remote.as_ref().is_some_and(|f| !club.room.members.iter().any(|m| m.id == f.peer && m.racing)) {
            commands.entity(e).despawn();
        }
    }
    if club.waiting > 0 {
        club.waiting -= 1;
        if club.waiting == 0 {
            let field: Vec<&Member> = club.room.members.iter().filter(|m| m.racing).collect();
            let mut tailor = Tailor { commands: &mut commands, wardrobe: &mut wardrobe, kit: &mut kit, materials: &mut materials, images: &mut images };
            for (i, m) in field.iter().enumerate() {
                if m.id == club.me {
                    if let Some((_, mut racer)) = racers.iter_mut().next() {
                        racer.name.clone_from(&m.name);
                        line_up(&mut racer, i, field.len());
                    }
                    continue;
                }
                let mut racer = Racer::new(&stage.course, None, Hold::Anything, &m.name, m.design, m.trail);
                line_up(&mut racer, i, field.len());
                racer.remote = Some(Remote { peer: m.id, pos: racer.run.pos, ..default() });
                let at = Transform::from_translation(racer.run.pos);
                let body = tailor.commands.spawn((racer, at, Visibility::default())).id();
                tailor.dress(body, m.design as usize, &RenderLayers::from_layers(&[0]));
            }
            run.phase = Phase::Count(999.0);
            club.send(Up::Loaded(round));
        }
        return;
    }
    for (_, mut racer) in &mut racers {
        if let Some(far) = &mut racer.remote {
            far.age += time.delta_secs();
            let id = far.peer;
            racer.run.finished = club.room.members.iter().find(|m| m.id == id).and_then(|m| m.time).filter(|t| *t > 0);
        } else {
            if let Some(ms) = racer.run.finished.filter(|_| club.finished != round) {
                club.finished = round;
                club.send(Up::Finished { round, ms });
            }
            *owed += time.delta_secs();
            if *owed > 0.045 {
                *owed = 0.0;
                let me = &racer.run;
                club.send(Up::Here(Spot { round, pos: me.pos.into(), vel: me.vel.into(), progress: me.splits.len() as u32 * 1000 + me.gems_taken() as u32 * 10, cuts: me.cuts }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn hello(name: &str) -> Up {
        Up::Hello { version: VERSION, name: name.into(), design: 3, trail: 1 }
    }

    #[test]
    fn a_room_stays_together_from_race_to_race() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.hear(2, hello("BO"));
        assert_eq!(k.room.members.len(), 3);
        assert_ne!(k.room.members[1].name, k.room.members[2].name);
        k.tick(1.0);
        assert_eq!(k.room.part, Part::Gathering, "nobody is ready yet");
        // Anyone may choose while the room is open; choosing asks everyone again.
        k.hear(0, Up::Ready(true));
        k.hear(1, Up::Pick { level: campaign::all()[2].level.to_bytes(), number: Some(2) });
        assert_eq!((k.room.level.as_str(), k.room.members[0].ready), (campaign::all()[2].level.name.as_str(), false));
        k.room.open = false;
        k.hear(1, Up::Pick { level: campaign::all()[3].level.to_bytes(), number: Some(3) });
        assert_eq!(k.room.number, Some(2));
        for round in 1..=3 {
            (0..3).for_each(|i| k.hear(i, Up::Ready(true)));
            k.tick(0.1);
            assert_eq!((k.room.part, k.room.round), (Part::Loading, round));
            (0..3).for_each(|i| k.hear(i, Up::Loaded(round)));
            k.tick(0.1);
            assert_eq!(k.room.part, Part::Racing);
            assert!(k.letters().iter().any(|l| matches!(l.1, Down::Go { .. })));
            k.hear(1, Up::Finished { round, ms: 9_000 });
            k.hear(0, Up::Finished { round, ms: 9_500 });
            k.tick(1.0);
            assert_eq!(k.room.part, Part::Racing, "the last one still has time");
            k.hear(2, Up::Left);
            k.tick(0.1);
            assert_eq!(k.room.part, Part::Results);
            assert_eq!(k.room.standings(), [1, 0, 2]);
            k.tick(RESULT + 0.1);
            assert_eq!(k.room.part, Part::Gathering);
        }
        assert_eq!((k.room.members[1].wins, k.room.members[1].points, k.room.members[2].points), (3, 30, 0));
        k.gone(1);
        assert_eq!(k.room.members.len(), 2);
    }

    #[test]
    fn slow_loaders_and_quitters_never_hold_up_the_rest() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.start();
        k.hear(0, Up::Loaded(1));
        k.tick(16.0);
        assert_eq!((k.room.part, k.room.members[1].racing), (Part::Racing, false));
        k.hear(0, Up::Finished { round: 1, ms: 5 });
        k.tick(0.1);
        assert_eq!(k.room.part, Part::Results);
        k.room.after = After::NextLevel;
        k.tick(RESULT + 0.1);
        assert_eq!((k.room.part, k.room.number), (Part::Loading, Some(1)));
        // Gone in the middle: the race is over for them, not for the others.
        (0..2).for_each(|i| k.hear(i, Up::Loaded(2)));
        k.tick(0.1);
        k.gone(1);
        k.hear(0, Up::Finished { round: 2, ms: 5 });
        k.tick(0.1);
        assert_eq!(k.room.part, Part::Results);
        k.hear(5, Up::Hello { version: 99, name: "OLD".into(), design: 0, trail: 0 });
        assert!(k.letters().iter().any(|l| l.0 == Some(5) && matches!(l.1, Down::Sorry(_))));
    }

    /// The same over a real socket, with one packet in ten lost.
    #[test]
    fn a_round_over_the_wire() {
        let mut lobby: Lobby<Up, Down> = Lobby::open(0, None).unwrap();
        lobby.host.simulate_loss(0.1);
        let mut k = Keeper::new("ANN", 0, 0);
        let mut guest: Attempt<Down, Up> = Attempt::join(&format!("127.0.0.1:{}", lobby.port()), Boards(Vec::new())).unwrap();
        let (mut said, mut room, mut level, mut go) = (false, Room::default(), None, false);
        let (started, mut last) = (Instant::now(), Instant::now());
        while room.part != Part::Results {
            assert!(started.elapsed() < Duration::from_secs(20), "stuck in {:?}", room.part);
            for e in lobby.poll() {
                match e {
                    HostEvent::Message(id, up) => k.hear(id, up),
                    HostEvent::Disconnected(id) => k.gone(id),
                    HostEvent::Connected(_) => {}
                }
            }
            k.tick(last.elapsed().as_secs_f32());
            last = Instant::now();
            for (to, down) in k.letters() {
                for m in k.room.members.iter().filter(|m| m.id != 0 && to.is_none_or(|t| t == m.id)) {
                    lobby.host.send(m.id, &down);
                }
                if let Down::Go { round, .. } = down {
                    k.hear(0, Up::Finished { round, ms: 7_000 });
                }
            }
            lobby.host.flush();
            for e in guest.poll() {
                match e {
                    ClientEvent::Message(Down::Room(r)) => {
                        if r.part == Part::Gathering && !r.members.iter().any(|m| m.id != 0 && m.ready) {
                            guest.client.send(&Up::Ready(true));
                            k.hear(0, Up::Ready(true));
                        }
                        if r.part == Part::Loading && room.part != Part::Loading {
                            guest.client.send(&Up::Loaded(r.round));
                            k.hear(0, Up::Loaded(r.round));
                        }
                        room = r;
                    }
                    ClientEvent::Message(Down::Level(bytes)) => level = Level::from_bytes(&bytes),
                    ClientEvent::Message(Down::Go { round, .. }) => {
                        go = true;
                        guest.client.send(&Up::Finished { round, ms: 6_000 });
                    }
                    _ => {}
                }
            }
            if guest.client.is_established() && !said {
                said = true;
                guest.client.send(&hello("BO"));
            }
            guest.client.flush();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(go && level.is_some_and(|l| l.name == campaign::all()[0].level.name));
        assert_eq!(room.members[room.standings()[0]].name, "BO");
    }
}
