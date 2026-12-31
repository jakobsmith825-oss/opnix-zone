//! Shows a [`Stage`]: every frame it is asked what stands where, and the easel is told. The desk
//! and the running game are drawn by this same code, so what is built is what is played.

use crate::{blocks::Kit, look, shapes};
use oz_arcade::{
    easel::Surface,
    prelude::*,
    robot::{self, Stance},
    sparks::Spark,
};
use gos_core::{
    assets::{Form, Model},
    eye::View as Sight,
    kinds::Kind,
    laid::{At, PIECE},
    project::Project,
    scene::{Id, Spot},
    stage::{Live, Stage},
    value::light,
};
use std::{collections::{BTreeMap, HashMap}, f32::consts::TAU, sync::Arc};

/// The width of view the setting starts out with; what a player adds to it is added to any camera.
const USUAL_WIDE: f32 = 85.0;
/// Shapes nobody has asked for in so many seconds are dropped.
const KEPT: f32 = 6.0;
/// How far a robot gets with one round of its legs, in metres.
const STRIDE: f32 = 2.3;

/// As the renderer has it.
pub fn place(s: &Spot) -> Transform {
    Transform { translation: s.at, rotation: s.turn, scale: s.size }
}

/// What is drawn beside the scene itself.
#[derive(Clone, Copy, Default)]
pub struct How {
    /// How far between the last step and this one.
    pub k: f32,
    /// Seconds since the last frame; 0 stands still.
    pub dt: f32,
}

/// Remembers what has been made, and how far everyone's legs are.
#[derive(Default)]
pub struct Drawer {
    project: Option<Arc<Project>>,
    marks: HashMap<String, u64>,
    /// How large each was when it was first seen: shapes are made for that.
    first: HashMap<Id, Vec3>,
    legs: HashMap<Id, f32>,
    due: HashMap<Id, f32>,
    grids: HashMap<Id, (u32, Vec<(String, Vec3)>)>,
    used: HashMap<String, f32>,
    clock: f32,
    /// How each model that moves stands, and stood when its movement became another.
    poses: HashMap<Id, Posed>,
    /// How far what stands in the way has turned see-through.
    sheer: HashMap<Id, f32>,
    /// How far each model reaches from where it stands.
    reach: HashMap<String, f32>,
    /// Grids that are lit, as far as they are drawn.
    walls: HashMap<Id, Walls>,
    /// Shapes of walls that are gone.
    fallen: Vec<String>,
    /// How much of the light gets to where each stands, eased.
    gloom: HashMap<Id, f32>,
}

/// A grid that is lit, as it is drawn.
#[derive(Default)]
struct Walls {
    kit: Option<Arc<Kit>>,
    /// What the kit is for: the set and the size of a cell.
    of: (String, f32),
    /// By piece: its mark when it was made, its shape, if there is anything to see, and what shines in it.
    pieces: HashMap<At, (u32, Option<String>, Vec<(At, u8)>)>,
    made: u64,
}
/// So much light is on everything in the deepest dark, as a share of the usual.
const DARKEST: f32 = 0.05;
/// How quickly it changes for somebody who goes into the dark: shares of the way a second.
const DIMS: f32 = 6.0;
/// Lamps of a grid further away than this give no light of their own, in metres; it is painted on.
const LAMPS_NEAR: f32 = 16.0;

/// How much is seen through what stands between the eye and whom it looks after.
const SHEER: f32 = 0.82;
/// How quickly it turns so, and back: shares of the way a second.
const VEILING: (f32, f32) = (9.0, 4.0);
/// Where somebody is looked for besides their middle, in metres to the right and up: all of these
/// must be free for them to be seen.
const LOOKS: [(f32, f32); 5] = [(0.0, 0.0), (0.45, 0.1), (-0.45, 0.1), (0.0, 0.4), (0.0, -0.8)];
/// What is nearer to them than this does not stand in the way; it is what they lean on.
const BESIDE: f32 = 0.5;

type Pose = Vec<(String, Quat, Vec3)>;

#[derive(Default)]
struct Posed {
    clip: String,
    now: Pose,
    from: Pose,
    since: f32,
}
/// So many seconds one movement takes to become another.
const BLEND: f32 = 0.13;

