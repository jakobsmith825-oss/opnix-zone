//! A run in progress, as the screen needs it: where everything is now and was a moment ago.
//! The same type is fed by a local simulation or by frames from a multiplayer host.

use crate::save::Settings;
use bevy::math::{Quat, Vec3};
use oz_brick::{
    build::Build,
    control::Pad,
    designs::{Design, Style},
    level::Level,
    levels,
    sim::{Event, Pose, RATE, RopeView, Sim},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub time: f32,
    /// By machine, by body.
    pub bodies: Vec<Vec<Pose>>,
    pub props: Vec<Pose>,
    /// Props not known to be where they began.
    pub moved: Vec<bool>,
    pub movers: Vec<Pose>,
    pub ropes: Vec<Vec<RopeView>>,
    /// By machine, by part: what its device was told or says.
    pub inputs: Vec<Vec<f32>>,
    pub pressed: Vec<bool>,
    pub finished: Vec<Option<f32>>,
    pub fell: Vec<bool>,
    /// The receiver.
    pub focus: Vec<Vec3>,
    pub speed: Vec<f32>,
    pub charge: Vec<f32>,
}

impl Snap {
    pub fn of(s: &Sim) -> Self {
        let n = 0..s.machines.len();
        Self {
            time: s.time,
            bodies: n.clone().map(|m| s.body_poses(m).collect()).collect(),
            props: s.prop_poses().collect(),
            moved: (0..s.prop_poses().count()).map(|i| s.prop_moved(i)).collect(),
            movers: s.mover_poses().collect(),
            ropes: n.clone().map(|m| s.rope_views(m).collect()).collect(),
            inputs: s.machines.iter().map(|m| m.states.iter().map(|d| if d.output != 0.0 { d.output } else { d.input }).collect()).collect(),
            pressed: s.pressed.clone(),
            finished: s.machines.iter().map(|m| m.finished).collect(),
            fell: s.machines.iter().map(|m| m.fell).collect(),
            focus: n.clone().map(|m| s.receiver_at(m).unwrap_or(s.level.start)).collect(),
            speed: n.map(|m| s.velocity(m).length()).collect(),
            charge: s.machines.iter().map(|m| m.charge).collect(),
        }
    }
}

/// A snap squeezed for the network: a sixty-fourth of a stud is close enough to look right.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub time: f32,
    bodies: Vec<Vec<[i16; 7]>>,
    /// Only those that something has touched.
    props: Vec<(u16, [i16; 7])>,
    movers: Vec<[i16; 7]>,
    ropes: Vec<Vec<([i16; 6], u16, bool)>>,
    inputs: Vec<Vec<i8>>,
    pressed: Vec<bool>,
    finished: Vec<Option<f32>>,
    fell: Vec<bool>,
    focus: Vec<[i16; 3]>,
    speed: Vec<u8>,
    charge: Vec<u8>,
    pub events: Vec<Noise>,
}

/// An event worth hearing, for the network.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Noise {
    pub kind: u8,
    pub at: [i16; 3],
    pub force: u8,
}

fn point(v: Vec3) -> [i16; 3] {
    v.to_array().map(|c| (c * 64.0).round() as i16)
}
fn unpoint(v: [i16; 3]) -> Vec3 {
    Vec3::from_array(v.map(|c| c as f32 / 64.0))
}
fn pose(p: &Pose) -> [i16; 7] {
    let (a, q) = (point(p.at), p.rot.to_array().map(|c| (c * 32767.0) as i16));
    [a[0], a[1], a[2], q[0], q[1], q[2], q[3]]
}
fn unpose(v: &[i16; 7]) -> Pose {
    let q = Quat::from_xyzw(v[3] as f32, v[4] as f32, v[5] as f32, v[6] as f32);
    Pose { at: unpoint([v[0], v[1], v[2]]), rot: if q.length_squared() > 0.0 { q.normalize() } else { Quat::IDENTITY } }
}

