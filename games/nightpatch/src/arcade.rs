//! STATIC, the game in the arcade cabinet: you are a signal in a wire. Fly, shoot the noise,
//! catch the notes. The best score stays on the machine for everybody to see.

use crate::{
    hands::Me,
    ink::{Canvas, Side, hash, hex},
    menu::Menu,
    session::Session,
    show::wheel,
    sound::{Fx, Sound},
    studio::{Id, Op},
};
use bevy::prelude::*;

/// The picture is this wide for the game; it is drawn at whatever size the screen has.
const WIDE: f32 = 160.0;
const HIGH: f32 = 128.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Noise(f32),
    Note,
    Shot,
    Bit(Vec3),
}

#[derive(Clone, Copy, Debug)]
struct Mote {
    what: What,
    at: Vec2,
    go: Vec2,
    life: f32,
}

#[derive(Resource)]
pub struct Arcade {
    /// The cabinet somebody here is playing at.
    pub id: Option<Id>,
    ship: Vec2,
    motes: Vec<Mote>,
    t: f32,
    next: f32,
    cool: f32,
    safe: f32,
    lives: u8,
    pub score: u32,
    over: f32,
    count: i32,
}

impl Default for Arcade {
    fn default() -> Self {
        Self { id: None, ship: Vec2::new(28.0, 64.0), motes: vec![], t: 0.0, next: 0.5, cool: 0.0, safe: 1.5, lives: 3, score: 0, over: 0.0, count: 0 }
    }
}

/// What happened, for the loudspeaker.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Heard {
    Shot,
    Hit,
    Note,
    Crash,
}

impl Arcade {
    pub fn sit(&mut self, id: Id) {
        *self = Self { id: Some(id), ..Self::default() };
    }

    fn step(&mut self, dt: f32, go: Vec2, fire: bool) -> Vec<Heard> {
        let mut heard = Vec::new();
        self.t += dt;
        for m in &mut self.motes {
            m.at += m.go * dt;
            m.life -= dt;
        }
        self.motes.retain(|m| m.life > 0.0 && m.at.x > -14.0 && m.at.x < WIDE + 24.0);
        if self.lives == 0 {
            self.over += dt;
            return heard;
        }
        let hard = 1.0 + self.t / 40.0;
        self.ship = (self.ship + go * 88.0 * dt).clamp(Vec2::new(8.0, 14.0), Vec2::new(WIDE * 0.7, HIGH - 8.0));
        self.cool -= dt;
        self.safe -= dt;
        if fire && self.cool <= 0.0 {
            self.cool = 0.17;
            self.motes.push(Mote { what: What::Shot, at: self.ship + Vec2::X * 9.0, go: Vec2::X * 190.0, life: 1.0 });
            heard.push(Heard::Shot);
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.count += 1;
            let r = |k| hash(self.count, k);
            self.next = (0.62 / hard).max(0.16) * (0.6 + 0.8 * r(1));
            let at = Vec2::new(WIDE + 12.0, 16.0 + (HIGH - 28.0) * r(2));
            if r(3) < 0.22 {
                self.motes.push(Mote { what: What::Note, at, go: Vec2::new(-46.0, 0.0), life: 9.0 });
            } else {
                self.motes.push(Mote { what: What::Noise(4.0 + 5.0 * r(4)), at, go: Vec2::new(-(38.0 + 40.0 * r(5)) * hard, (r(6) - 0.5) * 22.0), life: 9.0 });
            }
        }
        let shots: Vec<Vec2> = self.motes.iter().filter(|m| m.what == What::Shot).map(|m| m.at).collect();
        let mut used = Vec::new();
        let mut bits = Vec::new();
        for m in &mut self.motes {
            match m.what {
                What::Noise(r) => {
                    if (m.at.y < 14.0 && m.go.y < 0.0) || (m.at.y > HIGH - 8.0 && m.go.y > 0.0) {
                        m.go.y = -m.go.y;
                    }
                    if let Some(n) = shots.iter().position(|s| s.distance(m.at) < r + 3.5) {
                        used.push(shots[n]);
                        m.life = 0.0;
                        self.score += 10;
                        heard.push(Heard::Hit);
                        bits.push((m.at, hex(0xff5fc0)));
                    } else if self.safe <= 0.0 && m.at.distance(self.ship) < r + 3.5 {
                        m.life = 0.0;
                        self.safe = 1.8;
                        self.lives -= 1;
                        heard.push(Heard::Crash);
                        bits.push((self.ship, hex(0xffe04a)));
                        if self.lives == 0 {
                            break;
                        }
                    }
                }
                What::Note if m.at.distance(self.ship) < 10.0 => {
                    m.life = 0.0;
                    self.score += 50;
                    heard.push(Heard::Note);
                    bits.push((m.at, hex(0x3dffb0)));
                }
                _ => {}
            }
        }
        self.motes.retain(|m| m.life > 0.0 && !(m.what == What::Shot && used.contains(&m.at)));
        for (at, tone) in bits {
            self.motes.extend((0..14).map(|k| Mote { what: What::Bit(tone), at, go: Vec2::from_angle(k as f32 * 0.45) * (20.0 + 50.0 * hash(k, self.count)), life: 0.5 }));
        }
        heard
    }