impl Drawer {
    /// Another scene: nothing that was remembered of nodes counts any more.
    pub fn fresh(&mut self) {
        self.first.clear();
        self.legs.clear();
        self.due.clear();
        self.grids.clear();
        self.poses.clear();
        self.sheer.clear();
        self.gloom.clear();
        self.tear_down();
    }
    /// The project is another, or has changed.
    pub fn follow(&mut self, project: &Arc<Project>) {
        if self.project.as_ref().is_some_and(|p| Arc::ptr_eq(p, project)) {
            return;
        }
        self.project = Some(project.clone());
        self.marks.clear();
        self.grids.clear();
        self.reach.clear();
        self.tear_down();
    }
    /// Gives the project back for as long as it is changed. [`Drawer::renew`] brings it again.
    pub fn lend(&mut self) {
        self.project = None;
    }
    /// The project is this one now, and it is known what is different: something on the shelves, or
    /// which nodes there are. What is the same is not worked out again.
    pub fn renew(&mut self, project: &Arc<Project>, things: bool, nodes: bool) {
        self.project = Some(project.clone());
        if things {
            self.marks.clear();
            self.reach.clear();
        }
        if things || nodes {
            self.grids.clear();
            self.tear_down();
        }
    }
    /// The walls are not needed any more.
    fn tear_down(&mut self) {
        for (_, w) in self.walls.drain() {
            self.fallen.extend(w.pieces.into_values().filter_map(|p| p.1));
        }
    }
    /// How much is missing of the light where that is: in a cave nearly all, beside a torch little.
    fn gloom(&mut self, stage: &Stage, id: Id, at: Vec3, dt: f32) -> f32 {
        let mut best: Option<f32> = None;
        for g in stage.of(Kind::Grid) {
            let Some(l) = stage.lives.get(g) else { continue };
            let Some(light) = &l.light else { continue };
            let cell = (l.spot.inward(at) / l.node.number("cell")).floor().as_ivec3();
            let Some(cell) = gos_core::stage::cell_at(cell) else { continue };
            let (lamps, sky) = light.seen(cell);
            let here = (sky * sky * (3.0 - 2.0 * sky)).max(lamps.max_element().powi(2)).max(DARKEST);
            best = Some(best.map_or(here, |b| b.min(here)));
        }
        let Some(want) = best else { return 0.0 };
        let now = self.gloom.entry(id).or_insert(want);
        *now += (want - *now) * (1.0 - (-DIMS * dt).exp());
        // (In steps, or there would be a material for every shade.)
        const STEPS: f32 = 12.0;
        1.0 - (*now * STEPS).round() / STEPS
    }
    fn mark<T: std::fmt::Debug>(&mut self, shelf: &str, name: &str, of: &T) -> u64 {
        *self.marks.entry(format!("{shelf}{name}")).or_insert_with(|| shapes::mark(of))
    }
    /// A shape by its name, made if it is not there yet.
    fn need(&mut self, easel: &mut Easel, name: &str, make: impl FnOnce() -> Sculpt) {
        if self.used.insert(name.to_string(), self.clock).is_none() || !easel.knows(name) {
            easel.shape(name, make());
        }
    }

    /// All of it, for this frame.
    pub fn draw(&mut self, stage: &Stage, sight: &Sight, how: How, easel: &mut Easel, sparks: &mut Sparks) {
        self.follow(&stage.project);
        self.clock += how.dt.max(1.0 / 240.0);
        if !easel.knows("robot hips") {
            robot::shapes(easel);
        }
        let sky = stage.lives.values().find(|l| l.node.kind == Kind::Sky).map(|l| &l.node);
        easel.air = Some(look::air(sky));
        if let Some((way, wide, color)) = sky.and_then(look::disc) {
            /// Far enough to stand behind everything, in metres.
            const AWAY: f32 = 1_900.0;
            easel.put_light("ball", Transform::from_translation(sight.at + way * AWAY).with_scale(Vec3::splat(AWAY * wide)), Paint::Light(color));
        }
        easel.eye = Transform::from_translation(sight.at).with_rotation(sight.turn);
        easel.wider = sight.wide - USUAL_WIDE;
        easel.flat = sight.flat;
        self.fallen.drain(..).for_each(|name| easel.forget(&name));
        // From the top down: what stands in something hidden is hidden too.
        let mut todo = vec![stage.top];
        while let Some(id) = todo.pop() {
            let Some(l) = stage.lives.get(&id).filter(|l| !l.node.hidden) else { continue };
            if id == sight.inside {
                self.held(stage, id, sight, how, easel, sparks);
                continue;
            }
            todo.extend(&l.kids);
            let spot = l.was.toward(&l.spot, how.k);
            easel.sheer = self.veil(stage, id, l, &spot, sight, how.dt);
            easel.gloom = if matches!(l.node.kind, Kind::Model | Kind::Robot | Kind::Body | Kind::Solid | Kind::Sprite | Kind::Mover) { self.gloom(stage, id, spot.at + Vec3::Y * 0.5, how.dt) } else { 0.0 };
            self.node(stage, id, l, &spot, sight, how, easel, sparks);
        }
        (easel.sheer, easel.gloom) = (0.0, 0.0);
        if self.clock as u32 != (self.clock - how.dt) as u32 {
            let now = self.clock;
            self.used.retain(|name, at| {
                let keep = now - *at < KEPT;
                if !keep {
                    easel.forget(name);
                }
                keep
            });
        }
    }

