//! The level editor. A piece in hand follows the cursor; its knobs are on the left, the shelves
//! along the bottom, and everything is a button on a pad, a key, or the mouse.

use crate::{
    campaign,
    controls::{Do, Hold, Inputs, Menu},
    face::Faces,
    geometry::{self, spin},
    level::{Kind, Laws, Level, MAX_PIECES, Piece, Skin, TINTS, Unit},
    look::look,
    menus::{Page, Pages},
    physics::{DT, Power, World as CourseWorld, clock},
    race::{Launch, Phase, Racer, Rig, Run, Scene, Source},
    save::{self, Profile, Settings},
    sound::{Fx, Speaker},
    stage::{Builder, Kit, Stage, model},
    ui::{self, DIM, INK, cap, paint, text},
};
use bevy::{pbr::NotShadowCaster, prelude::*, window::PrimaryWindow};
use oz_input::nav::{Direction, Repeater};
use std::f32::consts::{FRAC_PI_2, PI};

/// What the menus can tell the editor to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Order {
    Test,
    TestHere,
    Undo,
    Redo,
    SelectArea,
    Mirror,
    Stamp(usize),
    Copy,
    Save,
    Exit,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Area {
    No,
    /// Waiting for a first corner, then a second.
    First,
    Second(IVec3),
}

#[derive(Clone, PartialEq)]
struct Snap {
    pieces: Vec<Piece>,
    laws: Laws,
    world: u8,
}

#[derive(Resource)]
pub struct Editor {
    pub level: Level,
    pub file: String,
    cursor: IVec3,
    /// What is about to be placed, relative to the cursor. More than one: a stamp or a copy.
    hand: Vec<Piece>,
    /// Taken off the course to be moved: put back if dropped.
    lifted: Vec<Piece>,
    shelf: usize,
    slot: usize,
    knob: usize,
    grid: usize,
    chain: bool,
    /// At the end of the last piece placed, until the cursor is moved away.
    joined: bool,
    area: Area,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    focus: Vec3,
    pub orders: Vec<Order>,
    /// Show the level again.
    stale: bool,
    unsaved: f32,
    tested_from_start: bool,
    note: (String, f32),
    walk: Repeater,
    turn: Repeater,
    held: f32,
}

const GRIDS: [i32; 4] = [1, 2, 4, 8];

impl Default for Editor {
    fn default() -> Self {
        Self {
            level: Level::default(),
            file: String::new(),
            cursor: IVec3::ZERO,
            hand: vec![Piece::new(Kind::Box, IVec3::ZERO)],
            lifted: Vec::new(),
            shelf: 0,
            slot: 0,
            knob: 0,
            grid: 1,
            chain: true,
            joined: false,
            area: Area::No,
            undo: Vec::new(),
            redo: Vec::new(),
            yaw: 0.6,
            pitch: 0.7,
            distance: 22.0,
            focus: Vec3::ZERO,
            orders: Vec::new(),
            stale: true,
            unsaved: 0.0,
            tested_from_start: false,
            note: (String::new(), 0.0),
            walk: Repeater::default(),
            turn: Repeater::default(),
            held: 0.0,
        }
    }
}

/// Which knob is where: a piece's own, then the ones every piece has.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Knob {
    Own(usize),
    Surface,
    Paint,
    Turn,
    Grid,
    Chain,
}

struct Dial {
    knob: Knob,
    name: &'static str,
    value: String,
    /// 0..1 round the dial.
    k: f32,
}

/// How long a piece is ahead of its middle, for pieces placed by their middle.
fn reach(piece: &Piece) -> i32 {
    match piece.kind {
        Kind::Box => piece.p[2] as i32 / 2,
        Kind::Mover | Kind::Crumble | Kind::Blinker | Kind::Belt | Kind::Lift | Kind::Flipper | Kind::Swing | Kind::Trampoline => piece.p[1] as i32 / 2,
        Kind::Disc | Kind::Turntable | Kind::Bowl | Kind::Dome | Kind::Funnel => piece.p[0] as i32,
        _ => 0,
    }
}

/// Left becomes right.
pub fn mirrored(mut p: Piece) -> Piece {
    p.at.x = -p.at.x;
    p.rot = (4 - p.rot) % 4;
    match p.kind {
        Kind::Bend | Kind::Spiral => p.p[4] = 1 - p.p[4],
        Kind::PipeBend => p.p[3] = 1 - p.p[3],
        Kind::Loop | Kind::Rails => p.p[2] = -p.p[2],
        Kind::Corkscrew => p.p[3] = 1 - p.p[3],
        Kind::Carousel => p.p[5] = 1 - p.p[5],
        Kind::Roller if p.p[3] == 0 => p.p[2] = -p.p[2],
        Kind::Mover | Kind::Warp => p.p[if p.kind == Kind::Mover { 2 } else { 0 }] *= -1,
        Kind::Spinner | Kind::Turntable => p.p[3] = 1 - p.p[3],
        _ => {}
    }
    p
}

fn piece(kind: Kind, at: [i32; 3], rot: u8, skin: Skin, p: &[i16]) -> Piece {
    let mut out = Piece { rot, skin, ..Piece::new(kind, at.into()) };
    out.p[..p.len()].copy_from_slice(p);
    out
}

/// Ready-made stretches of track.
pub const STAMPS: [&str; 10] = ["BOOST LOOP", "TWIN MOVERS", "PINBALL FIELD", "CRUSHER ALLEY", "JUMP OVER", "S-BEND", "LASER HALL", "CROSSED BRIDGES", "CANNON SHOT", "GOAL PLAZA"];