    pub fn draw(&self, c: &mut Canvas) {
        let k = c.w as f32 / WIDE;
        let v = |p: Vec2| p * k;
        space(c, self.t);
        for m in &self.motes {
            match m.what {
                What::Noise(r) => {
                    for q in 0..9 {
                        let o = Vec2::new(hash(q, (self.t * 18.0) as i32) - 0.5, hash(q + 9, (self.t * 18.0) as i32) - 0.5) * r * 2.0;
                        c.slab(v(m.at + o), Vec2::splat(r * 0.62 * k), 0.0, wheel(0.85 + 0.12 * hash(q, 5)) * (0.4 + 0.6 * hash(q, 2)), 1.0);
                    }
                }
                What::Note => {
                    let g = hex(0x3dffb0);
                    c.disc(v(m.at + Vec2::new(-2.0, 3.0)), 3.2 * k, g, 1.0);
                    c.line(v(m.at + Vec2::new(0.8, 3.0)), v(m.at + Vec2::new(0.8, -6.0)), 1.4 * k, g, 1.0);
                    c.line(v(m.at + Vec2::new(0.8, -6.0)), v(m.at + Vec2::new(4.6, -3.4)), 1.4 * k, g, 1.0);
                }
                What::Shot => c.line(v(m.at), v(m.at - Vec2::X * 6.0), 1.6 * k, hex(0x9df7ff), 1.0),
                What::Bit(tone) => c.disc(v(m.at), 1.1 * k, tone * m.life * 2.0, 1.0),
            }
        }
        if self.lives > 0 && (self.safe <= 0.0 || (self.t * 12.0) as i32 % 2 == 0) {
            let s = self.ship;
            let line: Vec<Vec2> = [(-14.0, 0.0), (-10.0, 0.0), (-7.0, -5.0), (-2.0, 6.0), (2.0, -4.0), (5.0, 0.0), (9.0, 0.0)].map(|(x, y): (f32, f32)| v(s + Vec2::new(x, y * (1.0 + 0.25 * (self.t * 20.0 + x).sin())))).into();
            c.path(&line, 4.2 * k, hex(0x2fe6ff) * 0.4, 0.5);
            c.path(&line, 1.7 * k, hex(0xd8fbff), 1.0);
        }
        c.text(v(Vec2::new(5.0, 7.0)), &format!("{}", self.score), 8.0 * k, 70.0 * k, Side::Left, hex(0xffe04a));
        for n in 0..self.lives {
            c.slab(v(Vec2::new(WIDE - 7.0 - n as f32 * 8.0, 7.0)), Vec2::new(5.0, 3.0) * k, 1.0, hex(0x2fe6ff), 1.0);
        }
        if self.lives == 0 {
            c.text(v(Vec2::new(WIDE * 0.5, HIGH * 0.42)), "SIGNAL LOST", 13.0 * k, WIDE * 0.86 * k, Side::Middle, hex(0xff3a5a));
            c.text(v(Vec2::new(WIDE * 0.5, HIGH * 0.60)), "SPACE: AGAIN   ESC: LEAVE", 7.0 * k, WIDE * 0.86 * k, Side::Middle, Vec3::splat(0.8));
        }
    }
}

fn space(c: &mut Canvas, t: f32) {
    let k = c.w as f32 / WIDE;
    c.px.fill(hex(0x04030a));
    for n in 0..46 {
        let speed = 8.0 + 34.0 * hash(n, 2);
        let x = (hash(n, 1) * WIDE - t * speed).rem_euclid(WIDE);
        c.slab(Vec2::new(x, HIGH * hash(n, 3)) * k, Vec2::new(speed * 0.05, 0.8) * k, 0.0, Vec3::splat(0.12 + speed * 0.012), 1.0);
    }
}