    /// How much is to be seen through something: more, bit by bit, while it stands in the way.
    fn veil(&mut self, stage: &Stage, id: Id, l: &Live, spot: &Spot, sight: &Sight, dt: f32) -> f32 {
        let blocks = sight.clear.is_some_and(|clear| self.blocks(stage, l, spot, sight, clear));
        let now = self.sheer.get(&id).copied();
        if !blocks && now.is_none() {
            return 0.0;
        }
        let now = now.unwrap_or(0.0);
        let next = if blocks { now + (SHEER - now) * (1.0 - (-VEILING.0 * dt).exp()) } else { now - now * (1.0 - (-VEILING.1 * dt).exp()) };
        /// So little is not seen.
        const LEAST: f32 = 0.02;
        if !blocks && next < LEAST {
            self.sheer.remove(&id);
            return 0.0;
        }
        self.sheer.insert(id, next);
        next
    }

    /// Whether something stands between the eye and who must be seen.
    fn blocks(&mut self, stage: &Stage, l: &Live, spot: &Spot, sight: &Sight, clear: Vec3) -> bool {
        let n = &l.node;
        if !matches!(n.kind, Kind::Solid | Kind::Mover | Kind::Model) {
            return false;
        }
        let name = n.text("model");
        let model = stage.project.models.get(&name);
        let size = n.vec("size");
        let reach = match model {
            Some(m) => *self.reach.entry(name).or_insert_with(|| {
                let (low, high) = m.bounds();
                low.abs().max(high.abs()).length()
            }),
            None if n.kind == Kind::Model => return false,
            None => size.length() * 0.5,
        };
        // Most are nowhere near, and that is quickly told.
        let way = clear - sight.at;
        let along = ((spot.at - sight.at).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
        if (sight.at + way * along).distance(spot.at) > reach * spot.size.abs().max_element() + 1.0 {
            return false;
        }
        // Whom it is about, and everybody else who moves, stays as they are.
        if Self::carried(stage, l) {
            return false;
        }
        let own = |p: Vec3| spot.turn.inverse() * (p - spot.at) / spot.size.map(|v| if v.abs() < 1e-4 { 1e-4 } else { v });
        let from = own(sight.at);
        LOOKS.iter().any(|(right, up)| {
            let to = clear + sight.turn * Vec3::new(*right, *up, 0.0);
            let far = to.distance(sight.at);
            let to = own(sight.at.lerp(to, ((far - BESIDE) / far.max(1e-3)).clamp(0.0, 1.0)));
            match model {
                Some(m) => m.meets(from, to),
                None => {
                    let form = match n.word("shape") {
                        "ball" => Form::Ball,
                        "can" | "capsule" => Form::Rod,
                        _ => Form::Block,
                    };
                    gos_core::assets::Part::new(form, [0.0; 3], size.to_array(), "#ffffff").meets(from, to)
                }
            }
        })
    }

    /// Whether something goes along with a walker or a body.
    fn carried(stage: &Stage, l: &Live) -> bool {
        let mut up = l.node.parent;
        while let Some(p) = stage.lives.get(&up) {
            if matches!(p.node.kind, Kind::Walker | Kind::Body) {
                return true;
            }
            up = p.node.parent;
        }
        false
    }

    /// What somebody sees of themselves while they look out of their own eyes: what stands in the
    /// camera, for that goes along with it. A gun, a torch, a pair of hands.
    fn held(&mut self, stage: &Stage, whose: Id, sight: &Sight, how: How, easel: &mut Easel, sparks: &mut Sparks) {
        let eye = stage.branch(whose).into_iter().filter_map(|id| stage.lives.get(&id)).find(|l| l.node.kind == Kind::Camera && l.node.on("on"));
        // (Smaller and as much nearer, which looks the same: so it does not reach into a wall one stands at.)
        const NEARER: f32 = 0.4;
        let base = Spot { at: sight.at, turn: sight.turn, size: Vec3::splat(NEARER) };
        let mut todo: Vec<(Id, Spot)> = eye.into_iter().flat_map(|l| l.kids.iter().map(|k| (*k, base))).collect();
        while let Some((id, up)) = todo.pop() {
            let Some(l) = stage.lives.get(&id).filter(|l| !l.node.hidden) else { continue };
            let own = &l.node.place;
            let spot = Spot { at: up.at + up.turn * (own.at * up.size), turn: up.turn * own.spin(), size: up.size * own.size };
            todo.extend(l.kids.iter().map(|k| (*k, spot)));
            easel.gloom = self.gloom(stage, id, sight.at, how.dt);
            easel.airy = true;
            self.node(stage, id, l, &spot, sight, how, easel, sparks);
        }
        easel.airy = false;
    }

    fn node(&mut self, stage: &Stage, id: Id, l: &Live, spot: &Spot, sight: &Sight, how: How, easel: &mut Easel, sparks: &mut Sparks) {
        let n = &l.node;
        let at = place(spot);
        match n.kind {
            Kind::Solid | Kind::Mover | Kind::Body => {
                let model = n.text("model");
                if let Some(m) = stage.project.models.get(&model) {
                    // (A model stands in the middle of a body as it was made: its feet at the node.)
                    return self.model(easel, &model, m, None, 0.0, at, skin(n), n.on("shadow"));
                }
                let whole = *self.first.entry(id).or_insert(spot.size) * n.vec("size");
                let form = n.text("shape");
                let stuff = n.text("surface");
                let name = format!("form {form} {stuff} {:.3} {:.3} {:.3}", whole.x, whole.y, whole.z);
                self.need(easel, &name, || solid(&form, &stuff, whole));
                let scale = spot.size * n.vec("size") / whole.map(|v| if v.abs() < 1e-6 { 1.0 } else { v });
                let (color, glow) = (light(n.vec("color")), n.number("glow"));
                let (at, paint) = (Transform { scale, ..at }, if n.on("airy") { Paint::Haze(color * (1.0 + glow)) } else if glow > 0.0 { Paint::Light(color * glow) } else { Paint::Tint(color) });
                if n.on("shadow") { easel.put(&name, at, paint) } else { easel.put_light(&name, at, paint) }
            }
            Kind::Model => {
                let name = n.text("model");
                let Some(m) = stage.project.models.get(&name) else { return };
                let paint = skin(n);
                // In the hand of what it stands in.
                let mut at = at;
                let limb = n.word("limb");
                if !limb.is_empty()
                    && let Some(up) = stage.lives.get(&n.parent)
                    && let Some((_, turn, shift)) = self.poses.get(&n.parent).and_then(|p| p.now.iter().find(|p| p.0 == limb))
                {
                    let own = Transform { translation: n.place.at, rotation: n.place.spin(), scale: n.place.size };
                    at = place(&up.was.toward(&up.spot, how.k)) * Transform::from_translation(*shift).with_rotation(*turn) * own;
                }
                if m.clips.is_empty() && m.limbs.is_empty() {
                    return self.model(easel, &name, m, None, 0.0, at, paint, n.on("shadow"));
                }
                let (clip, t) = stage.clip_of(id).unwrap_or_default();
                let spot = gos_core::scene::Spot { at: at.translation, turn: at.rotation, size: at.scale };
                let mut pose = l.acting.pose(m, &clip, t, &spot);
                let shown = clip.clone();
                // One movement becomes the other; it does not jump there.
                let p = self.poses.entry(id).or_default();
                if p.clip != clip {
                    (p.from, p.since, p.clip) = (std::mem::take(&mut p.now), self.clock, clip);
                }
                let k = (self.clock - p.since) / BLEND;
                if k < 1.0 {
                    let k = k * k * (3.0 - 2.0 * k);
                    for (limb, turn, shift) in &mut pose {
                        if let Some((_, q, s)) = p.from.iter().find(|f| f.0 == *limb) {
                            (*turn, *shift) = (q.slerp(*turn, k), s.lerp(*shift, k));
                        }
                    }
                }
                p.now.clone_from(&pose);
                self.posed(easel, &name, m, pose, &|limb| l.acting.picture(m, &shown, t, limb), at, paint, n.on("shadow"));
            }
            Kind::Sprite => {
                let name = n.text("sprite");
                let Some(s) = stage.project.sprites.get(&name) else { return };
                let mark = self.mark("s", &name, s);
                let (frame, thick, glow) = (s.frame(&n.text("clip"), l.clock), n.number("thick"), n.number("glow"));
                let shape = format!("sprite {mark:x} {frame} {thick} {glow}");
                self.need(easel, &shape, || shapes::picture(s, frame, thick, glow));
                let k = 1.0 / n.number("pixels").max(1.0);
                let flip = Vec3::new(if n.on("flip") { -k } else { k }, k, k);
                let at = Transform { rotation: facing(&n.text("facing"), spot.turn, sight), scale: spot.size * flip, ..at };
                easel.put(&shape, at, tint(light(n.vec("color")), 0.0));
            }
            Kind::Words => {
                let text = l.shown.clone().unwrap_or_else(|| n.text("text"));
                let name = format!("words {text}");
                self.need(easel, &name, || shapes::words(&text));
                let at = Transform { rotation: facing(&n.text("facing"), spot.turn, sight), scale: spot.size * n.number("tall"), ..at };
                let (color, glow) = (light(n.vec("color")), n.number("glow"));
                easel.put_light(&name, at, if glow > 0.0 { Paint::Light(color * glow) } else { Paint::Tint(color) });
            }
            Kind::Lamp => {
                let wave = (self.clock * 9.0 + id as f32 * 1.7).sin() * 0.5 + (self.clock * 23.0 + id as f32).sin() * 0.3 + (self.clock * 41.0).sin() * 0.2;
                let k = 1.0 - n.number("flicker") * (0.5 + 0.5 * wave);
                easel.lamp(spot.at, light(n.vec("color")), n.number("power") * k, n.number("reach"));
            }
            Kind::Sparks if n.on("on") && how.dt > 0.0 => {
                let due = self.due.entry(id).or_default();
                *due = (*due + n.number("rate") * how.dt).min(60.0);
                let many = due.floor();
                *due -= many;
                for _ in 0..many as usize {
                    shed(sparks, &n.text("look"), spot, light(n.vec("color")), n.number("scale"), n.number("speed"), n.number("spread"));
                }
            }
            Kind::Land => {
                let name = format!("land {:x}", shapes::mark(&(&n.props, "land")));
                self.need(easel, &name, || shapes::land(n));
                easel.put(&name, at, Paint::Own);
                let (water, wide) = (n.number("water"), n.number("wide"));
                if water > -199.0 {
                    let name = format!("water {wide:.0}");
                    self.need(easel, &name, || {
                        let mut s = Sculpt::new();
                        s.of(Surface::Enamel).block(Vec3::NEG_Y * 0.05, Vec3::new(wide * 4.0, 0.1, wide * 4.0), Vec3::new(0.02, 0.13, 0.20));
                        s
                    });
                    easel.put_light(&name, at * Transform::from_xyz(0.0, water + (self.clock * 0.7).sin() * 0.03, 0.0), Paint::Metal(Vec3::ONE));
                }
            }
            Kind::Grid if l.light.is_some() => self.walls(stage, id, l, at, sight, easel),
            Kind::Grid => self.grid(stage, id, l, at, easel),
            Kind::Robot => {
                let own = light(n.vec("color"));
                let color = if own.min_element() > 0.99 { l.owner.and_then(|o| stage.person(o)).map_or(Vec3::new(0.25, 0.55, 0.95), |p| light(p.color)) } else { own };
                let stance = self.stance(stage, id, l, how.dt);
                robot::draw(easel, at, &stance, color);
            }
            _ => {}
        }
    }

    /// The walker something stands in, if it does.
    fn walker<'a>(stage: &'a Stage, l: &Live) -> Option<(Id, &'a Live)> {
        let mut up = l.node.parent;
        while let Some(p) = stage.lives.get(&up) {
            if p.node.kind == Kind::Walker {
                return Some((up, p));
            }
            up = p.node.parent;
        }
        None
    }