pub fn stamp(index: usize) -> Vec<Piece> {
    use Skin::{Accent, Bouncy, Ice, Track, Wall};
    let bx = |at: [i32; 3], size: [i16; 3], skin| piece(Kind::Box, at, 0, skin, &size);
    match index {
        0 => vec![
            bx([0, 0, -12], [10, 1, 24], Track),
            piece(Kind::Boost, [0, 0, -14], 0, Accent, &[6, 6, 32]),
            piece(Kind::Loop, [0, 0, -24], 0, Accent, &[12, 10, 12]),
            bx([12, 0, -30], [10, 1, 12], Track),
        ],
        1 => vec![
            piece(Kind::Mover, [0, 0, -6], 0, Accent, &[10, 10, 0, 0, 14, 50, 0]),
            piece(Kind::Mover, [0, 0, -46], 0, Accent, &[10, 10, 0, 0, 14, 50, 25]),
            bx([0, 0, -72], [10, 1, 12], Track),
        ],
        2 => {
            let mut v = vec![bx([0, 0, -20], [28, 1, 40], Accent)];
            for (x, z, r) in [(0, -8, 2), (-8, -14, 2), (8, -14, 2), (0, -20, 3), (-8, -27, 2), (8, -27, 2), (0, -33, 2)] {
                v.push(piece(Kind::Bumper, [x, 0, z], 0, Track, &[r, 14]));
            }
            v.extend([-14, 14].map(|x| bx([x, 3, -20], [1, 3, 40], Bouncy)));
            v
        }
        3 => {
            let mut v = vec![bx([0, 0, -24], [10, 1, 48], Track)];
            v.extend((0..3).map(|i| piece(Kind::Crusher, [0, 0, -10 - i * 14], 0, Accent, &[10, 4, 6, 8, 30, i as i16 * 8])));
            v
        }
        4 => vec![
            bx([0, 0, -8], [10, 1, 16], Track),
            piece(Kind::Ramp, [0, 0, -16], 0, Accent, &[10, 6, 14]),
            piece(Kind::Ring, [0, 10, -46], 0, Accent, &[7, 1]),
            bx([0, -4, -74], [12, 1, 32], Track),
        ],
        5 => vec![
            piece(Kind::Bend, [0, 0, 0], 0, Track, &[24, 10, 25, 0, 1]),
            piece(Kind::Bend, [24, 0, -24], 3, Track, &[24, 10, 25, 0, 0]),
        ],
        6 => {
            let mut v = vec![bx([0, 0, -26], [10, 1, 52], Track)];
            v.extend((0..4).map(|i| piece(Kind::Laser, [0, 0, -8 - i * 12], 0, Accent, &[10, 1, 12, 12, i as i16 * 6])));
            v
        }
        7 => vec![bx([0, 0, -30], [3, 1, 60], Ice), bx([0, 14, -30], [40, 1, 4], Accent), piece(Kind::Gem, [0, 0, -30], 0, Track, &[]), bx([0, 0, -66], [12, 1, 12], Track)],
        8 => vec![bx([0, 0, -6], [10, 1, 12], Track), piece(Kind::Cannon, [0, 0, -8], 0, Accent, &[28, 45]), bx([0, 0, -168], [20, 1, 24], Accent)],
        _ => {
            let mut v = vec![piece(Kind::Disc, [0, 0, -14], 0, Accent, &[14, 1]), piece(Kind::Goal, [0, 0, -18], 0, Track, &[10])];
            v.extend([-10, 10].map(|x| piece(Kind::Decor, [x, 0, -14], 0, Wall, &[1, 8, 0])));
            v
        }
    }
}

impl Editor {
    pub fn open(&mut self, file: String, level: Level) {
        *self = Self { file, chain: self.chain, ..default() };
        // Start where the course leaves off.
        let end = level.pieces.iter().rev().find(|p| p.kind.solid()).copied();
        (self.cursor, self.hand[0].rot) = end.map_or((IVec3::ZERO, 0), |p| geometry::exit(&p));
        self.joined = true;
        self.focus = self.cursor.as_vec3() * 0.5;
        self.level = level;
    }

    fn snapshot(&self) -> Snap {
        Snap { pieces: self.level.pieces.clone(), laws: self.level.laws, world: self.level.world }
    }