/// Nobody is playing: it shows off.
pub fn waiting(c: &mut Canvas, t: f32, best: &str, on: bool) {
    if !on {
        c.px.fill(Vec3::splat(0.003));
        return;
    }
    let k = c.w as f32 / WIDE;
    space(c, t);
    let at = |x: f32, y: f32| Vec2::new(x, y) * k;
    let line: Vec<Vec2> = (0..=60).map(|q| { let x = q as f32 / 60.0; at(x * WIDE, HIGH * 0.66 + (x * 30.0 - t * 5.0).sin() * 9.0 * (x * 9.0 + t).sin()) }).collect();
    c.path(&line, 1.6 * k, wheel(t * 0.07) * 0.8, 0.8);
    for (o, tone) in [(1.6, hex(0xff2a7a)), (0.0, hex(0xe8fdff))] {
        c.text(at(WIDE * 0.5 + o, HIGH * 0.30 + o), "STATIC", 30.0 * k, WIDE * 0.86 * k, Side::Middle, tone);
    }
    if (t * 1.4).fract() < 0.65 {
        c.text(at(WIDE * 0.5, HIGH * 0.86), "PRESS E", 9.0 * k, WIDE * 0.7 * k, Side::Middle, hex(0xffe04a));
    }
    c.text(at(WIDE * 0.5, HIGH * 0.50), if best.is_empty() { "NOBODY HAS PLAYED YET" } else { best }, 7.5 * k, WIDE * 0.86 * k, Side::Middle, hex(0x3dffb0));
}

/// The number at the end of what a cabinet says is its best.
fn best(words: &str) -> u32 {
    words.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

pub fn play(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<Arcade>, mut me: ResMut<Me>, menu: Res<Menu>, mut session: ResMut<Session>, mut sound: ResMut<Sound>) {
    if game.id != me.arcade {
        match me.arcade { Some(id) => game.sit(id), None => game.id = None }
    }
    let Some(id) = game.id else { return };
    use KeyCode::*;
    let there = session.studio.things.get(&id).cloned();
    if there.is_none() || menu.busy() {
        game.id = None;
        me.arcade = None;
        return;
    }
    let axis = |a: [KeyCode; 2], b: [KeyCode; 2]| keys.any_pressed(a) as i8 as f32 - keys.any_pressed(b) as i8 as f32;
    let go = Vec2::new(axis([KeyD, ArrowRight], [KeyA, ArrowLeft]), axis([KeyS, ArrowDown], [KeyW, ArrowUp])).clamp_length_max(1.0);
    let was = game.lives;
    let at = Some(me.at + Vec3::Y);
    for h in game.step(time.delta_secs().min(0.05), go, keys.pressed(Space)) {
        let (fx, loud) = match h { Heard::Shot => (Fx::Tick, 0.25), Heard::Hit => (Fx::Pop, 0.3), Heard::Note => (Fx::Coin, 0.5), Heard::Crash => (Fx::PlugOut, 0.8) };
        sound.fx(fx, at, loud);
    }
    if was > 0 && game.lives == 0 {
        let name = session.name.clone();
        session.say(&format!("SCORED {} ON THE ARCADE", game.score));
        if game.score > best(&there.map(|t| t.words).unwrap_or_default()) {
            session.act(Op::Write { id, words: format!("BEST: {name} {}", game.score) }, &mut sound);
            session.notes.push("THE BEST ON THIS MACHINE".into());
        }
    }
    if game.lives == 0 && game.over > 0.7 && keys.just_pressed(Space) {
        game.sit(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doing_nothing_loses_and_shooting_scores() {
        let mut idle = Arcade::default();
        for _ in 0..60 * 240 {
            idle.step(1.0 / 60.0, Vec2::ZERO, false);
        }
        assert_eq!(idle.lives, 0);
        let mut g = Arcade::default();
        for k in 0..60 * 30 {
            g.step(1.0 / 60.0, Vec2::new(0.0, (k as f32 * 0.03).sin()), true);
        }
        assert!(g.score > 50, "{}", g.score);
        g.draw(&mut Canvas::new(176, 143, Vec3::ZERO));
        assert_eq!(best("BEST: SOME ONE 1200"), 1200);
        assert_eq!(best(""), 0);
    }
}
