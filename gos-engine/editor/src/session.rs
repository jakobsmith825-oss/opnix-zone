//! A game that is running on this machine: its engine, whose hands move whom, what is seen and
//! heard of it, and how it is told to friends. The desk has one in its view, a full game has
//! nothing else.

use crate::{board, draw::{Drawer, How}, tune, widgets::{Came, Hand, Touch}};
use oz_arcade::{controls::{Do, Menu, Shakes}, hud::At, prelude::*};
use gos_core::{
    debug::Stops,
    eye::{Eye as Follower, View as Sight},
    kinds::Kind,
    net::{self, Mirror, Report, Sent},
    project::{MOST_ACTIONS, Project},
    scene::Id,
    script::{Engine, Said},
    stage::{Cue, DT, Hands, Person, Show},
    value::{Value, hex, light},
};
use std::{collections::BTreeMap, sync::Arc};

/// Steps that may be made up for in one frame; a slower machine runs slower than the clock.
const MOST_STEPS: u32 = 6;
/// Players beside the first at one machine have its seat's number plus so much each.
const BESIDE: u8 = 16;
/// The most players at one machine.
pub const MOST_HERE: usize = 4;
/// How far up and down one can look, in radians.
const NECK: f32 = 1.45;
/// Lines of what scripts said that are kept.
const LOG: usize = 400;

/// What one person at this machine does this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Right and forward.
    pub step: Vec2,
    /// Radians this frame: right and up.
    pub look: Vec2,
    /// Bits in the order of the project's actions.
    pub held: u16,
    /// The same for those just pressed.
    pub hit: u16,
}

impl Input {
    /// From the arcade's hands, whose own actions are the project's.
    pub fn of(play: &Play) -> Self {
        let bits = |f: &dyn Fn(Do) -> bool| (0..MOST_ACTIONS as u8).fold(0, |sum, i| sum | (f(Do::first(i)) as u16) << i);
        Self { step: play.step, look: play.look, held: bits(&|d| play.held(d)), hit: bits(&|d| play.hit(d)) }
    }
}

/// What a guest asks the host for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Ask {
    /// This entry of this list, for this player.
    Choose(Id, u16, u8),
    /// This was done with this widget, by this player.
    Handle(Id, Value, u8),
    /// The project; theirs is another.
    Project,
}

/// What the host tells everybody at once.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum News {
    /// To be seen and heard.
    /// (And in which of the scenes there have been.)
    Cues(u32, Vec<Cue>),
    /// The project everybody plays, packed.
    Project(Vec<u8>),
}

/// The eye, hands and head of one person at this machine.
#[derive(Default)]
struct Head {
    eye: Follower,
    yaw: f32,
    pitch: f32,
    taps: [u8; MOST_ACTIONS],
    held: u16,
    step: Vec2,
    node: Id,
    /// How often a script has turned these eyes.
    led: u8,
    /// The line under the mouse pointer, where there is one.
    mouse: Option<(Vec3, Vec3)>,
}

struct Flare {
    at: Vec3,
    color: Vec3,
    power: f32,
    left: f32,
}

/// Where sounds and songs of the project begin among the speaker's.
#[derive(Clone, Copy)]
pub struct Shelf {
    /// The first sound.
    pub sounds: usize,
    /// The first song.
    pub songs: usize,
}

/// A song nobody has: silence.
pub const NO_SONG: usize = 9_999;