    fn stance(&mut self, stage: &Stage, id: Id, l: &Live, dt: f32) -> Stance {
        let walker = Self::walker(stage, l);
        let speed = walker.map_or(0.0, |(_, w)| w.velocity.with_y(0.0).length());
        let legs = self.legs.entry(id).or_default();
        *legs = (*legs + speed * dt / STRIDE * TAU) % TAU;
        let mut s = match (l.node.text("pose").as_str(), walker) {
            ("wave", _) => Stance::wave(self.clock),
            ("fall", _) => Stance::fall(self.clock),
            ("slide", _) => Stance::slide(),
            ("sit", _) => Stance { hip: 0.32, legs: [(1.5, -1.4), (1.5, -1.4)], arms: [(0.6, 0.1, 0.5); 2], ..default() },
            (_, Some((_, w))) if !w.walk.grounded && w.walk.airborne > 0.08 => Stance::leap(w.velocity.y > 0.0),
            (_, Some((_, w))) => {
                let top = w.node.number("speed").max(0.1);
                let mut s = Stance::run(*legs, (speed / top).clamp(0.0, 1.0));
                if speed < 0.2 {
                    // Nobody stands quite still.
                    let breath = (self.clock * 2.1 + id as f32).sin();
                    s.hip += breath * 0.008;
                    s.arms = s.arms.map(|a| (a.0, a.1 + breath * 0.02, a.2));
                }
                s
            }
            _ => Stance { hip: Stance::default().hip + (self.clock * 2.1).sin() * 0.008, ..default() },
        };
        let face = l.node.number("face") as usize;
        if face > 0 {
            s.face = face;
        }
        s
    }