    /// Call before changing the level.
    pub fn mark(&mut self) {
        let now = self.snapshot();
        if self.undo.last() != Some(&now) {
            self.undo.push(now);
            if self.undo.len() > 300 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        // It is another course now, so its time has to be earned again.
        self.level.par = 0;
        self.stale = true;
        self.unsaved += 0.001;
    }

    fn step_back(&mut self, forward: bool) -> bool {
        let now = self.snapshot();
        let from = if forward { &mut self.redo } else { &mut self.undo };
        let Some(then) = from.pop() else { return false };
        if forward { self.undo.push(now) } else { self.redo.push(now) }
        (self.level.pieces, self.level.laws, self.level.world) = (then.pieces, then.laws, then.world);
        self.level.par = 0;
        self.stale = true;
        self.unsaved += 0.001;
        true
    }

    pub fn save(&mut self) -> bool {
        self.unsaved = 0.0;
        save::save_level(&self.file, &self.level)
    }

    pub fn shelf(&self) -> usize {
        self.shelf
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.note = (text.into(), 2.6);
    }

    fn take(&mut self, shelf: usize, slot: usize) {
        self.shelf = shelf % Kind::SHELVES.len();
        let kinds = Kind::SHELVES[self.shelf].1;
        self.slot = slot % kinds.len();
        let old = self.hand[0];
        // Turn and paint carry over from the last piece.
        self.hand = vec![Piece { rot: old.rot, tint: old.tint, skin: old.skin, ..Piece::new(kinds[self.slot], IVec3::ZERO) }];
        self.knob = 0;
        self.lifted.clear();
        self.area = Area::No;
    }

    /// Where the hand's pieces would go.
    fn placed(&self) -> Vec<Piece> {
        let mut base = self.cursor;
        if self.joined && let [one] = self.hand.as_slice() {
            base += spin(IVec3::new(0, 0, -reach(one)), one.rot);
        }
        self.hand.iter().map(|p| Piece { at: base + p.at, ..*p }).collect()
    }

    fn turn_hand(&mut self) {
        for p in &mut self.hand {
            p.at = spin(p.at, 1);
            p.rot = (p.rot + 1) % 4;
        }
    }

    fn dials(&self) -> Vec<Dial> {
        let mut out = Vec::new();
        if let [p] = self.hand.as_slice() {
            for (i, param) in p.kind.params().iter().enumerate() {
                let v = p.p[i];
                let value = match (param.name, param.unit) {
                    ("LEFT / RIGHT", _) => ["LEFT", "RIGHT"][v.clamp(0, 1) as usize].into(),
                    ("UP / ALONG", _) => ["UP", "ALONG"][v.clamp(0, 1) as usize].into(),
                    ("BACKWARDS", _) => ["NO", "YES"][v.clamp(0, 1) as usize].into(),
                    ("STYLE", _) => crate::scenery::STYLES.get(v as usize).copied().unwrap_or("?").into(),
                    ("POWER", _) if p.kind == Kind::Power => Power::from(v).title().into(),
                    ("AHEAD / SIDE", _) => ["AHEAD", "SIDE"][v.clamp(0, 1) as usize].into(),
                    ("WALL / FLOOR", _) => ["WALL", "FLOOR"][v.clamp(0, 1) as usize].into(),
                    ("STARTED BY", _) if v == 0 => "RIDING".into(),
                    ("STARTED BY" | "CHANNEL" | "KEY COLOR", _) => ["ALL GEMS", "RED", "SKY", "YELLOW", "PURPLE", "GREEN", "PINK", "ORANGE", "TEAL", "BLUE"][v.clamp(0, 9) as usize].into(),
                    (_, Unit::Half) => format!("{:.1} M", v as f32 * 0.5),
                    (_, Unit::Tenth) => format!("{:.1} S", v as f32 * 0.1),
                    _ => v.to_string(),
                };
                out.push(Dial { knob: Knob::Own(i), name: param.name, value, k: (v - param.min) as f32 / (param.max - param.min).max(1) as f32 });
            }
            if p.kind.skinned() {
                let at = Skin::ALL.iter().position(|s| *s == p.skin).unwrap_or(0);
                out.push(Dial { knob: Knob::Surface, name: "SURFACE", value: p.skin.title().into(), k: at as f32 / (Skin::ALL.len() - 1) as f32 });
                out.push(Dial { knob: Knob::Paint, name: "PAINT", value: TINTS[p.tint as usize].0.into(), k: p.tint as f32 / (TINTS.len() - 1) as f32 });
            }
        }
        out.push(Dial { knob: Knob::Turn, name: "TURN", value: format!("{}", self.hand[0].rot as u32 * 90), k: self.hand[0].rot as f32 / 3.0 });
        out.push(Dial { knob: Knob::Grid, name: "GRID", value: format!("{:.1} M", GRIDS[self.grid] as f32 * 0.5), k: self.grid as f32 / 3.0 });
        out.push(Dial { knob: Knob::Chain, name: "CHAIN", value: if self.chain { "ON" } else { "OFF" }.into(), k: self.chain as i32 as f32 });
        out
    }

    fn twist(&mut self, by: i32, fast: bool) {
        let dials = self.dials();
        let Some(dial) = dials.get(self.knob) else { return };
        match dial.knob {
            Knob::Own(i) => {
                let p = &mut self.hand[0];
                let param = &p.kind.params()[i];
                let wide = (param.max - param.min) as i32;
                let step = if fast { (wide / 12).max(1) } else { 1 };
                let v = p.p[i] as i32 + by * step;
                p.p[i] = if wide <= 1 { (v - param.min as i32).rem_euclid(wide + 1) + param.min as i32 } else { v.clamp(param.min as i32, param.max as i32) } as i16;
            }
            Knob::Surface => {
                let at = Skin::ALL.iter().position(|s| *s == self.hand[0].skin).unwrap_or(0) as i32;
                self.hand[0].skin = Skin::ALL[(at + by).rem_euclid(Skin::ALL.len() as i32) as usize];
            }
            Knob::Paint => self.hand[0].tint = (self.hand[0].tint as i32 + by).rem_euclid(TINTS.len() as i32) as u8,
            Knob::Turn => (0..if by > 0 { 1 } else { 3 }).for_each(|_| self.turn_hand()),
            Knob::Grid => self.grid = (self.grid as i32 + by).clamp(0, 3) as usize,
            Knob::Chain => self.chain = !self.chain,
        }
    }

    /// The smallest piece the cursor is in or on.
    fn under(&self) -> Option<usize> {
        let at = self.cursor.as_vec3() * 0.5;
        self.level
            .pieces
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let (mid, half) = geometry::bounds(p);
                let off = (at - mid).abs() - half - Vec3::new(0.05, 0.6, 0.05);
                (off.max_element() <= 0.0).then_some((i, half.x * half.y.max(0.3) * half.z + p.pos().distance(at) * 0.01))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    fn place(&mut self) -> Result<(), &'static str> {
        let new = self.placed();
        if self.level.pieces.len() + new.len() > MAX_PIECES {
            return Err("THE LEVEL IS FULL");
        }
        self.mark();
        for p in &new {
            // There is one start and one goal; a second one moves the first.
            if matches!(p.kind, Kind::Start | Kind::Relic) {
                self.level.pieces.retain(|q| q.kind != p.kind);
            }
            self.level.pieces.retain(|q| q != p);
            self.level.pieces.push(*p);
        }
        let moved = !self.lifted.is_empty();
        self.lifted.clear();
        if self.chain && !moved && let [one] = new.as_slice() && (one.kind.solid() || reach(one) > 0) {
            let (at, rot) = geometry::exit(one);
            let at = if matches!(one.kind, Kind::Disc | Kind::Turntable | Kind::Bowl | Kind::Dome | Kind::Funnel) { one.at + spin(IVec3::new(0, 0, -reach(one)), one.rot) } else { at };
            self.cursor = at;
            self.hand[0].rot = rot;
            self.joined = true;
        } else if moved {
            self.hand = vec![new[0]];
            self.hand[0].at = IVec3::ZERO;
        }
        Ok(())
    }

    /// Everything whose point lies between two corners, taken in hand.
    fn gather(&mut self, a: IVec3, b: IVec3, cut: bool) -> usize {
        // Any height: columns are easier to aim at than boxes.
        let (lo, hi) = (a.min(b), a.max(b));
        let inside = |p: &Piece| {
            let (mid, _) = geometry::bounds(p);
            let at = (mid * 2.0).round().as_ivec3();
            (lo.x..=hi.x).contains(&at.x) && (lo.z..=hi.z).contains(&at.z)
        };
        let found: Vec<Piece> = self.level.pieces.iter().copied().filter(|p| inside(p) && p.kind != Kind::Start).collect();
        if found.is_empty() {
            return 0;
        }
        if cut {
            self.mark();
            self.level.pieces.retain(|p| !inside(p) || p.kind == Kind::Start);
            self.lifted = found.clone();
        }
        self.hand = found.iter().map(|p| Piece { at: p.at - self.cursor, ..*p }).collect();
        self.joined = false;
        found.len()
    }

    /// What still keeps it from being a level, if anything.
    pub fn missing(&self) -> Option<&'static str> {
        if !self.level.has(Kind::Start) {
            Some("NEEDS A START")
        } else if !self.level.has(Kind::Goal) {
            Some("NEEDS A GOAL")
        } else if self.level.par == 0 {
            Some("FINISH A TEST DRIVE TO SET ITS TIME")
        } else {
            None
        }
    }
}

/// Opens a level for editing.
#[derive(Event, Clone)]
pub struct Edit {
    pub file: String,
    pub level: Level,
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Editing;

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::studio::Studio>().init_resource::<Editor>()
            .add_event::<Edit>()
            .add_systems(Update, (enter, come_back, edit, obey, show, preview, frames, look_on, crate::studio::photograph, panel).chain().in_set(Editing).after(crate::race::Racing));
    }
}

fn enter(mut opened: EventReader<Edit>, mut editor: ResMut<Editor>, mut scene: ResMut<Scene>, mut pages: ResMut<Pages>, mut run: ResMut<Run>, mut commands: Commands, racers: Query<Entity, With<Racer>>) {
    let Some(edit) = opened.read().last().cloned() else { return };
    editor.open(edit.file, edit.level);
    *scene = Scene::Edit;
    pages.close();
    for e in &racers {
        commands.entity(e).despawn();
    }
    for ghost in run.ghosts.drain(..) {
        commands.entity(ghost.body).despawn();
    }
}