impl Frame {
    pub fn of(s: &Snap, events: &[Event]) -> Self {
        Self {
            time: s.time,
            bodies: s.bodies.iter().map(|m| m.iter().map(pose).collect()).collect(),
            props: s.props.iter().enumerate().filter(|(i, _)| s.moved.get(*i) != Some(&false)).map(|(i, p)| (i as u16, pose(p))).collect(),
            movers: s.movers.iter().map(pose).collect(),
            ropes: s.ropes.iter().map(|m| m.iter().map(|r| { let (a, b) = (point(r.a), point(r.b)); ([a[0], a[1], a[2], b[0], b[1], b[2]], (r.length * 64.0).clamp(0.0, 65535.0) as u16, r.bungee) }).collect()).collect(),
            inputs: s.inputs.iter().map(|m| m.iter().map(|v| (v * 100.0) as i8).collect()).collect(),
            pressed: s.pressed.clone(),
            finished: s.finished.clone(),
            fell: s.fell.clone(),
            focus: s.focus.iter().map(|f| point(*f)).collect(),
            speed: s.speed.iter().map(|v| (v * 4.0) as u8).collect(),
            charge: s.charge.iter().map(|v| (v * 100.0) as u8).collect(),
            events: events.iter().filter_map(noise).take(12).collect(),
        }
    }

    /// `was` tells where the things are that this frame does not mention.
    pub fn snap(&self, was: &Snap) -> Snap {
        let (mut props, mut moved) = (was.props.clone(), was.moved.clone());
        for (i, p) in &self.props {
            if let Some(at) = props.get_mut(*i as usize) { *at = unpose(p) }
            if let Some(m) = moved.get_mut(*i as usize) { *m = true }
        }
        Snap {
            time: self.time,
            bodies: self.bodies.iter().map(|m| m.iter().map(unpose).collect()).collect(),
            props,
            moved,
            movers: self.movers.iter().map(unpose).collect(),
            ropes: self.ropes.iter().map(|m| m.iter().map(|(p, l, bungee)| RopeView { a: unpoint([p[0], p[1], p[2]]), b: unpoint([p[3], p[4], p[5]]), length: *l as f32 / 64.0, bungee: *bungee }).collect()).collect(),
            inputs: self.inputs.iter().map(|m| m.iter().map(|v| *v as f32 / 100.0).collect()).collect(),
            pressed: self.pressed.clone(),
            finished: self.finished.clone(),
            fell: self.fell.clone(),
            focus: self.focus.iter().map(|f| unpoint(*f)).collect(),
            speed: self.speed.iter().map(|v| *v as f32 / 4.0).collect(),
            charge: self.charge.iter().map(|v| *v as f32 / 100.0).collect(),
        }
    }
}

fn noise(e: &Event) -> Option<Noise> {
    let (kind, at, force) = match e {
        Event::Hit { at, force, .. } if *force > 3.0 => (0, *at, *force),
        Event::Splash { at } => (1, *at, 1.0),
        Event::Grapple { at, .. } => (2, *at, 1.0),
        Event::Rocket { at } => (3, *at, 1.0),
        Event::Kick { at } => (4, *at, 1.0),
        Event::Button { down, .. } => (5, Vec3::ZERO, *down as u8 as f32),
        _ => return None,
    };
    Some(Noise { kind, at: point(at), force: force.min(255.0) as u8 })
}

impl Noise {
    pub fn event(self) -> Event {
        let at = unpoint(self.at);
        match self.kind {
            0 => Event::Hit { at, force: self.force as f32, ground: None },
            1 => Event::Splash { at },
            2 => Event::Grapple { at, hit: true },
            3 => Event::Rocket { at },
            4 => Event::Kick { at },
            _ => Event::Button { index: 0, down: self.force > 0 },
        }
    }
}

/// A best run to race against.
#[derive(Clone)]
pub struct Trace {
    pub build: Build,
    pub body_of: Vec<Vec<usize>>,
    pub time: f32,
    /// One entry every `EVERY` ticks.
    pub poses: Vec<Vec<Pose>>,
}

pub const EVERY: usize = 4;

impl Trace {
    /// Where one of its bodies was at this time.
    pub fn body(&self, i: usize, time: f32) -> Option<Pose> {
        let k = (time * RATE / EVERY as f32).max(0.0);
        let at = (k as usize).min(self.poses.len().checked_sub(1)?);
        let (a, b) = (self.poses[at].get(i)?, self.poses[(at + 1).min(self.poses.len() - 1)].get(i)?);
        Some(lerp(*a, *b, k.fract()))
    }
}