    /// A model, limb by limb.
    #[allow(clippy::too_many_arguments)]
    pub fn model(&mut self, easel: &mut Easel, name: &str, m: &Model, clip: Option<&str>, t: f32, at: Transform, paint: Paint, shadow: bool) {
        let clip = clip.and_then(|c| m.clips.iter().find(|k| k.name == c));
        self.posed(easel, name, m, m.pose(clip, t), &|limb| clip?.picture(limb, t), at, paint, shadow);
    }
    /// Words that look at the eye, turned like this.
    pub fn words(&mut self, easel: &mut Easel, text: &str, at: Vec3, turn: Quat, tall: f32, color: Vec3) {
        let name = format!("words {text}");
        self.need(easel, &name, || shapes::words(text));
        easel.put_light(&name, Transform { translation: at, rotation: turn, scale: Vec3::splat(tall) }, Paint::Light(color));
    }
    #[allow(clippy::too_many_arguments)]
    fn posed(&mut self, easel: &mut Easel, name: &str, m: &Model, pose: Pose, pictures: &dyn Fn(&str) -> Option<u32>, at: Transform, paint: Paint, shadow: bool) {
        let mark = self.mark("m", name, m);
        let bones: Vec<Transform> = if shapes::is_skin(m) { pose.iter().map(|(_, turn, shift)| Transform::from_translation(*shift).with_rotation(*turn)).collect() } else { Vec::new() };
        for (limb, turn, shift) in pose {
            let picture = pictures(&limb);
            let shape = picture.map_or_else(|| format!("model {mark:x} {limb}"), |p| format!("model {mark:x} {limb} {p}"));
            self.need(easel, &shape, || picture.map_or_else(|| shapes::limb(m, &limb), |p| shapes::limb(&m.showing(&limb, p), &limb)));
            let at = at * Transform::from_translation(shift).with_rotation(turn);
            if shadow { easel.put(&shape, at, paint) } else { easel.put_light(&shape, at, paint) };
        }
        if !bones.is_empty() {
            let shape = format!("model {mark:x} skin");
            self.need(easel, &shape, || shapes::skin(m));
            easel.put_bent(&shape, at, bones, paint, shadow);
        }
    }

