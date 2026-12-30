//! What goes between the host and guests: a guest's hands one way, and the other way a report of
//! everything that is no longer as the scene was made. A guest opens the same scene, so what never
//! moved is never sent.
//!
//! What moves is shown a moment late and smoothly in between. A guest's own walker is not: it
//! goes at once, by the same rules as on the host, and is put right gently when the host saw it
//! end up elsewhere.

use crate::{
    kinds::Kind,
    scene::{Id, Node, Place, spin},
    stage::{Cue, Hands, Person, Show, Stage},
    value::{Cell, Value},
};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::{collections::{HashSet, VecDeque}, sync::Arc};

/// What a guest sends: the step they are at, and what the hands of everyone at their machine do.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sent {
    /// Counts up with every step.
    pub step: u32,
    /// One for each controller there.
    pub hands: Vec<Hands>,
}

/// One node that is not as it was made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    id: Id,
    parent: Id,
    /// The scene it is from, by its number in the project, and its number there.
    from: (u16, Id),
    owner: Option<u8>,
    at: Vec3,
    /// Hundredths of a degree would be overkill: 1/90.
    turn: [i16; 3],
    size: Option<Vec3>,
    hidden: bool,
    /// For those that walk or fall: how fast, and whether it stands.
    speed: Option<(Vec3, bool)>,
    clock: f32,
    shown: Option<String>,
    /// Properties that are different, by their number.
    props: Vec<(u8, Value)>,
}

/// Everything a guest needs to show the same as the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Counts the scenes there have been: a new one is opened first.
    pub act: u32,
    /// Which scene.
    pub scene: String,
    /// What is different.
    shots: Vec<Shot>,
    /// Nodes of the scene that are gone.
    gone: Vec<Id>,
    /// Who plays.
    people: Vec<Person>,
    /// The last step the host had from each guest: their seat and the step.
    pub steps: Vec<(u8, u32)>,
    /// How fast time goes.
    pace: f32,
}

/// A turn of so many degrees, small.
fn small(turn: Vec3) -> [i16; 3] {
    turn.to_array().map(|d| (((d + 180.0).rem_euclid(360.0) - 180.0) * 90.0).round() as i16)
}
fn large(turn: [i16; 3]) -> Vec3 {
    Vec3::from(turn.map(|d| d as f32 / 90.0))
}

/// What the host tells everybody.
pub fn report(stage: &Stage, act: u32, steps: Vec<(u8, u32)>) -> Report {
    let names: Vec<&String> = stage.project.scenes.keys().collect();
    let mut shots = Vec::new();
    for (id, l) in &stage.lives {
        let Some(base) = stage.project.made(&l.from.0, l.from.1) else { continue };
        let n = &l.node;
        let mut props: Vec<(u8, Value)> = Vec::new();
        if n.props != base.props {
            props = n.kind.props().enumerate().filter(|(_, p)| p.name != "cells" && n.props.get(p.name) != base.props.get(p.name)).map(|(i, p)| (i as u8, n.get(p.name))).collect();
        }
        let same = n.place == base.place && props.is_empty() && n.hidden == base.hidden && l.shown.is_none();
        // (One that somebody plays is told of, for that is not as it was made.)
        if *id < stage.built && same && l.owner.is_none() {
            continue;
        }
        let Some(from) = names.iter().position(|s| **s == *l.from.0) else { continue };
        shots.push(Shot {
            id: *id, parent: n.parent, from: (from as u16, l.from.1), owner: l.owner, at: n.place.at, turn: small(n.place.turn), size: (n.place.size != base.place.size).then_some(n.place.size), hidden: n.hidden,
            speed: matches!(n.kind, Kind::Walker | Kind::Body).then_some((l.velocity, l.walk.grounded)), clock: l.clock, shown: l.shown.clone(), props,
        });
    }
    let gone = (1..stage.built).filter(|id| !stage.lives.contains_key(id)).collect();
    Report { act, scene: stage.scene.clone(), shots, gone, people: stage.people.clone(), steps, pace: stage.pace }
}