/// A test drive ends when it is finished or paused: straight back to work.
fn come_back(
    mut commands: Commands,
    mut editor: ResMut<Editor>,
    mut scene: ResMut<Scene>,
    mut pages: ResMut<Pages>,
    mut profile: ResMut<Profile>,
    run: Res<Run>,
    racers: Query<Entity, With<Racer>>,
) {
    if *scene != Scene::Race || run.source != Source::Test {
        return;
    }
    let done = matches!(run.phase, Phase::Done(t) if t > 2.2);
    if !done && !pages.open() {
        return;
    }
    if let Some(ms) = run.outcome.as_ref().map(|o| o.ms).filter(|_| editor.tested_from_start) {
        let first = editor.level.par == 0;
        if first || ms < editor.level.par {
            editor.level.par = ms;
            editor.say(format!("AUTHOR TIME {}", clock(ms)));
        }
        if first {
            profile.built += 1;
            profile.save();
        }
        editor.save();
    }
    pages.close();
    for e in &racers {
        commands.entity(e).despawn();
    }
    editor.stale = true;
    *scene = Scene::Edit;
}

fn edit(
    scene: Res<Scene>,
    mut editor: ResMut<Editor>,
    inputs: Inputs,
    menu: Res<Menu>,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
    mut pages: ResMut<Pages>,
    mut speaker: ResMut<Speaker>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Rig>>,
    touched: Query<(&Interaction, &Touch)>,
) {
    if *scene != Scene::Edit || pages.open() {
        return;
    }
    let ed = &mut *editor;
    let dt = time.delta_secs().min(0.1);
    ed.note.1 -= dt;
    if ed.unsaved > 0.0 {
        ed.unsaved += dt;
        if ed.unsaved > 12.0 {
            ed.save();
        }
    }
    let map = &settings.controls;
    let just = |a: Do| inputs.with(Hold::Anything, |h| map.just_pressed(a, h));
    let down = |a: Do| inputs.with(Hold::Anything, |h| map.pressed(a, h));
    let key = |k: KeyCode| inputs.keys.pressed(k);
    let control = inputs.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft]);
    let fast = down(Do::Fast);

    // ---- Looking around.
    let mut turn = inputs.stick(Hold::Anything, true, &settings) * Vec2::new(2.6, 1.8) * dt;
    let dragging = inputs.mouse.pressed(MouseButton::Right);
    if dragging {
        turn += inputs.motion.delta * Vec2::new(0.005, -0.004);
    }
    ed.yaw -= turn.x;
    ed.pitch = (ed.pitch - turn.y).clamp(0.05, 1.5);
    let hover = touched.iter().find(|(i, _)| **i != Interaction::None).map(|(i, t)| (*i, *t));
    let wheel = inputs.scroll.delta.y;

    // ---- Moving the cursor.
    let grid = GRIDS[ed.grid];
    let slot = |a: Do| map.key(a, 0).is_some_and(|b| b.pressed(&inputs.keys, &inputs.mouse));
    let walk = [Do::Forward, Do::Back, Do::Left, Do::Right].map(|a| slot(a) && !control);
    let stick = inputs.stick(Hold::Anything, false, &settings);
    ed.held = if walk.contains(&true) || stick.length() > 0.3 { ed.held + dt } else { 0.0 };
    if let Some(way) = ed.walk.step(walk, stick, dt) {
        let quarter = (ed.yaw / FRAC_PI_2).round() as i32;
        let v = match way {
            Direction::Up => IVec3::NEG_Z,
            Direction::Down => IVec3::Z,
            Direction::Left => IVec3::NEG_X,
            Direction::Right => IVec3::X,
        };
        let far = if fast { 4 } else if ed.held > 0.9 { 2 } else { 1 };
        ed.cursor += spin(v, quarter.rem_euclid(4) as u8) * grid * far;
        ed.joined = false;
    }
    for (action, by) in [(Do::Raise, 1), (Do::Lower, -1)] {
        if just(action) {
            ed.cursor.y += by * if fast { 8 } else { grid.min(2) };
            ed.joined = false;
        }
    }
    if hover.is_none() && inputs.motion.delta != Vec2::ZERO && !dragging
        && let (Ok(window), Some((camera, at))) = (windows.single(), cameras.iter().next())
        && let Some(ray) = window.cursor_position().and_then(|p| camera.viewport_to_world(at, p).ok())
    {
        let y = ed.cursor.y as f32 * 0.5;
        let t = (y - ray.origin.y) / ray.direction.y;
        if t > 0.0 && t < 300.0 {
            let hit = ray.origin + *ray.direction * t;
            let to = IVec3::new((hit.x * 2.0 / grid as f32).round() as i32 * grid, ed.cursor.y, (hit.z * 2.0 / grid as f32).round() as i32 * grid);
            // A joined piece stays put until the mouse clearly goes somewhere else.
            if to != ed.cursor && (!ed.joined || (to - ed.cursor).as_vec3().length() > 6.0) {
                ed.cursor = to;
                ed.joined = false;
            }
        }
    }

    // ---- Knobs: d-pad or arrows, or the wheel over a dial.
    let arrows = [(KeyCode::ArrowUp, GamepadButton::DPadUp), (KeyCode::ArrowDown, GamepadButton::DPadDown), (KeyCode::ArrowLeft, GamepadButton::DPadLeft), (KeyCode::ArrowRight, GamepadButton::DPadRight)]
        .map(|(k, b)| key(k) || inputs.pads.iter().any(|(_, p, _)| p.pressed(b)));
    let count = ed.dials().len();
    ed.knob = ed.knob.min(count - 1);
    match ed.turn.step(arrows, Vec2::ZERO, dt) {
        Some(Direction::Up) => {
            ed.knob = (ed.knob + count - 1) % count;
            speaker.play(Fx::Move);
        }
        Some(Direction::Down) => {
            ed.knob = (ed.knob + 1) % count;
            speaker.play(Fx::Move);
        }
        Some(way) => {
            ed.twist(if way == Direction::Left { -1 } else { 1 }, fast);
            speaker.play(Fx::Knob);
        }
        None => {}
    }
    match hover {
        Some((state, Touch::Dial(i))) => {
            if state == Interaction::Pressed && inputs.mouse.just_pressed(MouseButton::Left) {
                ed.knob = i;
            }
            if wheel != 0.0 {
                ed.knob = i;
                ed.twist(wheel.signum() as i32, fast);
                speaker.play(Fx::Knob);
            }
        }
        Some((Interaction::Pressed, Touch::Shelf(i))) if inputs.mouse.just_pressed(MouseButton::Left) => {
            ed.take(i, 0);
            speaker.play(Fx::Move);
        }
        Some((Interaction::Pressed, Touch::Slot(i))) if inputs.mouse.just_pressed(MouseButton::Left) => {
            let shelf = ed.shelf;
            ed.take(shelf, i);
            speaker.play(Fx::Move);
        }
        None if wheel != 0.0 => ed.distance = (ed.distance * (1.0 - wheel.signum() * 0.12)).clamp(5.0, 160.0),
        _ => {}
    }
    let hand_size = ed.hand.iter().map(|p| p.at.as_vec3().length()).fold(0.0, f32::max);
    if key(KeyCode::Equal) || key(KeyCode::Minus) {
        ed.distance = (ed.distance * (1.0 + if key(KeyCode::Minus) { dt } else { -dt })).clamp(5.0, 160.0);
    }
    let _ = hand_size;

    // ---- Choosing pieces.
    let kinds = Kind::SHELVES[ed.shelf].1.len();
    if just(Do::NextPiece) || just(Do::LastPiece) {
        // Past the end of a shelf comes the next shelf.
        let shelves = Kind::SHELVES.len();
        if just(Do::NextPiece) {
            if ed.slot + 1 < kinds { ed.take(ed.shelf, ed.slot + 1) } else { ed.take(ed.shelf + 1, 0) }
        } else if ed.slot > 0 {
            ed.take(ed.shelf, ed.slot - 1);
        } else {
            let shelf = (ed.shelf + shelves - 1) % shelves;
            ed.take(shelf, Kind::SHELVES[shelf].1.len() - 1);
        }
        speaker.play(Fx::Move);
    }
    if just(Do::Shelf) {
        ed.take(ed.shelf + 1, 0);
        speaker.play(Fx::Accept);
    }

    // ---- Doing things.
    let clear = hover.is_none();
    if just(Do::Tools) {
        if ed.area != Area::No || !ed.lifted.is_empty() || ed.hand.len() > 1 {
            drop_hand(ed);
            speaker.play(Fx::Back);
        } else {
            pages.push(Page::Tools);
            speaker.play(Fx::Accept);
        }
        return;
    }
    if control {
        if inputs.keys.just_pressed(KeyCode::KeyZ) {
            ed.orders.push(Order::Undo);
        } else if inputs.keys.just_pressed(KeyCode::KeyY) {
            ed.orders.push(Order::Redo);
        } else if inputs.keys.just_pressed(KeyCode::KeyS) {
            ed.orders.push(Order::Save);
        }
        return;
    }
    if just(Do::Undo) {
        ed.orders.push(Order::Undo);
    }
    if just(Do::Redo) {
        ed.orders.push(Order::Redo);
    }
    if just(Do::Test) {
        ed.orders.push(Order::Test);
        return;
    }
    if just(Do::Turn) {
        ed.turn_hand();
        speaker.play(Fx::Turn);
    }
    match ed.area {
        Area::First if just(Do::Place) && clear => {
            ed.area = Area::Second(ed.cursor);
            speaker.play(Fx::Accept);
            return;
        }
        Area::Second(a) if (just(Do::Place) || just(Do::Grab)) && clear => {
            let cut = just(Do::Grab);
            let n = ed.gather(a, ed.cursor, cut);
            ed.area = Area::No;
            ed.say(if n == 0 { "NOTHING THERE".into() } else { format!("{n} PIECES {}", if cut { "LIFTED" } else { "COPIED" }) });
            speaker.play(if n == 0 { Fx::Deny } else { Fx::Accept });
            return;
        }
        Area::No => {}
        _ => return,
    }
    if just(Do::Place) && clear {
        match ed.place() {
            Ok(()) => speaker.play(Fx::Place),
            Err(why) => {
                ed.say(why);
                speaker.play(Fx::Deny);
            }
        }
    }
    let under = ed.under();
    if just(Do::Delete) {
        if !ed.lifted.is_empty() || ed.hand.len() > 1 {
            // (What was lifted is thrown away.)
            ed.lifted.clear();
            ed.hand.truncate(1);
            ed.hand[0].at = IVec3::ZERO;
            speaker.play(Fx::Erase);
        } else if let Some(i) = under {
            ed.mark();
            ed.level.pieces.remove(i);
            speaker.play(Fx::Erase);
        }
    }
    if let Some(i) = under
        && (just(Do::Grab) || just(Do::Pick))
        && ed.lifted.is_empty()
    {
        let p = ed.level.pieces[i];
        if just(Do::Grab) {
            ed.mark();
            ed.level.pieces.remove(i);
            ed.lifted = vec![p];
            ed.cursor = p.at;
        }
        ed.hand = vec![Piece { at: IVec3::ZERO, ..p }];
        ed.joined = false;
        ed.knob = 0;
        if let Some((shelf, slot)) = Kind::SHELVES.iter().enumerate().find_map(|(s, (_, kinds))| kinds.iter().position(|k| *k == p.kind).map(|n| (s, n))) {
            (ed.shelf, ed.slot) = (shelf, slot);
        }
        speaker.play(Fx::Took);
    }
    let _ = menu;
}