/// One game, running.
pub struct Session {
    /// It.
    pub engine: Engine,
    /// What it was made from.
    pub project: Arc<Project>,
    /// How it was before the last step and is after it is shown in between.
    left: f32,
    act: u32,
    heads: Vec<Head>,
    drawer: Drawer,
    mirror: Mirror,
    step: u32,
    steps: Vec<(u8, u32)>,
    seats: Vec<(u8, usize)>,
    /// What scripts said, oldest first.
    pub log: Vec<Said>,
    /// What is seen of it.
    pub sight: Sight,
    /// How much is seen from top to bottom, in radians.
    lens: f32,
    shake: f32,
    flares: Vec<Flare>,
    cues: Vec<Cue>,
    /// Cells laid on the grids of a scene that is not shown yet, by its number.
    unlaid: Vec<(u32, Show)>,
    /// Which entry of an open list is lit.
    cursor: usize,
    /// Where the hand is in a menu that is open.
    pub hand: Hand,
    /// Whether what is pressed is for the screen and not for the game.
    pub choosing: bool,
    /// Whether there is something to point at with the mouse.
    pub pointing: bool,
    /// Whether BACK and the keys with letters are for the screen too.
    pub claims: bool,
    /// Stands still.
    pub paused: bool,
    /// Seconds since it was won or lost.
    pub over: Option<(bool, String, f32)>,
    /// What it wants kept, if that has changed.
    pub kept: Option<BTreeMap<String, Value>>,
    song: String,
    heat: f32,
    clock: f32,
    words: Vec<Rising>,
}

/// Words on their way up.
struct Rising {
    at: Vec3,
    words: String,
    color: Vec3,
    tall: f32,
    gone: f32,
}

impl Session {
    /// Begins at this scene. `me` is the seat of whoever sits here.
    pub fn new(project: Arc<Project>, scene: &str, seed: u64, saves: BTreeMap<String, Value>, me: u8, guest: bool) -> Self {
        let engine = Engine::new(project.clone(), seed, saves);
        Self::with(engine, project, scene, me, guest)
    }
    /// One that can be stopped in the middle of a line, and looked into.
    pub fn watched(project: Arc<Project>, scene: &str, seed: u64, saves: BTreeMap<String, Value>, stops: &Stops, at_errors: bool) -> Self {
        let engine = Engine::watched(project.clone(), seed, saves, stops);
        engine.stop_at_errors(at_errors);
        Self::with(engine, project, scene, 0, false)
    }
    fn with(mut engine: Engine, project: Arc<Project>, scene: &str, me: u8, guest: bool) -> Self {
        {
            let mut s = engine.stage_mut();
            (s.me, s.mirror) = (me, guest);
        }
        if !guest {
            engine.open(scene);
        }
        let act = engine.stage().opened;
        Self {
            engine, project, left: 0.0, act, heads: Vec::new(), drawer: Drawer::default(), mirror: Mirror::default(), step: 0, steps: Vec::new(), seats: Vec::new(), log: Vec::new(), sight: Sight::default(), lens: 1.0,
            shake: 0.0, flares: Vec::new(), cues: Vec::new(), unlaid: Vec::new(), cursor: 0, hand: Hand::default(), choosing: false, pointing: false, claims: false, paused: false, over: None, kept: None, song: String::new(), heat: 0.0, clock: 0.0, words: Vec::new(),
        }
    }

    fn me(&self) -> u8 {
        self.engine.stage().me
    }
    fn guest(&self) -> bool {
        self.engine.stage().mirror
    }

    /// Somebody comes in; if they are there already, nothing happens.
    pub fn seat(&mut self, id: u8, name: &str, color: Vec3) {
        if self.engine.stage().person(id).is_none() {
            self.engine.join(Person::new(id, name, color));
        }
    }