/// The grids as they have become, for somebody who comes later.
pub fn laid(stage: &Stage) -> Vec<Cue> {
    let mut out = Vec::new();
    for (id, l) in stage.lives.iter().filter(|(_, l)| l.look > 0) {
        let Some(laid) = &l.laid else { continue };
        let made = l.node.get("cells");
        let mut cells: Vec<(Cell, bool)> = laid.iter().map(|(at, (tile, turn))| (Cell { at: *at, tile: *tile, turn: *turn }, true)).collect();
        cells.extend(made.cells().iter().filter(|c| !laid.contains_key(&c.at)).map(|c| (*c, false)));
        out.push(Cue { only: None, what: Show::Lay(*id, cells) });
    }
    out
}

/// How far behind the host a guest shows what others do, in seconds.
const BEHIND: f64 = 0.14;
/// What goes further than this between two reports has been put there; it is not shown flying.
const JUMP: f32 = 5.0;

/// A guest's side: shows what the host reports.
#[derive(Default)]
pub struct Mirror {
    reports: VecDeque<(f64, Report)>,
    applied: bool,
    /// The scene now shown, counted as the host does.
    pub act: u32,
    /// Where my own walker was at each step, and how fast.
    trail: VecDeque<(u32, Vec3, Vec3)>,
    /// How far it is still to be put right.
    off: Vec3,
}

impl Mirror {
    /// The host's news, and when that was by its clock.
    pub fn hear(&mut self, stage: &mut Stage, seat: u8, when: f64, news: Report) {
        if self.reports.back().is_some_and(|(t, _)| *t >= when) {
            return;
        }
        if news.act != self.act {
            self.act = news.act;
            self.reports.clear();
            self.trail.clear();
            stage.mirror = true;
            stage.open(&news.scene);
            self.applied = false;
        }
        // My own walker: where was I, by my reckoning, at the step the host has seen?
        if let Some((_, step)) = news.steps.iter().find(|s| s.0 == seat)
            && let Some(me) = news.people.iter().find(|p| p.id == seat).map(|p| p.node)
            && let Some((at, (speed, _))) = news.shots.iter().find(|s| s.id == me).and_then(|s| Some((s.at, s.speed?)))
            && let Some((_, was, fast)) = self.trail.iter().find(|t| t.0 == *step).copied()
        {
            self.trail.retain(|t| t.0 > *step);
            let off = at - was;
            let kick = speed - fast;
            if let Some(l) = stage.lives.get_mut(&me) {
                // Thrown by something only the host knows of.
                if kick.length() > 2.5 {
                    l.velocity += kick;
                    self.trail.iter_mut().for_each(|t| t.2 += kick);
                }
            }
            if off.length() > 3.0 {
                let now = stage.lives.get(&me).map(|l| l.node.place);
                if let Some(p) = now {
                    stage.place(me, Place { at: p.at + off, ..p });
                    self.trail.iter_mut().for_each(|t| t.1 += off);
                    self.off = Vec3::ZERO;
                }
            } else {
                self.off = off;
            }
        }
        self.reports.push_back((when, news));
        if self.reports.len() > 60 {
            self.reports.pop_front();
        }
    }