    /// A grid that is lit, piece by piece.
    fn walls(&mut self, stage: &Stage, id: Id, l: &Live, at: Transform, sight: &Sight, easel: &mut Easel) {
        /// So long pieces are made for in one frame, in seconds; the first few in any case.
        const PATIENCE: f32 = 0.007;
        let (Some(laid), Some(light)) = (&l.laid, &l.light) else { return };
        let cell = l.node.number("cell");
        let of = (l.node.text("tiles"), cell);
        let w = self.walls.entry(id).or_default();
        if w.kit.is_none() || w.of != of {
            self.fallen.extend(w.pieces.drain().filter_map(|p| p.1.1));
            w.kit = Some(Arc::new(Kit::of(&stage.project, stage.project.tiles_of(&of.0), l.natures.clone(), cell)));
            w.of = of;
        }
        let Some(kit) = w.kit.clone() else { return };
        let eye = l.spot.inward(sight.at) / cell;
        let middle = |p: At| (Vec3::from(p.map(f32::from)) + 0.5) * PIECE as f32;
        let far = match l.node.number("far") / (cell * l.spot.size.max_element().max(1e-3)) {
            f if f <= 0.0 => f32::INFINITY,
            f => f + PIECE as f32 * 0.5,
        };
        let near = |p: At| (middle(p) - eye).with_y(0.0).length();
        let mark = |p: At| l.marks.get(&p).copied().unwrap_or(0);
        let mut todo: Vec<At> = laid.pieces().filter(|p| near(*p) <= far && w.pieces.get(p).is_none_or(|m| m.0 != mark(*p))).collect();
        todo.sort_by(|a, b| middle(*a).distance_squared(eye).total_cmp(&middle(*b).distance_squared(eye)));
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
        let began = std::time::Instant::now();
        for some in todo.chunks(hands) {
            let made: Vec<_> = if some.len() == 1 { vec![kit.build(laid, light, some[0])] } else {
                std::thread::scope(|s| {
                    let all: Vec<_> = some.iter().map(|p| { let kit = &kit; s.spawn(move || kit.build(laid, light, *p)) }).collect();
                    all.into_iter().map(|t| t.join().unwrap_or_default()).collect()
                })
            };
            for (p, (sculpt, lamps)) in some.iter().zip(made) {
                w.made += 1;
                let name = (sculpt.faces_of_walls() > 0).then(|| format!("wall {id} {} {:?}", w.made, p));
                if let Some(name) = &name {
                    easel.shape(name, sculpt);
                }
                if let Some((_, Some(old), _)) = w.pieces.insert(*p, (mark(*p), name, lamps)) {
                    self.fallen.push(old);
                }
            }
            if began.elapsed().as_secs_f32() > PATIENCE {
                break;
            }
        }
        // What is far away is let go of, so that a large world does not fill the memory.
        w.pieces.retain(|p, m| {
            let keep = near(*p) <= far + PIECE as f32 * 2.0;
            if !keep {
                self.fallen.extend(m.1.take());
            }
            keep
        });
        let paint = tint(gos_core::value::light(l.node.vec("color")), 0.0);
        let flicker = |n: f32| 1.0 - 0.14 * (0.5 + 0.5 * ((self.clock * 9.0 + n).sin() * 0.6 + (self.clock * 23.0 + n * 1.7).sin() * 0.4));
        for (p, (_, name, lamps)) in &w.pieces {
            if let Some(name) = name.as_ref().filter(|_| near(*p) <= far) {
                easel.put(name, at, paint);
            }
            for (c, tile) in lamps.iter().filter(|_| near(*p) < LAMPS_NEAR + PIECE as f32) {
                let place = l.spot.point((Vec3::from(c.map(f32::from)) + 0.5) * cell);
                let Some((color, reach)) = kit.lamp(*tile).filter(|_| place.distance(sight.at) < LAMPS_NEAR) else { continue };
                /// How strong they are for each metre they reach.
                const POWER: f32 = 9.0;
                easel.lamp(place + Vec3::Y * 0.2 * cell, color, reach * POWER * flicker(c[0] as f32 * 1.3 + c[2] as f32), reach * 0.8);
            }
        }
    }