fn drop_hand(ed: &mut Editor) {
    if !ed.lifted.is_empty() {
        let back = std::mem::take(&mut ed.lifted);
        ed.level.pieces.extend(back);
        ed.stale = true;
    }
    ed.area = Area::No;
    ed.hand.truncate(1);
    ed.hand[0].at = IVec3::ZERO;
}

fn obey(
    mut editor: ResMut<Editor>,
    mut launch: EventWriter<Launch>,
    mut pages: ResMut<Pages>,
    mut speaker: ResMut<Speaker>,
    mut scene: ResMut<Scene>,
) {
    for order in std::mem::take(&mut editor.orders) {
        let ed = &mut *editor;
        match order {
            Order::Test | Order::TestHere => {
                drop_hand(ed);
                if !ed.level.has(Kind::Start) {
                    ed.say("PLACE A START FIRST");
                    speaker.play(Fx::Deny);
                    continue;
                }
                ed.save();
                ed.tested_from_start = order == Order::Test;
                let from = (order == Order::TestHere).then(|| (ed.cursor.as_vec3() * 0.5, ed.hand[0].rot));
                launch.write(Launch { source: Source::Test, level: ed.level.clone(), players: vec![Hold::Anything], from, again: false });
                pages.close();
            }
            Order::Undo | Order::Redo => {
                drop_hand(ed);
                let done = ed.step_back(order == Order::Redo);
                speaker.play(if done { Fx::Turn } else { Fx::Deny });
            }
            Order::SelectArea => {
                ed.area = Area::First;
                pages.close();
            }
            Order::Mirror => {
                ed.hand.iter_mut().for_each(|p| *p = mirrored(*p));
                pages.close();
                speaker.play(Fx::Turn);
            }
            Order::Stamp(i) => {
                let rot = ed.hand[0].rot;
                ed.hand = stamp(i);
                for _ in 0..rot {
                    ed.turn_hand();
                }
                pages.close();
                speaker.play(Fx::Took);
            }
            Order::Copy => {
                let done = crate::clipboard::copy(&ed.level.to_share());
                ed.say(if done { "SHARE CODE COPIED" } else { "NO CLIPBOARD HERE" });
                pages.close();
                speaker.play(if done { Fx::Accept } else { Fx::Deny });
            }
            Order::Save => {
                let done = ed.save();
                ed.say(if done { "SAVED" } else { "COULD NOT SAVE" });
            }
            Order::Exit => {
                drop_hand(ed);
                ed.save();
                *scene = Scene::Menu;
                pages.home(Page::Title);
                pages.push(Page::Workshop(crate::menus::Aim::Solo));
            }
        }
    }
}