    /// The host: everybody in the room, each with as many as sit beside them, and nobody else.
    fn sit(&mut self, room: &Room, here: usize) {
        let mut now: Vec<(u8, usize)> = vec![(room.me, here)];
        for (seat, sent) in room.newest::<Sent>() {
            now.push((seat, sent.hands.len().clamp(1, MOST_HERE)));
        }
        // (One who has joined but not moved a hand yet is there too.)
        for seat in room.here().filter(|s| *s != room.me) {
            if !now.iter().any(|n| n.0 == seat) {
                now.push((seat, 1));
            }
        }
        if now == self.seats {
            return;
        }
        let there = |id: u8| now.iter().any(|(seat, many)| id % BESIDE == *seat && ((id / BESIDE) as usize) < *many);
        let gone: Vec<u8> = self.engine.stage().people.iter().filter(|p| !p.bot && !there(p.id)).map(|p| p.id).collect();
        gone.into_iter().for_each(|id| self.engine.leave(id));
        let newcomer = now.iter().any(|n| !self.seats.iter().any(|s| s.0 == n.0) && n.0 != room.me);
        for (seat, many) in &now {
            for k in 0..*many {
                let own = gos_core::value::color(&srgb(room.color(*seat))).unwrap_or(Vec3::ONE);
                // Those beside are lighter: one can tell who belongs together.
                let color = own.lerp(Vec3::ONE, k as f32 * 0.3);
                let name = if k == 0 { room.name(*seat) } else { format!("{} {}", room.name(*seat), k + 1) };
                self.seat(*seat + BESIDE * k as u8, &name, color);
            }
        }
        if newcomer {
            // Whoever comes later must see the grids as they have become.
            let laid = net::laid(&self.engine.stage());
            self.cues.extend(laid);
        }
        self.seats = now;
    }