    fn grid(&mut self, stage: &Stage, id: Id, l: &Live, at: Transform, easel: &mut Easel) {
        let Some(laid) = &l.laid else { return };
        if self.grids.get(&id).is_none_or(|g| g.0 != l.look) {
            let set = stage.project.tiles_of(&l.node.text("tiles"));
            let cell = l.node.number("cell");
            // (A sprite that is drawn anew changes the tiles that show it.)
            let drawn: Vec<_> = set.tiles.iter().map(|t| stage.project.sprites.get(&t.sprite)).collect();
            let which = shapes::mark(&(&set, cell, drawn));
            let laid: BTreeMap<_, _> = laid.iter().collect();
            let laid = &laid;
            let atlas = shapes::Atlas::of(set, |s| stage.project.sprites.get(s));
            let mut names = Vec::new();
            for (chunk, cells) in shapes::chunks(laid) {
                // What stands beside it counts too: it hides sides.
                let edge: Vec<_> = cells.iter().filter(|c| c.0.iter().any(|v| matches!((*v as i32).rem_euclid(shapes::CHUNK), 0 | 15))).flat_map(|(at, _)| [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].map(|d: [i16; 3]| laid.get(&[at[0] + d[0], at[1] + d[1], at[2] + d[2]]).map(|c| c.0))).collect();
                let name = format!("grid {:x}", shapes::mark(&(which, &cells, edge)));
                self.need(easel, &name, || shapes::tiles(&cells, laid, set, cell, |m| stage.project.models.get(m), &atlas));
                names.push((name, Vec3::from(chunk.map(|c| c as f32))));
            }
            self.grids.insert(id, (l.look, names));
        }
        for (name, _) in &self.grids[&id].1 {
            self.used.insert(name.clone(), self.clock);
            easel.put(name, at, tint(light(l.node.vec("color")), 0.0));
        }
    }
}

/// How a model is painted that a node shows.
fn skin(n: &gos_core::scene::Node) -> Paint {
    let (color, glow) = (light(n.vec("color")), n.number("glow"));
    if n.on("airy") { Paint::Haze(color * (1.0 + glow)) } else { tint(color, glow) }
}

fn tint(color: Vec3, glow: f32) -> Paint {
    if color.min_element() > 0.995 && glow <= 0.0 { Paint::Own } else { Paint::Tint(color * (1.0 + glow)) }
}