    /// Shows the world as it was a moment ago by the host's clock. Then the stage may step.
    pub fn show(&mut self, stage: &mut Stage, seat: u8, now: f64) {
        let at = now - BEHIND;
        while self.reports.get(1).is_some_and(|(t, _)| *t <= at) {
            self.reports.pop_front();
            self.applied = false;
        }
        let Some((t0, report)) = self.reports.front() else { return };
        if !self.applied && (*t0 <= at || stage.people.is_empty()) {
            self.applied = true;
            take(stage, report);
        }
        let next = self.reports.get(1);
        let k = next.map_or(0.0, |(t1, _)| ((at - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0)) as f32;
        let mine = report.people.iter().find(|p| p.id == seat).map_or(0, |p| p.node);
        for s in report.shots.iter().filter(|s| s.id != mine) {
            // (Both lists are in the order of the numbers.)
            let to = next.and_then(|(_, n)| n.shots.binary_search_by_key(&s.id, |s| s.id).ok().map(|i| &n.shots[i])).filter(|to| to.at.distance(s.at) < JUMP);
            let Some(l) = stage.lives.get(&s.id) else { continue };
            let mut place = l.node.place;
            place.at = to.map_or(s.at, |to| s.at.lerp(to.at, k));
            place.turn = match to.filter(|to| to.turn != s.turn) {
                Some(to) => crate::scene::degrees(spin(large(s.turn)).slerp(spin(large(to.turn)), k)),
                None => large(s.turn),
            };
            stage.place(s.id, place);
        }
    }

    /// After a step of my own walker: where it is now is remembered, and put right a little.
    pub fn stepped(&mut self, stage: &mut Stage, seat: u8, step: u32) {
        let me = stage.person(seat).map_or(0, |p| p.node);
        let Some(l) = stage.lives.get(&me) else { return };
        let (mut place, velocity) = (l.node.place, l.velocity);
        if self.off.length() > 0.01 {
            let some = self.off * 0.12;
            self.off -= some;
            place.at += some;
            stage.place(me, place);
            self.trail.iter_mut().for_each(|t| t.1 += some);
        }
        self.trail.push_back((step, place.at, velocity));
        if self.trail.len() > 240 {
            self.trail.pop_front();
        }
    }
}

/// Makes a stage hold what a report says: who is there and what they are, but not yet where.
fn take(stage: &mut Stage, report: &Report) {
    let names: Vec<String> = stage.project.scenes.keys().cloned().collect();
    let there: HashSet<Id> = report.shots.iter().map(|s| s.id).collect();
    let gone: HashSet<Id> = report.gone.iter().copied().collect();
    let built = stage.built;
    let over: Vec<Id> = stage.lives.keys().copied().filter(|id| gone.contains(id) || *id >= built && !there.contains(id)).collect();
    over.into_iter().for_each(|id| stage.remove(id));
    // What my own hands do I know better than the host, who hears of it later.
    let me = stage.me;
    let own = stage.person(me).map(|p| (p.hands, p.before));
    stage.people = report.people.clone();
    if let (Some((hands, before)), Some(p)) = (own, stage.person_mut(me)) {
        (p.hands, p.before) = (hands, before);
    }
    stage.pace = if report.pace.is_finite() { report.pace } else { 1.0 };
    // What is not told of any more is as it was made.
    let usual: Vec<Id> = stage.lives.keys().copied().filter(|id| !there.contains(id)).collect();
    for id in usual {
        let base = stage.lives.get(&id).and_then(|l| stage.project.made(&l.from.0, l.from.1).map(Cow::into_owned));
        let Some(base) = base else { continue };
        if stage.lives[&id].node.props != base.props || stage.lives[&id].node.place != base.place || stage.lives[&id].node.hidden != base.hidden {
            set_all(stage, id, &base, &[]);
            stage.place(id, base.place);
            if let Some(l) = stage.lives.get_mut(&id) {
                l.node.hidden = base.hidden;
            }
        }
        if let Some(l) = stage.lives.get_mut(&id) {
            l.owner = None;
        }
    }
    for s in &report.shots {
        let Some(name) = names.get(s.from.0 as usize) else { continue };
        let Some(base) = stage.project.made(name, s.from.1).map(Cow::into_owned) else { continue };
        if !stage.lives.contains_key(&s.id) {
            let mut node = base.clone();
            node.place = Place { at: s.at, turn: large(s.turn), size: s.size.unwrap_or(base.place.size) };
            let from: Arc<str> = name.as_str().into();
            stage.plant_as(s.id, node, s.parent, (from, s.from.1), s.owner);
        }
        set_all(stage, s.id, &base, &s.props);
        let mine = stage.me;
        let Some(l) = stage.lives.get_mut(&s.id) else { continue };
        l.node.hidden = s.hidden;
        l.owner = s.owner;
        if let Some((speed, grounded)) = s.speed.filter(|_| s.owner != Some(mine)) {
            (l.velocity, l.walk.grounded) = (speed, grounded);
            l.walk.airborne = if grounded { 0.0 } else { 1.0 };
        }
        if (l.clock - s.clock).abs() > 0.3 {
            l.clock = s.clock;
        }
        l.shown.clone_from(&s.shown);
        // (Not put in directly: what is solid about it has to be made anew.)
        let place = Place { size: s.size.unwrap_or(base.place.size), ..l.node.place };
        stage.place(s.id, place);
    }
}

/// All properties: as made, but for these.
fn set_all(stage: &mut Stage, id: Id, base: &Node, but: &[(u8, Value)]) {
    let kind = base.kind;
    for (i, p) in kind.props().enumerate().filter(|(_, p)| p.name != "cells") {
        let to = but.iter().find(|(n, _)| *n as usize == i).map_or_else(|| base.get(p.name), |b| b.1.clone());
        if stage.lives.get(&id).is_some_and(|l| l.node.get(p.name) != to) {
            stage.set(id, p.name, to);
        }
    }
}