pub struct Play {
    /// Changes when the scene has to be built again.
    pub id: u64,
    pub level: usize,
    pub course: Arc<Level>,
    /// Which set to stand it in; differs for every version of a level of the player's own.
    pub stage: usize,
    pub builds: Vec<Build>,
    pub body_of: Vec<Vec<Vec<usize>>>,
    pub me: usize,
    pub before: Snap,
    pub now: Snap,
    /// 0 = `before`, 1 = `now`.
    pub mix: f32,
    pub sim: Option<Sim>,
    left_over: f32,
    /// Someone from the prover's table at the wheel.
    pub pilot: Option<(Design, Style)>,
    pub events: Vec<Event>,
    pub paused: bool,
    /// Dev mode: advance this many ticks while paused.
    pub nudge: usize,
    pub trace: Vec<Vec<Pose>>,
    ticks: usize,
    /// Seconds since it was over.
    pub over: f32,
    /// How long the last tick took to work out, in milliseconds.
    pub cost: f32,
}

impl Play {
    pub fn new(id: u64, level: usize, builds: Vec<(Build, f32)>, me: usize, bump: bool) -> Self {
        Self::on(id, level, level, Arc::new(levels::number(level).clone()), builds, me, bump)
    }

    pub fn on(id: u64, level: usize, stage: usize, course: Arc<Level>, builds: Vec<(Build, f32)>, me: usize, bump: bool) -> Self {
        let mut sim = Sim::new((*course).clone());
        sim.set_bump(bump);
        crate::scenery::around(&course, stage as u32).solidify(&mut sim);
        for (b, lane) in &builds {
            sim.add_machine(b.clone(), *lane);
        }
        let now = Snap::of(&sim);
        Self {
            id, level, course, stage, body_of: sim.machines.iter().map(|m| m.body_of.clone()).collect(), builds: builds.into_iter().map(|b| b.0).collect(), me, before: now.clone(), now, mix: 1.0, sim: Some(sim), left_over: 0.0,
            pilot: None, events: Vec::new(), paused: false, nudge: 0, trace: Vec::new(), ticks: 0, over: 0.0, cost: 0.0,
        }
    }

    /// Someone else simulates; we only watch and send our controller.
    pub fn remote(id: u64, level: usize, builds: Vec<Build>, me: usize) -> Self {
        let mut p = Self::new(id, level, builds.into_iter().map(|b| (b, 0.0)).collect(), me, false);
        p.sim = None;
        p
    }

    pub fn remote_on(id: u64, level: usize, stage: usize, course: Arc<Level>, builds: Vec<Build>, me: usize) -> Self {
        let mut p = Self::on(id, level, stage, course, builds.into_iter().map(|b| (b, 0.0)).collect(), me, false);
        p.sim = None;
        p
    }

    pub fn is_remote(&self) -> bool {
        self.sim.is_none()
    }

    /// Moves time on. Events since last time are in `events`.
    pub fn advance(&mut self, dt: f32, pad: Pad) {
        let Some(sim) = &mut self.sim else { return };
        if self.over > 0.0 || self.now.fell.get(self.me) == Some(&true) || self.now.finished.get(self.me).is_some_and(Option::is_some) {
            self.over += dt;
        }
        let steps = if self.paused { std::mem::take(&mut self.nudge) } else {
            self.left_over = (self.left_over + dt).min(0.1);
            let n = (self.left_over * RATE) as usize;
            self.left_over -= n as f32 / RATE;
            n
        };
        for _ in 0..steps {
            let begun = std::time::Instant::now();
            if let Some(m) = sim.machines.get(self.me) {
                // The mat holds it for a moment, so autopilots do not start mid-air.
                let auto = self.pilot.as_ref().filter(|_| m.build.receiver().is_some()).map(|(d, s)| if self.ticks < 20 { Pad::default() } else { d.pad(*s, sim, self.me) });
                sim.machines[self.me].pad = auto.unwrap_or(pad);
            }
            sim.step();
            self.events.append(&mut sim.events);
            self.before = std::mem::replace(&mut self.now, Snap::of(sim));
            if self.ticks.is_multiple_of(EVERY) && self.trace.len() < 60 * 60 * 5 / EVERY {
                self.trace.push(self.now.bodies.get(self.me).cloned().unwrap_or_default());
            }
            self.ticks += 1;
            self.cost = self.cost * 0.95 + begun.elapsed().as_secs_f32() * 1000.0 * 0.05;
        }
        self.mix = if self.paused { 1.0 } else { self.left_over * RATE };
    }

    /// A frame from the host.
    pub fn receive(&mut self, frame: &Frame) {
        if frame.time < self.now.time {
            return;
        }
        // Start from what is on screen, so a late frame never jumps back.
        self.before = self.blend();
        self.now = frame.snap(&self.before);
        self.mix = 0.0;
        self.events.extend(frame.events.iter().map(|n| n.event()));
    }