/// Puts the level on show again after a change, and keeps its machines running.
fn show(mut editor: ResMut<Editor>, mut stage: ResMut<Stage>, scene: Res<Scene>, time: Res<Time>, mut owed: Local<f32>) {
    if *scene != Scene::Edit {
        editor.stale = true;
        return;
    }
    if editor.stale {
        editor.stale = false;
        let (tick, now) = (stage.world.tick, stage.time);
        stage.show(&editor.level, 1, true);
        stage.world = CourseWorld { tick, ..default() };
        stage.time = now;
    }
    *owed += time.delta_secs().min(0.1);
    while *owed >= DT {
        *owed -= DT;
        stage.world.advance();
    }
    stage.time = stage.world.time();
}

#[derive(Component)]
struct Shown(Vec<Piece>, u8);

/// The hand, drawn where it would go.
fn preview(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    stage: Res<Stage>,
    mut kit: ResMut<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Query<(Entity, &Shown, &mut Transform)>,
    time: Res<Time>,
) {
    if *scene != Scene::Edit || editor.area != Area::No {
        for (e, ..) in &shown {
            commands.entity(e).despawn();
        }
        return;
    }
    let placed = editor.placed();
    let base = placed[0].at;
    // It hovers a little, so it is plain what is not there yet.
    let lift = 0.10 + 0.06 * (time.elapsed_secs() * 5.0).sin();
    let at = Transform::from_translation(base.as_vec3() * 0.5 + Vec3::Y * lift);
    let mut pieces = placed;
    pieces.iter_mut().for_each(|p| p.at -= base);
    let mut current = false;
    for (e, had, mut place) in &mut shown {
        if had.0 == pieces && had.1 == editor.level.world {
            *place = at;
            current = true;
        } else {
            commands.entity(e).despawn();
        }
    }
    if current {
        return;
    }
    let root = commands.spawn((Shown(pieces.clone(), editor.level.world), at, Visibility::default())).id();
    let mut b = Builder { commands: &mut commands, kit: &mut kit, meshes: &mut meshes, materials: &mut materials, images: &mut images, root };
    let accent = look(editor.level.world).ui;
    let mut lamps = 80;
    for p in &pieces {
        model(&mut b, p, &stage, &mut lamps);
        // Where a platform goes to.
        let far = match p.kind {
            Kind::Mover => Vec3::new(p.m(2), p.m(3), -p.m(4)),
            Kind::Lift => Vec3::Y * p.m(2),
            _ => continue,
        };
        let there = b.veil(accent, 0.22);
        let cube = b.kit.cube.clone();
        b.add(&cube, there, p.transform() * Transform::from_translation(far - Vec3::Y * 0.25).with_scale(Vec3::new(p.m(0), 0.5, p.m(1))));
    }
}

#[derive(Component)]
struct Frame;

/// Outlines: what is under the cursor, the area being chosen, and the cursor itself.
fn frames(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Frame>>,
    mut last: Local<Option<(IVec3, usize, bool, usize)>>,
) {
    let on = *scene == Scene::Edit;
    let under = if on { editor.under() } else { None };
    let key = (editor.cursor, under.map_or(usize::MAX, |i| i), on, editor.level.pieces.len() * 4 + matches!(editor.area, Area::Second(_)) as usize * 2 + (editor.area != Area::No) as usize);
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    for e in &old {
        commands.entity(e).despawn();
    }
    if !on {
        return;
    }
    let mut outline = |mid: Vec3, half: Vec3, color: Vec3, thick: f32| {
        let paint = kit.glow(&mut materials, color, 3.0);
        for axis in 0..3 {
            for (s, t) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let mut at = mid;
                let mut size = Vec3::splat(thick);
                size[axis] = half[axis] * 2.0;
                at[(axis + 1) % 3] += half[(axis + 1) % 3] * s;
                at[(axis + 2) % 3] += half[(axis + 2) % 3] * t;
                commands.spawn((Frame, Mesh3d(kit.cube.clone()), MeshMaterial3d(paint.clone()), Transform::from_translation(at).with_scale(size), NotShadowCaster));
            }
        }
    };
    let at = editor.cursor.as_vec3() * 0.5;
    if let Area::Second(a) = editor.area {
        let a = a.as_vec3() * 0.5;
        outline((a + at) * 0.5, ((a - at) * 0.5).abs() + Vec3::new(0.05, 2.0, 0.05), Vec3::new(1.0, 0.8, 0.2), 0.08);
    } else if let Some(p) = under.and_then(|i| editor.level.pieces.get(i)) {
        let (mid, half) = geometry::bounds(p);
        outline(mid, half + 0.04, INK, 0.05);
    }
    // A pole down from the cursor shows how high it is.
    let accent = look(editor.level.world).ui;
    let paint = kit.glow(&mut materials, accent, 4.0);
    commands.spawn((Frame, Mesh3d(kit.cube.clone()), MeshMaterial3d(paint.clone()), Transform::from_translation(at - Vec3::Y * 20.0).with_scale(Vec3::new(0.03, 40.0, 0.03)), NotShadowCaster));
    commands.spawn((Frame, Mesh3d(kit.thin_torus.clone()), MeshMaterial3d(paint), Transform::from_translation(at + Vec3::Y * 0.05).with_scale(Vec3::new(1.4, 0.5, 1.4)), NotShadowCaster));
}

/// The editor's camera circles the cursor.
fn look_on(mut editor: ResMut<Editor>, scene: Res<Scene>, time: Res<Time<Real>>, mut rigs: Query<(&Rig, &mut Transform, &mut Projection)>) {
    if *scene != Scene::Edit {
        return;
    }
    let ed = &mut *editor;
    let want = ed.cursor.as_vec3() * 0.5;
    let k = 1.0 - (-time.delta_secs().min(0.1) * 7.0).exp();
    let step = want - ed.focus;
    // The mouse moves the cursor inside the view; the view only follows near the edge.
    ed.focus += step.clamp_length_min(0.0) * k * ((step.length() - 1.0) / (ed.distance * 0.25)).clamp(0.0, 1.0);
    let turn = Quat::from_rotation_y(ed.yaw) * Quat::from_rotation_x(-ed.pitch);
    for (_, mut at, mut lens) in &mut rigs {
        at.rotation = turn;
        at.translation = ed.focus + turn * Vec3::Z * ed.distance;
        if let Projection::Perspective(lens) = &mut *lens {
            lens.fov = 0.9;
        }
    }
}

// ---- The panel ----------------------------------------------------------------------------

#[derive(Component)]
struct Panel;

/// What a click or the wheel on the panel is about.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    Dial(usize),
    Shelf(usize),
    Slot(usize),
}