    /// One frame of it. `inputs` are the hands at this machine, the first one's first.
    pub fn advance(&mut self, dt: f32, inputs: &[Input], mut room: Option<&mut Room>) {
        self.clock += dt;
        self.heads.resize_with(inputs.len().max(1), Head::default);
        let me = self.me();
        for (k, (head, input)) in self.heads.iter_mut().zip(inputs).enumerate() {
            let stage = self.engine.stage();
            let who = me + BESIDE * k as u8;
            let node = stage.person(who).map_or(0, |p| p.node);
            let walker = stage.lives.get(&node);
            if node != head.node {
                // A new body: look where it looks.
                head.node = node;
                if let Some(l) = walker {
                    (head.yaw, head.pitch) = (l.node.place.turn.y.to_radians(), -0.16);
                }
            }
            head.yaw = (head.yaw - input.look.x).rem_euclid(std::f32::consts::TAU);
            head.pitch = (head.pitch + input.look.y).clamp(-NECK, NECK);
            // Behind something that is driven the eye comes round by itself.
            if let Some(l) = walker.filter(|l| l.node.is("moves", "drive") && input.look.length() < 1e-4) {
                let off = (l.walk.facing.to_radians() - head.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                head.yaw += off * (1.0 - (-3.0 * dt).exp());
            }
            if let Some((count, yaw, pitch)) = stage.person(who).filter(|p| !p.bot).map(|p| p.led).filter(|led| led.0 != head.led) {
                (head.led, head.yaw, head.pitch) = (count, yaw, pitch.clamp(-NECK, NECK));
            }
            // A script may move whoever sits here, as in films: the eye goes along.
            if let Some(p) = stage.person(who).filter(|p| p.bot) {
                /// How quickly it comes round to where they look, a second.
                const SWIFT: f32 = 9.0;
                let off = (p.hands.yaw - head.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let k = 1.0 - (-SWIFT * dt).exp();
                head.yaw += off * k;
                head.pitch += (p.hands.pitch - head.pitch) * k;
            }
            (head.held, head.step) = (input.held, input.step);
            for (i, tap) in head.taps.iter_mut().enumerate() {
                *tap = tap.wrapping_add((input.hit >> i & 1) as u8);
            }
        }
        let guest = self.guest();
        if let Some(room) = room.as_deref_mut() {
            self.listen(room, inputs.len());
        }
        self.left = (self.left + if self.paused { 0.0 } else { dt }).min(DT * MOST_STEPS as f32);
        while self.left >= DT {
            if self.engine.halted().is_some() {
                // In the middle of a step: it is finished before another begins.
                self.left = DT;
                break;
            }
            self.left -= DT;
            self.once(guest, room.as_deref());
        }
        self.log.extend(self.engine.said());
        if self.log.len() > LOG {
            self.log.drain(..self.log.len() - LOG);
        }
        if let Some(kept) = self.engine.to_save() {
            self.kept = Some(kept);
        }
        if let Some(room) = room {
            self.tell(room);
        } else {
            let cues = std::mem::take(&mut self.engine.stage_mut().cues);
            self.cues.extend(cues);
        }
        if let Some((_, _, t)) = &mut self.over {
            *t += dt;
        }
    }

    /// Whose hands do what, as of now.
    fn hands(&self, k: usize) -> Hands {
        let head = &self.heads[k];
        let yaw = if self.sight.steered { head.yaw } else { self.sight.yaw() };
        Hands { step: head.step.clamp_length_max(1.0), yaw, pitch: head.pitch, held: head.held, taps: head.taps, mouse: head.mouse }
    }

    /// One step.
    fn once(&mut self, guest: bool, room: Option<&Room>) {
        let me = self.me();
        for k in 0..self.heads.len() {
            let hands = self.hands(k);
            let who = me + BESIDE * k as u8;
            if !self.engine.stage().person(who).is_some_and(|p| p.bot) {
                self.engine.hands(who, hands);
            }
        }
        if guest {
            self.step += 1;
            let mut stage = self.engine.stage_mut();
            stage.step();
            self.mirror.stepped(&mut stage, me, self.step);
            for p in stage.people.iter_mut().filter(|p| p.id == me) {
                p.before = p.hands;
            }
            return;
        }
        if let Some(room) = room {
            self.steps.clear();
            for (seat, sent) in room.newest::<Sent>() {
                for (k, hands) in sent.hands.iter().take(MOST_HERE).enumerate() {
                    self.engine.hands(seat + BESIDE * k as u8, *hands);
                }
                self.steps.push((seat, sent.step));
            }
        }
        self.engine.step();
        let opened = self.engine.stage().opened;
        if opened != self.act {
            self.act = opened;
            self.drawer.fresh();
            self.over = None;
            // (Laid in the scene before.)
            self.cues.retain(|c| !matches!(c.what, Show::Lay(..) | Show::Pieces(..)));
        }
        self.step += 1;
    }

    /// What came over the line.
    fn listen(&mut self, room: &mut Room, here: usize) {
        if self.guest() {
            let now = room.time();
            let news = room.learn::<Report>();
            let act = self.mirror.act;
            let mut stage = self.engine.stage_mut();
            let me = stage.me;
            if let Some((age, report)) = news {
                self.mirror.hear(&mut stage, me, now - age as f64, report);
            }
            self.mirror.show(&mut stage, me, now);
            let shown = self.mirror.act;
            self.unlaid.retain(|(act, ..)| *act >= shown);
            let ripe: Vec<_> = self.unlaid.extract_if(.., |(act, ..)| *act == shown).collect();
            for (_, what) in ripe {
                match what {
                    Show::Lay(id, cells) => cells.into_iter().for_each(|(cell, there)| stage.lay(id, cell.place(), there.then_some((cell.tile, cell.turn)))),
                    Show::Pieces(id, pieces) => stage.replace(id, pieces),
                    _ => {}
                }
            }
            stage.cues.clear();
            drop(stage);
            if self.mirror.act != act {
                self.drawer.fresh();
                self.over = None;
            }
            return;
        }
        self.sit(room, here);
        for (seat, ask) in room.hear::<Ask>() {
            match ask {
                Ask::Choose(node, index, who) if who % BESIDE == seat => self.engine.choose(node, index as usize, who),
                Ask::Handle(node, value, who) if who % BESIDE == seat => self.engine.handle(node, value, who),
                Ask::Choose(..) | Ask::Handle(..) => {}
                Ask::Project => room.tell(&News::Project(self.project.pack())),
            }
        }
    }

    /// What goes out over the line, and what comes back of it here.
    fn tell(&mut self, room: &mut Room) {
        if self.guest() {
            let sent = Sent { step: self.step, hands: (0..self.heads.len()).map(|k| self.hands(k)).collect() };
            room.pose(&sent);
            self.engine.stage_mut().cues.clear();
        } else {
            let mut cues = std::mem::take(&mut self.cues);
            cues.append(&mut self.engine.stage_mut().cues);
            if !cues.is_empty() {
                room.tell(&News::Cues(self.act, cues));
            }
            let (act, steps) = (self.act, self.steps.clone());
            let stage = self.engine.stage();
            room.publish(|| net::report(&stage, act, steps));
        }
        for news in room.news::<News>() {
            let News::Cues(act, cues) = news else { continue };
            for cue in cues {
                match cue.what {
                    what @ (Show::Lay(..) | Show::Pieces(..)) if self.guest() => self.unlaid.push((act, what)),
                    Show::Play(id, clip, limb, pace) => if let Some(l) = self.engine.stage_mut().lives.get_mut(&id) { l.acting.play(&clip, &limb, pace) },
                    Show::Halt(id, clip) => if let Some(l) = self.engine.stage_mut().lives.get_mut(&id) { l.acting.halt(&clip) },
                    _ => self.cues.push(cue),
                }
            }
        }
    }

    /// Shows and sounds everything.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, shelf: Shelf, easel: &mut Easel, sparks: &mut Sparks, hud: &mut Hud, speaker: &mut Speaker, shakes: &mut Shakes, settings: &Settings, menu: &Menu) {
        let me = self.me();
        for cue in std::mem::take(&mut self.cues) {
            if cue.only.is_none_or(|o| o % BESIDE == me) {
                self.cue(cue.what, shelf, sparks, hud, speaker, shakes);
            }
        }
        let k = if self.paused { 1.0 } else { self.left / DT };
        let stage = self.engine.stage();
        let head = &mut self.heads[0];
        self.sight = head.eye.see(&stage, me, head.yaw, head.pitch, k, dt);
        // The place's own music, as long as nobody asks for another.
        if self.song.is_empty() && let Some(sky) = stage.lives.values().find(|l| l.node.kind == Kind::Sky) {
            (self.song, self.heat) = (sky.node.text("song"), sky.node.number("heat"));
            if self.song.is_empty() {
                self.song = "-".into();
            }
        }
        speaker.song = self.project.songs.keys().position(|s| *s == self.song).map_or(NO_SONG, |i| shelf.songs + i);
        speaker.drive = self.heat;
        self.lens = easel.fov;
        let still = self.paused || stage.waiting || self.engine.halted().is_some();
        self.drawer.draw(&stage, &self.sight, How { k, dt: if still { 0.0 } else { dt } }, easel, sparks);
        // What shakes is only the eye.
        self.shake = (self.shake - dt * (0.5 + self.shake * 3.0)).max(0.0);
        let k = self.shake * settings.get("shake");
        if k > 0.0 {
            let t = self.clock * 38.0;
            let (x, y) = ((t * 1.1).sin() + (t * 2.3).sin() * 0.5, (t * 1.3 + 2.0).sin() + (t * 2.9).sin() * 0.5);
            let far = easel.flat.map_or(1.0, |f| f * 0.12);
            easel.eye = easel.eye * Transform::from_xyz(x * k * 0.05 * far, y * k * 0.05 * far, 0.0).with_rotation(Quat::from_rotation_z(x * k * 0.012));
        }
        self.flares.retain_mut(|f| {
            f.left -= dt * 3.0;
            easel.lamp(f.at, f.color, f.power * f.left.max(0.0).powi(2), 9.0 + f.power.sqrt() * 0.4);
            f.left > 0.0
        });
        let actions = &self.project.about.actions;
        let keys = |word: &str| actions.iter().position(|a| a.id == word).map(|i| {
            // (What has no button on a controller is not named on it.)
            let word = menu.prompt(settings, Do::first(i as u8));
            if word == "-" { String::new() } else { word }
        });
        board::show(&stage, me, &self.hand, hud, &keys);
        // Words that rise: quick at first, then they hang and fade.
        self.words.retain_mut(|w| {
            /// How long they are there, in seconds, and how far they rise, in metres.
            const THERE: f32 = 1.1;
            const RISE: f32 = 1.1;
            w.gone += dt / THERE;
            let k = 1.0 - (1.0 - w.gone).max(0.0).powi(3);
            let tall = w.tall * (1.0 + 0.7 * (1.0 - w.gone * 7.0).max(0.0)) * (1.0 - ((w.gone - 0.7) / 0.3).clamp(0.0, 1.0));
            // Close to the eye they would fill the picture.
            const NEAR: f32 = 7.0;
            let at = w.at + Vec3::Y * k * RISE;
            let tall = tall * (at.distance(self.sight.at) / NEAR).min(1.0);
            self.drawer.words(easel, &w.words, at, self.sight.turn, tall, w.color);
            w.gone < 1.0
        });
        if let Some((won, words, t)) = &self.over {
            let k = (t * 3.0).min(1.0);
            let ink = if *won { Vec3::new(1.0, 0.8, 0.25) } else { Vec3::new(1.0, 0.3, 0.2) };
            let size = 64.0 + 30.0 * (1.0 - k).powi(2);
            hud.write(At::Middle, Vec2::new(0.0, -110.0), size, ink, k, if words.is_empty() { if *won { "YOU DID IT" } else { "NOT THIS TIME" } } else { words }, true);
        }
    }

    /// Only the picture, standing still: from the game's own camera, or slowly around its start.
    pub fn still(&mut self, dt: f32, easel: &mut Easel, sparks: &mut Sparks) {
        const FAR: f32 = 13.0;
        const TURNS: f32 = 0.05;
        /// A flat world is only swayed before, so far and at such a pace.
        const SWAY: (f32, f32) = (0.1, 0.3);
        self.clock += dt;
        self.cues.clear();
        let stage = self.engine.stage();
        let own = |l: &&gos_core::stage::Live| l.node.kind == Kind::Camera && l.owner.is_none() && l.node.on("on");
        self.heads.resize_with(1, Head::default);
        self.sight = if stage.lives.values().any(|l| own(&l)) {
            self.heads[0].eye.see(&stage, stage.me, 0.0, 0.0, 1.0, dt)
        } else {
            let around = stage.lives.values().find(|l| l.node.kind == Kind::Start).map_or(Vec3::ZERO, |l| l.spot.at) + Vec3::Y * 1.6;
            let flat = stage.lives.values().any(|l| l.node.kind == Kind::Sky && l.node.on("flat"));
            let (yaw, pitch, beside) = if flat { ((self.clock * SWAY.1).sin() * SWAY.0, -0.05, Vec3::X * FAR * 0.3) } else { (0.5 + self.clock * TURNS, -0.24, Vec3::ZERO) };
            let turn = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
            Sight { at: around + beside + turn * Vec3::Z * FAR, turn, ..Sight::default() }
        };
        self.drawer.draw(&stage, &self.sight, How { k: 1.0, dt }, easel, sparks);
    }

    fn cue(&mut self, what: Show, shelf: Shelf, sparks: &mut Sparks, hud: &mut Hud, speaker: &mut Speaker, shakes: &mut Shakes) {
        match what {
            Show::Sound(name, at, volume, pitch) => {
                let Some(i) = self.project.sounds.keys().position(|s| *s == name) else { return };
                // No two of the same sound are quite the same.
                let pitch = pitch * sparks.rng.range(0.97, 1.03);
                match at {
                    Some(at) => speaker.at(shelf.sounds + i, at, volume, pitch),
                    None => speaker.play_as(shelf.sounds + i, volume, pitch),
                }
            }
            Show::Burst(at, color, many, speed) => sparks.burst(at, light(color) * 2.0, many.min(300) as usize, speed),
            Show::Blast(at, color, size) => {
                sparks.blast(at, light(color), size);
                self.flares.push(Flare { at, color: light(color), power: 500.0 * size, left: 1.0 });
            }
            Show::Puff(at, color, many, size) => sparks.puff(at, light(color) * 0.4, many.min(100) as usize, size),
            Show::Hoop(at, color, reach) => sparks.hoop(at, Vec3::Y, light(color) * 1.5, reach, 0.45),
            Show::Bolt(from, to, color, crooked) => {
                // A line only lasts a frame, so a bolt is a row of sparks and two of light.
                let color = light(color) * 3.0;
                let n = (from.distance(to) * 3.0).clamp(2.0, 80.0) as usize;
                let mut last = from;
                for i in 1..=n {
                    let off = if crooked && i < n { sparks.way() * from.distance(to) * 0.025 } else { Vec3::ZERO };
                    let next = from.lerp(to, i as f32 / n as f32) + off;
                    let along = (next - last) * 12.0;
                    sparks.add(oz_arcade::sparks::Spark { at: (last + next) * 0.5, vel: along * 0.02, color, size: 0.05, life: 0.16, tail: 1.8, grow: -0.5, ..default() });
                    last = next;
                }
                self.flares.push(Flare { at: to, color: color / 3.0, power: 160.0, left: 0.8 });
            }
            Show::Flare(at, color, power) => {
                sparks.flash(at, light(color) * 2.0, (power.sqrt() * 0.03).clamp(0.1, 3.0), 0.14);
                self.flares.push(Flare { at, color: light(color), power, left: 1.0 });
            }
            Show::Words(at, words, color) => {
                /// How tall the letters are, in metres.
                const TALL: f32 = 0.42;
                let off = Vec3::new(sparks.rng.range(-0.3, 0.3), 0.0, sparks.rng.range(-0.3, 0.3));
                self.words.push(Rising { at: at + off, words, color: light(color) * 2.2, tall: TALL, gone: 0.0 });
            }
            Show::Toast(words, color) => hud.toast(words, light(color)),
            Show::Shake(k) => self.shake = (self.shake + k).min(3.0),
            Show::Rumble(k, seconds) => shakes.0.push((k, seconds)),
            Show::Flash(color, k) => hud.flash(light(color), k),
            Show::Song(name) => self.song = if name.is_empty() { "-".into() } else { name },
            Show::Heat(k) => self.heat = k,
            // (The host's grids have them, and a guest's get them in `listen`.)
            Show::Play(..) | Show::Halt(..) => {}
            Show::Lay(..) | Show::Pieces(..) => {}
            Show::End(won, words) => self.over = Some((won, words, 0.0)),
        }
    }

    /// Lets the player choose from a list that is open: keys, pad or mouse. True if something was
    /// lit or taken, to be heard.
    pub fn choose(&mut self, menu: &Menu, touch: Touch, dt: f32, hud: &mut Hud, room: Option<&mut Room>) -> Came {
        let me = self.me();
        let open = board::open(&self.engine.stage(), me);
        let Some((id, items)) = open else {
            self.cursor = 0;
            return self.handle(menu, touch, dt, hud, room);
        };
        (self.choosing, self.pointing, self.claims) = (true, true, false);
        let last = items.len().saturating_sub(1);
        let was = self.cursor.min(last);
        let mut cursor = was;
        if menu.nav.down {
            cursor = if cursor == last { 0 } else { cursor + 1 };
        }
        if menu.nav.up {
            cursor = if cursor == 0 { last } else { cursor - 1 };
        }
        let over = board::choices(&self.engine.stage(), id, &items, cursor, touch.mouse.filter(|_| !menu.device.is_pad()), hud);
        if let Some(i) = over.filter(|_| touch.moved || touch.clicked) {
            cursor = i;
        }
        self.cursor = cursor;
        if menu.nav.accept || (touch.clicked && over.is_some()) {
            if !self.guest() {
                self.engine.choose(id, cursor, me);
            } else if let Some(room) = room {
                room.say(&Ask::Choose(id, cursor as u16, me));
            }
            self.cursor = 0;
            Came::Taken
        } else if cursor != was {
            Came::Moved
        } else {
            Came::Nothing
        }
    }

    /// What hands do in a `Menu` that is open.
    fn handle(&mut self, menu: &Menu, touch: Touch, dt: f32, hud: &Hud, mut room: Option<&mut Room>) -> Came {
        let me = self.me();
        let (deeds, came) = {
            let stage = self.engine.stage();
            self.hand.points = self.heads.first().is_some_and(|h| h.eye.points);
            let done = self.hand.handle(&stage, me, menu, touch, hud, dt);
            (self.choosing, self.pointing, self.claims) = (self.hand.stops(&stage), self.hand.menu.is_some() || self.hand.points, self.hand.claims(&stage));
            done
        };
        let mouse = touch.mouse.filter(|_| self.hand.points && !self.choosing && !self.hand.covered && !menu.device.is_pad());
        if let Some(head) = self.heads.first_mut() {
            head.mouse = mouse.and_then(|m| line(&self.sight, self.lens, hud, m));
        }
        for (id, value) in deeds {
            if !self.guest() {
                self.engine.handle(id, value, me);
            } else if let Some(room) = room.as_deref_mut() {
                room.say(&Ask::Handle(id, value, me));
            }
        }
        came
    }
}

/// The line into the world under a point of the window: from where, and which way.
fn line(sight: &Sight, lens: f32, hud: &Hud, mouse: Vec2) -> Option<(Vec3, Vec3)> {
    let share = hud.inward(At::TopLeft, mouse) * hud.grow() / hud.area.max(Vec2::ONE);
    if share.min_element() < 0.0 || share.max_element() > 1.0 {
        return None;
    }
    // Right and up from the middle, in halves of the picture's height.
    let off = Vec2::new((share.x * 2.0 - 1.0) * hud.area.x / hud.area.y.max(1.0), 1.0 - share.y * 2.0);
    Some(match sight.flat {
        Some(tall) => (sight.at + sight.turn * (off * tall * 0.5).extend(0.0), sight.turn * Vec3::NEG_Z),
        None => (sight.at, (sight.turn * (off * (lens * 0.5).tan()).extend(-1.0)).normalize()),
    })
}

/// A color of light as it is written: `#rrggbb`.
fn srgb(c: Vec3) -> String {
    let s = Color::linear_rgb(c.x, c.y, c.z).to_srgba();
    hex(Vec3::new(s.red, s.green, s.blue))
}

/// Gives the speaker all sounds and songs of a project, on a thread of its own.
#[derive(Resource, Default)]
pub struct Workshop {
    had: BTreeMap<String, u64>,
    coming: Vec<std::sync::Mutex<std::sync::mpsc::Receiver<(usize, Vec<u8>)>>>,
}

impl Workshop {
    /// Whatever is new or different since the last time.
    pub fn follow(&mut self, project: &Project, shelf: Shelf, speaker: &mut Speaker) {
        let mut todo = Vec::new();
        for (i, (name, s)) in project.sounds.iter().enumerate() {
            let n = shelf.sounds + i;
            let mark = crate::shapes::mark(&(name, s));
            if self.had.insert(format!("s{n}"), mark) != Some(mark) {
                todo.push((n, s.clone()));
            }
        }
        for (i, (name, s)) in project.songs.iter().enumerate() {
            let n = shelf.songs + i;
            let mark = crate::shapes::mark(&(name, s));
            if self.had.insert(format!("m{n}"), mark) != Some(mark) {
                speaker.learn_song(n, tune::song(name, s));
            }
        }
        if !todo.is_empty() {
            let (send, receive) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                for (n, s) in todo {
                    if send.send((n, tune::sound(&s))).is_err() {
                        return;
                    }
                }
            });
            self.coming.push(std::sync::Mutex::new(receive));
        }
    }
    /// Hands over what is ready. Call it every frame.
    pub fn deliver(&mut self, speaker: &mut Speaker) {
        self.coming.retain_mut(|c| loop {
            match c.get_mut().unwrap_or_else(|e| e.into_inner()).try_recv() {
                Ok((n, wav)) => speaker.learn(n, wav),
                Err(std::sync::mpsc::TryRecvError::Empty) => return true,
                Err(_) => return false,
            }
        });
    }
    /// Is it still at work?
    pub fn busy(&self) -> bool {
        !self.coming.is_empty()
    }
}