    pub fn glide(&mut self, dt: f32) {
        self.mix = (self.mix + dt * crate::net::FRAMES).min(1.0);
    }

    pub fn blend(&self) -> Snap {
        let mut s = self.now.clone();
        let mix = |a: &[Pose], b: &mut [Pose]| for (a, b) in a.iter().zip(b) { *b = lerp(*a, *b, self.mix) };
        for (a, b) in self.before.bodies.iter().zip(&mut s.bodies) { mix(a, b) }
        mix(&self.before.props, &mut s.props);
        mix(&self.before.movers, &mut s.movers);
        s.time = self.before.time + (self.now.time - self.before.time) * self.mix;
        s
    }

    pub fn body(&self, machine: usize, body: usize) -> Pose {
        pick(self.before.bodies.get(machine), self.now.bodies.get(machine), body, self.mix)
    }

    pub fn prop(&self, i: usize) -> Pose {
        pick(Some(&self.before.props), Some(&self.now.props), i, self.mix)
    }

    pub fn mover(&self, i: usize) -> Pose {
        pick(Some(&self.before.movers), Some(&self.now.movers), i, self.mix)
    }

    pub fn focus(&self, machine: usize) -> Vec3 {
        let start = self.course.start;
        let (a, b) = (self.before.focus.get(machine).copied().unwrap_or(start), self.now.focus.get(machine).copied().unwrap_or(start));
        a.lerp(b, self.mix)
    }

    pub fn trace(&self, time: f32) -> Trace {
        Trace { build: self.builds[self.me].clone(), body_of: self.body_of[self.me].clone(), time, poses: self.trace.clone() }
    }
}

pub fn lerp(a: Pose, b: Pose, t: f32) -> Pose {
    Pose { at: a.at.lerp(b.at, t), rot: a.rot.slerp(b.rot, t) }
}

fn pick(a: Option<&Vec<Pose>>, b: Option<&Vec<Pose>>, i: usize, t: f32) -> Pose {
    match (a.and_then(|a| a.get(i)), b.and_then(|b| b.get(i))) {
        (Some(a), Some(b)) => lerp(*a, *b, t),
        (_, Some(b)) => *b,
        _ => Pose { at: Vec3::new(0.0, -500.0, 0.0), rot: Quat::IDENTITY },
    }
}

/// Ready to go on the mat? Says why not.
pub fn may_start(build: &Build, level: &Level) -> Result<(), String> {
    if let Some(p) = build.problems().into_iter().find(|p| p.serious && !p.text.contains("no button")) {
        return Err(p.text);
    }
    let room = level.room;
    let (lo, hi) = build.bounds().unwrap_or_default();
    let size = (hi - lo).as_vec3() + 1.0;
    for (axis, name) in ["long", "tall", "wide"].iter().enumerate() {
        if size[axis] > room[axis] {
            return Err(format!("Too {name} for the starting mat: {} studs, at most {}.", size[axis], room[axis]));
        }
    }
    Ok(())
}

pub fn speed_of(s: &Settings) -> f32 {
    s.game_speed.clamp(0.3, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_carry_a_run_faithfully() {
        let (level, design, style) = &oz_brick::proven::all()[0];
        let mut p = Play::new(1, *level as usize, vec![(design.build(*level), 0.0)], 0, false);
        p.pilot = Some((design.clone(), *style));
        for _ in 0..60 {
            p.advance(1.0 / 60.0, Pad::default());
        }
        let f = Frame::of(&p.now, &[]);
        let s = f.snap(&p.now);
        for (a, b) in p.now.bodies[0].iter().zip(&s.bodies[0]) {
            assert!(a.at.distance(b.at) < 0.02 && a.rot.angle_between(b.rot) < 0.01);
        }
        let mut r = Play::remote(2, *level as usize, p.builds.clone(), 0);
        r.receive(&f);
        for _ in 0..30 { r.glide(1.0 / 60.0) }
        assert!(r.focus(0).distance(p.now.focus[0]) < 0.05);
    }

    #[test]
    fn autopilot_wins_and_leaves_a_trace() {
        let (level, design, style) = oz_brick::proven::all().remove(0);
        let mut p = Play::new(1, level as usize, vec![(design.build(level), 0.0)], 0, false);
        p.pilot = Some((design, style));
        for _ in 0..60 * 40 {
            p.advance(1.0 / 60.0, Pad::default());
            if p.now.finished[0].is_some() { break }
        }
        assert!(p.now.finished[0].is_some());
        assert!(p.trace.len() > 10);
    }
}