/// A dial like on a mixing desk: a ring of lights and a needle.
fn dial(to: &mut ChildSpawnerCommands, faces: &Faces, i: usize, d: &Dial, on: bool, accent: Vec3) {
    const SIZE: f32 = 48.0;
    to.spawn((
        Touch::Dial(i),
        Interaction::default(),
        Node { width: Val::Px(96.0), height: Val::Px(90.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::top(Val::Px(6.0)), border: UiRect::all(Val::Px(2.0)), ..default() },
        BackgroundColor(if on { paint(accent, 0.20) } else { paint(INK, 0.035) }),
        BorderColor(if on { paint(accent, 1.0) } else { Color::NONE }),
        BorderRadius::all(Val::Px(10.0)),
    ))
    .with_children(|c| {
        c.spawn(Node { width: Val::Px(SIZE), height: Val::Px(SIZE), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|ring| {
            // From seven o'clock round to five.
            const LIGHTS: usize = 13;
            for n in 0..LIGHTS {
                let f = n as f32 / (LIGHTS - 1) as f32;
                let a = (-0.75 + 1.5 * f) * PI;
                let lit = f <= d.k + 0.001;
                let r = SIZE * 0.5 - 2.5;
                ring.spawn((
                    Node { position_type: PositionType::Absolute, width: Val::Px(4.0), height: Val::Px(4.0), left: Val::Px(SIZE * 0.5 - 2.0 + a.sin() * r), top: Val::Px(SIZE * 0.5 - 2.0 - a.cos() * r), ..default() },
                    BackgroundColor(if lit { paint(accent, 1.0) } else { paint(INK, 0.16) }),
                    BorderRadius::MAX,
                ));
            }
            // The paint knob wears its color.
            let face = match d.knob {
                Knob::Paint if d.k > 0.0 => Vec3::from(TINTS.iter().find(|t| t.0 == d.value).map_or([0.03; 3], |t| t.1)) * 0.8,
                _ => Vec3::splat(if on { 0.10 } else { 0.03 }),
            };
            ring.spawn((
                Node { width: Val::Px(32.0), height: Val::Px(32.0), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(2.0)), ..default() },
                BackgroundColor(paint(face, 1.0)),
                BorderColor(paint(INK, if on { 0.9 } else { 0.30 })),
                BorderRadius::MAX,
                Transform::from_rotation(Quat::from_rotation_z((-0.75 + 1.5 * d.k) * PI)),
            ))
            .with_child((Node { width: Val::Px(4.0), height: Val::Px(11.0), margin: UiRect::top(Val::Px(1.0)), ..default() }, BackgroundColor(paint(if on { INK } else { accent }, 1.0)), BorderRadius::MAX));
        });
        c.spawn(text(faces, d.value.clone(), 12.0, if on { INK } else { DIM.lerp(INK, 0.6) }, false));
        c.spawn(text(faces, d.name, 9.0, DIM.lerp(INK, 0.15), false));
    });
}

/// Every panel is the same dark glass.
fn glass(node: Node) -> impl Bundle {
    (node, BackgroundColor(paint(Vec3::new(0.005, 0.007, 0.014), 0.86)), BorderColor(paint(INK, 0.10)), BorderRadius::all(Val::Px(14.0)), BoxShadow::new(paint(Vec3::ZERO, 0.45), Val::Px(0.0), Val::Px(6.0), Val::Px(0.0), Val::Px(18.0)))
}

fn heading(c: &mut ChildSpawnerCommands, faces: &Faces, name: &str) {
    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), margin: UiRect::vertical(Val::Px(3.0)), ..default() }).with_children(|r| {
        r.spawn(text(faces, name, 10.0, DIM.lerp(INK, 0.2), false));
        r.spawn((Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, BackgroundColor(paint(INK, 0.14))));
    });
}