/// What a solid without a model looks like.
fn solid(form: &str, stuff: &str, whole: Vec3) -> Sculpt {
    let mut s = Sculpt::new();
    s.of(shapes::surface(stuff));
    let at = Transform::IDENTITY;
    match form {
        "ball" => {
            let wide = whole.max_element();
            shapes::form(&mut s, Form::Ball, at, Vec3::splat(wide), 1.0, Vec3::ONE);
        }
        "can" => {
            let wide = whole.x.max(whole.z);
            shapes::form(&mut s, Form::Rod, at, whole.with_x(wide).with_z(wide), 1.0, Vec3::ONE);
        }
        "capsule" => {
            let r = whole.x.max(whole.z) * 0.5;
            s.add(Capsule3d::new(r, (whole.y - r * 2.0).max(0.01)).mesh().latitudes(16).longitudes(28).build(), at, Vec3::ONE);
        }
        "ramp" => shapes::form(&mut s, Form::Wedge, at, whole, 1.0, Vec3::ONE),
        _ => shapes::form(&mut s, Form::Block, at, whole, 1.0, Vec3::ONE),
    }
    s
}

fn facing(how: &str, turn: Quat, sight: &Sight) -> Quat {
    match how {
        "camera" => sight.turn,
        "upright" => Quat::from_rotation_y(sight.yaw()),
        _ => turn,
    }
}

/// One small thing of a `Sparks` node.
fn shed(sparks: &mut Sparks, look: &str, spot: &Spot, color: Vec3, scale: f32, speed: f32, spread: f32) {
    let v = Vec3::new;
    let side = |s: &mut Sparks| s.rng.range(-0.5, 0.5);
    let away = v(side(sparks), 0.0, side(sparks)) * spread;
    let (a, b, way) = (sparks.rng.unit(), sparks.rng.unit(), sparks.way());
    let up = spot.turn * Vec3::Y;
    let at = spot.point(away);
    let s = match look {
        "fire" => Spark { at, vel: (up * (1.2 + a * 1.4) + way * 0.3) * speed, color: v(2.6, 0.9 + a * 0.5, 0.2) * color, size: (0.16 + b * 0.2) * scale, grow: -0.7, life: 0.4 + b * 0.5, fall: -1.0, drag: 0.8, ..default() },
        "smoke" => Spark { at, vel: (up * (0.7 + a * 0.6) + way * 0.25) * speed, color: color * v(0.09, 0.09, 0.10), size: (0.2 + b * 0.25) * scale, grow: 2.2, life: 1.4 + b * 1.4, fall: -0.2, drag: 0.5, smoke: true, ..default() },
        "magic" => Spark { at: at + way * 0.3 * scale, vel: (up * (0.3 + a * 0.5) + way * 0.35) * speed, color: v(1.0, 1.3, 2.4) * color, size: (0.03 + b * 0.06) * scale, grow: -0.6, life: 0.9 + b * 1.2, fall: -0.3, drag: 0.8, ..default() },
        "dust" => Spark { at: at + up * a * spread * 0.5, vel: way * 0.12 * speed, color: v(0.5, 0.45, 0.35) * color, size: (0.012 + b * 0.02) * scale, life: 3.0 + b * 3.0, fall: 0.02, drag: 0.1, ..default() },
        "fountain" => Spark { at, vel: (up * (5.0 + a * 1.5) + way * 0.7) * speed, color: v(0.5, 0.9, 1.6) * color, size: (0.04 + b * 0.05) * scale, life: 1.1 + b * 0.4, fall: 9.0, tail: 0.04, ..default() },
        "rain" => Spark { at, vel: v(0.4, -16.0, 0.0) * speed.max(0.2), color: v(0.30, 0.36, 0.45) * color, size: 0.014 * scale, life: 1.1, tail: 0.035, drag: 0.0, ..default() },
        "snow" => Spark { at, vel: (v(0.3, -1.3 - a * 0.7, 0.2) + way * 0.3) * speed, color: v(0.8, 0.85, 0.95) * color, size: (0.03 + b * 0.03) * scale, life: 7.0, drag: 0.0, ..default() },
        "bubbles" => Spark { at, vel: (up * (0.6 + a * 0.6) + way * 0.15) * speed, color: v(0.35, 0.7, 0.9) * color, size: (0.05 + b * 0.09) * scale, grow: 0.3, life: 1.6 + b * 1.5, fall: -0.4, drag: 0.4, ..default() },
        _ => Spark { at, vel: (up * 2.0 + way * 2.4) * speed, color: v(2.4, 1.5, 0.5) * color, size: (0.03 + b * 0.04) * scale, life: 0.3 + b * 0.5, fall: 7.0, tail: 0.05, ..default() },
    };
    sparks.add(s);
}