fn panel(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    pages: Res<Pages>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    faces: Res<Faces>,
    old: Query<Entity, With<Panel>>,
    overlay: Query<Entity, With<ui::Overlay>>,
    studio: Res<crate::studio::Studio>,
    mut last: Local<String>,
) {
    let on = *scene == Scene::Edit && !pages.open();
    let dials = editor.dials();
    let [first, ..] = editor.hand.as_slice() else { return };
    let note = if editor.note.1 > 0.0 { editor.note.0.as_str() } else { "" };
    let key = format!(
        "{on} {} {:?} {} {} {} {:?} {} {} {:?} {:?} {note} {} {:?}",
        studio.hung, editor.hand.len(), editor.shelf, editor.slot, editor.knob, dials.iter().map(|d| &d.value).collect::<Vec<_>>(), editor.level.pieces.len(), editor.level.name, editor.area, editor.cursor.y, editor.level.par + editor.level.world as u32, menu.device
    );
    if *last == key {
        return;
    }
    *last = key;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(camera) = overlay.iter().next().filter(|_| on) else { return };
    let accent = look(editor.level.world).ui;
    let faces = &*faces;
    let world = editor.level.world;
    let column = |gap| Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(gap), padding: UiRect::all(Val::Px(14.0)), border: UiRect::all(Val::Px(1.0)), position_type: PositionType::Absolute, ..default() };
    let grid = || Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), ..default() };
    let row = |gap| Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: Val::Px(gap), ..default() };
    commands.spawn((Panel, UiTargetCamera(camera), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), position_type: PositionType::Absolute, ..default() })).with_children(|page| {
        // The piece in hand and its knobs.
        page.spawn(glass(Node { left: Val::Px(16.0), top: Val::Px(16.0), width: Val::Px(326.0), ..column(5.0) })).with_children(|c| {
            let many = editor.hand.len();
            c.spawn(Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|top| {
                if many == 1 && let Some(image) = studio.picture(world, first.kind) {
                    top.spawn((Node { width: Val::Px(84.0), height: Val::Px(50.0), flex_shrink: 0.0, ..default() }, ImageNode::new(image), BackgroundColor(paint(INK, 0.06)), BorderRadius::all(Val::Px(8.0))));
                }
                top.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), flex_shrink: 1.0, ..default() }).with_children(|t| {
                    t.spawn(text(faces, if many > 1 { format!("{many} PIECES") } else { first.kind.title().into() }, 20.0, INK, true));
                    t.spawn(text(faces, if many > 1 { "PLACE AS OFTEN AS YOU LIKE" } else { first.kind.blurb() }, 10.0, accent.lerp(INK, 0.45), false));
                });
            });
            let own = dials.iter().take_while(|d| !matches!(d.knob, Knob::Turn | Knob::Grid | Knob::Chain)).count();
            if own > 0 {
                heading(c, faces, "SHAPE AND LOOK");
                c.spawn(grid()).with_children(|g| {
                    for (i, d) in dials[..own].iter().enumerate() {
                        dial(g, faces, i, d, i == editor.knob, accent);
                    }
                });
            }
            heading(c, faces, "PLACING");
            c.spawn(grid()).with_children(|g| {
                for (i, d) in dials.iter().enumerate().skip(own) {
                    dial(g, faces, i, d, i == editor.knob, accent);
                }
            });
        });
        // The level.
        page.spawn(glass(Node { right: Val::Px(16.0), top: Val::Px(16.0), width: Val::Px(270.0), ..column(6.0) })).with_children(|c| {
            c.spawn(text(faces, editor.level.name.clone(), 20.0, INK, true));
            heading(c, faces, campaign::WORLDS[world as usize % 5].name);
            let line = |a: &str, b: String| ui::pair(a, b).size(12.0).color(DIM.lerp(INK, 0.55));
            ui::words(c, faces, &line("PIECES", format!("{} / {MAX_PIECES}", editor.level.pieces.len())));
            let full = editor.level.pieces.len() as f32 / MAX_PIECES as f32;
            c.spawn((Node { height: Val::Px(4.0), ..default() }, BackgroundColor(paint(INK, 0.12)), BorderRadius::MAX)).with_child((Node { width: Val::Percent((full * 100.0).max(1.5)), height: Val::Percent(100.0), ..default() }, BackgroundColor(paint(accent, 1.0)), BorderRadius::MAX));
            ui::words(c, faces, &line("CURSOR HEIGHT", format!("{:.1} M", editor.cursor.y as f32 * 0.5)));
            match editor.missing() {
                Some(what) => c.spawn(text(faces, what, 12.0, crate::race::GOLD, false)),
                None => c.spawn(text(faces, format!("AUTHOR TIME  {}", clock(editor.level.par)), 12.0, crate::race::GOOD, false)),
            };
        });
        let shout = match editor.area {
            Area::First => "MARK ONE CORNER",
            Area::Second(_) => "MARK THE OTHER CORNER",
            Area::No => note,
        };
        if !shout.is_empty() {
            page.spawn(Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), top: Val::Px(150.0), justify_content: JustifyContent::Center, ..default() }).with_child((text(faces, shout, 32.0, INK, true), TextShadow { offset: Vec2::splat(3.0), color: paint(Vec3::ZERO, 0.8) }));
        }
        // The dock: shelves as tabs, parts as cards, and what the buttons do.
        page.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(12.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|dock| {
            dock.spawn(glass(Node { position_type: PositionType::Relative, width: Val::Px(1_172.0), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)), ..column(8.0) })).with_children(|c| {
                c.spawn(row(4.0)).with_children(|r| {
                    for (i, (name, _)) in Kind::SHELVES.iter().enumerate() {
                        let here = i == editor.shelf;
                        r.spawn((
                            Touch::Shelf(i),
                            Interaction::default(),
                            Node { width: Val::Px(112.0), height: Val::Px(26.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                            BackgroundColor(if here { paint(accent, 1.0) } else { paint(INK, 0.05) }),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_child(text(faces, *name, 12.0, if here { Vec3::splat(0.01) } else { DIM.lerp(INK, 0.55) }, false));
                    }
                });
                c.spawn(Node { height: Val::Px(92.0), ..row(6.0) }).with_children(|r| {
                    for (i, kind) in Kind::SHELVES[editor.shelf].1.iter().enumerate() {
                        let here = i == editor.slot;
                        r.spawn((
                            Touch::Slot(i),
                            Interaction::default(),
                            Node { width: Val::Px(108.0), height: Val::Px(92.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect { top: Val::Px(3.0), bottom: Val::Px(6.0), ..default() }, border: UiRect::all(Val::Px(2.0)), ..default() },
                            BackgroundColor(if here { paint(accent, 0.24) } else { paint(INK, 0.055) }),
                            BorderColor(if here { paint(accent, 1.0) } else { Color::NONE }),
                            BorderRadius::all(Val::Px(10.0)),
                        ))
                        .with_children(|card| {
                            let mut shot = card.spawn(Node { width: Val::Px(100.0), height: Val::Px(60.0), ..default() });
                            if let Some(image) = studio.picture(world, *kind) {
                                shot.insert(ImageNode::new(image).with_color(Color::WHITE.with_alpha(if here { 1.0 } else { 0.85 })));
                            }
                            card.spawn(text(faces, kind.title(), 9.5, if here { INK } else { DIM.lerp(INK, 0.6) }, false));
                        });
                    }
                });
                c.spawn(row(17.0)).with_children(|r| {
                    let knobs = if menu.device.is_pad() { "D-PAD" } else { "ARROWS" };
                    for (action, what) in [(Do::Place, "PLACE"), (Do::Grab, "GRAB"), (Do::Delete, "DELETE"), (Do::Turn, "TURN")] {
                        cap(r, faces, &menu.prompt(&settings, action), what);
                    }
                    cap(r, faces, knobs, "KNOBS");
                    for (action, what) in [(Do::Shelf, "SHELF"), (Do::NextPiece, "NEXT"), (Do::Raise, "UP"), (Do::Lower, "DOWN"), (Do::Undo, "UNDO"), (Do::Tools, "TOOLS")] {
                        cap(r, faces, &menu.prompt(&settings, action), what);
                    }
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Course;

    #[test]
    fn chains_join_up_and_undo_goes_all_the_way_back() {
        let mut ed = Editor::default();
        ed.open("t".into(), Level::default());
        let before = ed.level.pieces.clone();
        for (shelf, slot) in [(0, 1), (1, 0), (0, 0), (1, 1), (0, 4)] {
            ed.take(shelf, slot);
            ed.joined = true;
            ed.place().unwrap();
        }
        assert_eq!(ed.level.pieces.len(), before.len() + 5);
        // Each one's near end lies on the far end of the one before.
        let laid = &ed.level.pieces[before.len()..];
        for pair in laid.windows(2) {
            let (end, rot) = geometry::exit(&pair[0]);
            let near = pair[1].at - spin(IVec3::new(0, 0, -reach(&pair[1])), pair[1].rot);
            assert_eq!((end, rot), (near, pair[1].rot));
        }
        while ed.step_back(false) {}
        assert_eq!(ed.level.pieces, before);
        while ed.step_back(true) {}
        assert_eq!(ed.level.pieces.len(), before.len() + 5);
    }

    #[test]
    fn every_knob_of_every_piece_turns_and_stays_in_range() {
        let mut ed = Editor::default();
        for (shelf, (_, kinds)) in Kind::SHELVES.iter().enumerate() {
            for slot in 0..kinds.len() {
                ed.take(shelf, slot);
                for knob in 0..ed.dials().len() {
                    ed.knob = knob;
                    for by in [1, 1, -1, -1, -1] {
                        ed.twist(by, true);
                        let d = &ed.dials()[knob];
                        assert!((0.0..=1.0).contains(&d.k), "{} {}", d.name, d.k);
                    }
                }
                Course::new(&Level { pieces: ed.placed(), ..default() });
            }
        }
    }

    #[test]
    fn mirroring_twice_changes_nothing() {
        for i in 0..STAMPS.len() {
            for p in stamp(i) {
                assert_eq!(mirrored(mirrored(p)), p);
            }
        }
    }
}
