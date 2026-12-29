//! What the sound goes through on its way out: desks, tape, loudspeakers, headphones; and pedals
//! for the floor.

use super::kit::*;
use crate::reel::Reel;

/// A cabinet's own voice: `low` and `high` are where it gives up.
fn cabinet(mk: &Make, low: f32, high: f32, bump: f32, loud: f32) -> Run {
    let sr = mk.sr;
    let (mut a, mut b, mut c, mut v) = (Svf::default(), Svf::default(), Svf::default(), 0.0f32);
    let (gl, gh, gb) = (svf_g(low, sr), svf_g(high, sr), svf_g(low * 1.7, sr));
    Box::new(move |io| {
        for s in 0..BLOCK {
            let x = io.i(0, s) * io.p[0];
            io.o(0, s, io.i(0, s));
            let y = b.run(a.run(x, gl, 1.2).hp, gh, 1.3).lp;
            let y = y + c.run(x, gb, 0.8).bp * bump;
            v = (y.abs() * 0.2).max(v * 0.9997);
            io.air[s] = soft(y * 0.2 * loud * 0.6) / 0.6;
        }
        io.leds[0] = v.sqrt().min(1.0);
    })
}

pub fn all() -> Vec<Def> {
    let mut desk: Vec<Ctl> = ["1", "2", "3", "4", "5", "6", "7", "8"].into_iter().map(inp).collect();
    desk.extend([inp("BACK L"), inp("BACK R"), out("LEFT"), out("RIGHT"), out("SEND"), out("PHONES L"), out("PHONES R")]);
    for _ in 0..8 {
        desk.extend([knob("HIGH", -15.0, 15.0, 0.0).unit("dB"), knob("LOW", -15.0, 15.0, 0.0).unit("dB"), amt("SEND", 0.0), att("PAN", 0.0), tog("MUTE", false), Ctl::Slider { name: "LEVEL", min: 0.0, max: 1.2, def: 0.75, unit: "%" }]);
    }
    desk.push(Ctl::Slider { name: "MASTER", min: 0.0, max: 1.2, def: 0.8, unit: "%" });
    for _ in 0..8 {
        desk.push(led("", Tint::Green));
    }
    desk.extend([led("L", Tint::Amber), led("R", Tint::Amber)]);

    let mut four: Vec<Ctl> = vec![Ctl::Screen(Show::Tape), led("REC", Tint::Red), led("PLAY", Tint::Green), inp("IN 1"), inp("IN 2"), inp("IN 3"), inp("IN 4"), out("1"), out("2"), out("3"), out("4"), out("LEFT"), out("RIGHT")];
    four.extend([push("REC"), push("PLAY"), push("STOP"), push("REWIND"), push("BACK 10"), tog("ARM 1", true), tog("ARM 2", false), tog("ARM 3", false), tog("ARM 4", false), tog("WITH CLOCK", false)]);
    four.extend([amt("LEVEL 1", 0.8), amt("LEVEL 2", 0.8), amt("LEVEL 3", 0.8), amt("LEVEL 4", 0.8), att("PAN 1", 0.0), att("PAN 2", 0.0), att("PAN 3", 0.0), att("PAN 4", 0.0), knob("SPEED", 0.5, 2.0, 1.0), amt("WARMTH", 0.35), amt("WOBBLE", 0.15)]);

    let speaker = |key, name, help, make| def(key, name, Speaker, help, &[led("LEVEL", Tint::Blue), knob("LEVEL", 0.0, 1.5, 0.8), inp("IN"), out("THRU")], make);
    let mut list = vec![
        def("desk", "MIXING DESK", Mix, "Eight channels with tone, a send, a place left to right and a fader. LEFT and RIGHT go to the speakers, SEND to an effect that comes back in BACK.", &desk, |mk| {
            let sr = mk.sr;
            let (mut f, mut g, mut v, mut m) = ([[Svf::default(); 2]; 8], [One(0.0); 8], [0.0f32; 10], One(0.0));
            let (gh, gl, k) = (svf_g(4800.0, sr), svf_g(140.0, sr), glide(0.006, sr));
            Box::new(move |io| {
                let db = |v: f32| 10f32.powf(v / 20.0) - 1.0;
                let ch: [(f32, f32, f32, f32); 8] = std::array::from_fn(|n| { let a = (io.p[n * 6 + 3] + 1.0) * PI * 0.25; (db(io.p[n * 6]), db(io.p[n * 6 + 1]), a.cos() * 1.4, a.sin() * 1.4) });
                for s in 0..BLOCK {
                    let (mut l, mut r, mut send) = (io.i(8, s), io.or(9, s, io.i(8, s)), 0.0);
                    for n in 0..8 {
                        let x = io.i(n, s);
                        let y = x + f[n][0].run(x, gh, 1.4).hp * ch[n].0 + f[n][1].run(x, gl, 1.4).lp * ch[n].1;
                        let fade = io.p[n * 6 + 5];
                        let y = y * g[n].lp(if io.on(n * 6 + 4) { 0.0 } else { fade * fade * 1.5 }, k);
                        v[n] = (y.abs() * 0.2).max(v[n] * 0.9997);
                        l += y * ch[n].2;
                        r += y * ch[n].3;
                        send += y * io.p[n * 6 + 2];
                    }
                    let a = m.lp(io.p[48] * io.p[48] * 1.3, k);
                    let (l, r) = (l * a, r * a);
                    v[8] = (l.abs() * 0.2).max(v[8] * 0.9997);
                    v[9] = (r.abs() * 0.2).max(v[9] * 0.9997);
                    for (o, x) in [l, r, send, l, r].into_iter().enumerate() { io.o(o, s, x) }
                }
                for n in 0..10 { io.leds[n] = v[n].sqrt().min(1.0) }
            })
        }).strips(8).deck(12.4, 10.6),
        def("fourtrack", "FOUR-TRACK TAPE", Mix, "ARM the tracks you want, press REC and play. Four minutes, four tracks, and you can always play along with what is there. SPEED bends time; STOP slows the reels like real ones.", &four, |mk| {
            let (sr, reel) = (mk.sr, mk.reel.clone().unwrap_or_else(|| Reel::new(4, 1.0, mk.sr).into()));
            let (mut e, mut arm, mut wow, mut flut, mut n, mut lp, mut v) = ([Edge::default(); 6], [One(0.0); 4], Phase(0.0), Phase(0.0), Noise::new(mk.seed), [One(0.0); 4], [0.0f32; 4]);
            let mut last = usize::MAX;
            // mem: 0 (0 stopped, 1 playing, 2 recording, 3 rewinding), 1 place in frames, 2 speed now
            Box::new(move |io| {
                let k = pole(15_000.0 - 8000.0 * io.p[19], sr);
                let clock = io.on(9);
                for s in 0..BLOCK {
                    let press: [bool; 5] = std::array::from_fn(|b| e[b].rise(io.p[b] * 5.0));
                    let mut st = io.mem[0] as u8;
                    if press[0] { st = if st == 2 { 1 } else { 2 } }
                    if press[1] { st = 1 }
                    if press[2] { st = 0 }
                    if press[3] { st = 3 }
                    if press[4] { io.mem[1] = (io.mem[1] - 10.0 * sr as f64).max(0.0) }
                    if clock {
                        let was = e[5].high();
                        if e[5].rise(if io.beat.playing { 8.0 } else { 0.0 }) { if st != 2 { st = 1 } io.mem[1] = io.beat_at(s) * 60.0 / io.beat.bpm as f64 * sr as f64 }
                        if was && !e[5].high() && st != 3 { st = 0 }
                    }
                    let want = match st { 0 => 0.0, 3 => -18.0, _ => io.p[18] } as f64;
                    io.mem[2] += (want - io.mem[2]) * if st == 0 { 7.0 } else { 14.0 } / sr as f64;
                    if io.mem[2].abs() < 1e-3 && st == 0 { io.mem[2] = 0.0 }
                    let speed = io.mem[2] as f32;
                    let shake = if st == 2 { 0.0 } else { io.p[20] * io.p[20] };
                    wow.step(0.8 / sr);
                    flut.step(7.1 / sr);
                    let pos = io.mem[1] + ((wow.sin() * 90.0 + flut.sin() * 7.0) * shake * speed.clamp(-1.0, 1.0)) as f64;
                    let (mut l, mut r) = (0.0, 0.0);
                    let roll = speed.abs().min(1.0);
                    let at = io.mem[1] as usize;
                    for t in 0..4 {
                        let mut y = if roll > 0.0 { reel.at(t, pos.max(0.0)) } else { 0.0 } * roll;
                        y = lp[t].lp(y + n.next() * 0.004 * roll * io.p[19], k);
                        let rec = arm[t].lp((st == 2 && io.on(5 + t)) as u8 as f32, 0.004);
                        let x = io.i(t, s);
                        if rec > 1e-3 && at != last {
                            let warm = 1.0 + io.p[19] * 1.6;
                            let hot = soft(x * 0.13 * warm) / (0.13 * warm);
                            reel.put(t, at, mix(reel.get(t, at), hot, rec));
                        }
                        // Armed tracks let you hear what you play.
                        let heard = if io.on(5 + t) { mix(y, x, rec.max(if st == 0 { 1.0 } else { rec })) } else { y };
                        v[t] = (heard.abs() * 0.2).max(v[t] * 0.9997);
                        io.o(t, s, heard);
                        let a = (io.p[14 + t] + 1.0) * PI * 0.25;
                        l += heard * io.p[10 + t] * a.cos() * 1.4;
                        r += heard * io.p[10 + t] * a.sin() * 1.4;
                    }
                    last = at;
                    io.o(4, s, l);
                    io.o(5, s, r);
                    io.mem[1] += io.mem[2];
                    if io.mem[1] <= 0.0 { io.mem[1] = 0.0; if st == 3 { st = 0; io.mem[2] = 0.0 } }
                    if io.mem[1] >= reel.frames as f64 - 2.0 { io.mem[1] = reel.frames as f64 - 2.0; st = 0 }
                    io.mem[0] = st as f64;
                }
                io.leds[0] = (io.mem[0] == 2.0) as u8 as f32;
                io.leds[1] = (io.mem[0] == 1.0 || io.mem[0] == 2.0) as u8 as f32;
                io.screen[0] = (io.mem[1] / sr as f64) as f32;
                io.screen[1] = reel.frames as f32 / sr;
                io.screen[2] = io.mem[0] as f32;
                for t in 0..4 { io.screen[3 + t] = v[t].sqrt().min(1.0) }
            })
        }).tape(4, 240.0).deck(12.4, 10.2),
        def("master", "MASTER RECORDER", Mix, "Writes what goes in to a WAV file on your own computer while REC is on. This is how a night's work leaves the studio.", &[
            BARS, led("REC", Tint::Red), tog("REC", false), knob("LEVEL", 0.0, 2.0, 1.0), inp("LEFT"), inp("RIGHT"), out("LEFT"), out("RIGHT"),
        ], |_| {
            let mut v = [0.0f32; 2];
            Box::new(move |io| {
                for s in 0..BLOCK { for c in 0..2 { let x = if c == 1 { io.or(1, s, io.i(0, s)) } else { io.i(0, s) } * io.p[1]; io.o(c, s, x); v[c] = (x.abs() * 0.2).max(v[c] * 0.99993) } }
                for c in 0..2 { for x in 0..60 { io.screen[c * 68 + x] = ((20.0 * v[c].max(1e-4).log10() + 42.0) / 48.0).clamp(0.0, 1.0) } }
                io.leds[0] = io.p[0] * if (io.beat.beat * 2.0).fract() < 0.7 || !io.beat.playing { 1.0 } else { 0.4 };
            })
        }).deck(6.0, 6.4),
        def("phones", "HEADPHONE STATION", Mix, "Look at it and press the headphones key to put a pair on: you hear only what is plugged in here, and nobody else does. Good for working something out before the room gets it.", &[
            led("LEVEL", Tint::Green), knob("LEVEL", 0.0, 2.0, 0.8).big(), inp("LEFT"), inp("RIGHT"), out("LEFT"), out("RIGHT"),
        ], |_| {
            let mut v = 0.0f32;
            Box::new(move |io| {
                for s in 0..BLOCK {
                    let x = [io.i(0, s), io.or(1, s, io.i(0, s))];
                    for c in 0..2 { io.o(c, s, x[c]); io.phones[c][s] = x[c] * io.p[0] * 0.2 }
                    v = (x[0].abs().max(x[1].abs()) * 0.2).max(v * 0.9997);
                }
                io.leds[0] = v.sqrt().min(1.0);
            })
        }).deck(4.4, 5.0),
        speaker("monitor", "DESK MONITOR", "A small honest loudspeaker. One for each ear; turn them to face you.", |mk| cabinet(mk, 58.0, 15_500.0, 0.0, 1.0)).deck(3.4, 3.4),
        speaker("tower", "TOWER SPEAKER", "Big, deep and wide. For parties and for neighbours you do not like.", |mk| cabinet(mk, 34.0, 15_000.0, 0.12, 1.9)).deck(3.4, 3.4),
        speaker("subwoofer", "SUBWOOFER", "Only the bottom, and all of it.", |mk| {
            let sr = mk.sr;
            let (mut a, mut b, mut v) = (Svf::default(), Svf::default(), 0.0f32);
            let g = svf_g(95.0, sr);
            Box::new(move |io| {
                for s in 0..BLOCK {
                    let x = io.i(0, s);
                    io.o(0, s, x);
                    let y = b.run(a.run(x * io.p[0], g, 1.4).lp, g, 1.0).lp;
                    v = (y.abs() * 0.2).max(v * 0.9997);
                    io.air[s] = soft(y * 0.35) * 1.9;
                }
                io.leds[0] = v.sqrt().min(1.0);
            })
        }).deck(3.4, 3.4),
        def("amp", "VALVE AMP", Speaker, "Glowing glass and a paper cone. Turn DRIVE up until it complains, then a bit more.", &[
            led("GLOW", Tint::Amber), amt("DRIVE", 0.35), knob("BASS", -12.0, 12.0, 2.0).unit("dB"), knob("TREBLE", -12.0, 12.0, 0.0).unit("dB"), knob("LEVEL", 0.0, 1.5, 0.7), inp("IN"), out("LINE"),
        ], |mk| {
            let sr = mk.sr;
            let (mut a, mut b, mut c, mut d, mut dc) = (Svf::default(), Svf::default(), Svf::default(), Svf::default(), Dc::default());
            let (gl, gh, gc, gp) = (svf_g(180.0, sr), svf_g(2600.0, sr), svf_g(4600.0, sr), svf_g(75.0, sr));
            Box::new(move |io| {
                let (lo, hi) = (10f32.powf(io.p[1] / 20.0) - 1.0, 10f32.powf(io.p[2] / 20.0) - 1.0);
                let g = 0.25 + io.p[0] * io.p[0] * 11.0;
                for s in 0..BLOCK {
                    let x = io.i(0, s);
                    let x = x + a.run(x, gl, 1.4).lp * lo + b.run(x, gh, 1.4).hp * hi;
                    let y = dc.run(soft(soft(x * g + 0.25) * 1.5));
                    let y = d.run(c.run(y, gc, 0.9).lp, gp, 1.1).hp;
                    io.o(0, s, y * 5.0 * io.p[3]);
                    io.air[s] = y * io.p[3] * 1.2;
                }
                io.leds[0] = 0.5 + io.p[0] * 0.5;
            })
        }).deck(7.4, 3.4),
        def("boombox", "BOOM BOX", Speaker, "Two small speakers and a handle. Sounds like a kitchen in summer.", &[
            led("L", Tint::Green), led("R", Tint::Red), knob("LEVEL", 0.0, 1.5, 0.8), amt("BASS", 0.5), inp("LEFT"), inp("RIGHT"),
        ], |mk| {
            let sr = mk.sr;
            let (mut a, mut b, mut c, mut v) = (Svf::default(), Svf::default(), Svf::default(), [0.0f32; 2]);
            let (gl, gh, gb) = (svf_g(120.0, sr), svf_g(9500.0, sr), svf_g(130.0, sr));
            Box::new(move |io| {
                for s in 0..BLOCK {
                    let (l, r) = (io.i(0, s), io.or(1, s, io.i(0, s)));
                    v[0] = (l.abs() * 0.2).max(v[0] * 0.9997);
                    v[1] = (r.abs() * 0.2).max(v[1] * 0.9997);
                    let x = (l + r) * 0.5 * io.p[0];
                    let y = b.run(a.run(x, gl, 1.0).hp, gh, 1.4).lp + c.run(x, gb, 0.7).bp * io.p[1];
                    io.air[s] = soft(y * 0.26);
                }
                for c in 0..2 { io.leds[c] = v[c].sqrt().min(1.0) }
            })
        }).deck(6.4, 3.4),
        def("wallbox", "PATCH BOX", Mix, "Eight ways straight through. Put one by the door and one by the rack and keep the floor clear of cables.", &[
            inp("1"), inp("2"), inp("3"), inp("4"), inp("5"), inp("6"), inp("7"), inp("8"), out("1"), out("2"), out("3"), out("4"), out("5"), out("6"), out("7"), out("8"),
        ], |_| Box::new(move |io| for n in 0..8 { io.outs[n] = io.ins[n] })).deck(8.4, 3.2),
    ];
    // The same boxes that go in racks, as pedals to stand on the floor or a desk.
    let boxes = super::fx::all();
    for (key, from, name) in [("p_drive", "drive", "DRIVE PEDAL"), ("p_echo", "delay", "ECHO PEDAL"), ("p_tape", "tapeecho", "TAPE ECHO UNIT"), ("p_room", "reverb", "REVERB PEDAL"), ("p_chorus", "chorus", "CHORUS PEDAL"), ("p_phaser", "phaser", "PHASER PEDAL"), ("p_loop", "looper", "LOOP STATION")] {
        if let Some(d) = boxes.iter().find(|d| d.key == from) {
            let wide = if from == "looper" { 6.4 } else { 5.4 };
            list.push(Def { key, name, group: Mix, ..d.clone() }.deck(wide, 6.4));
        }
    }
    list
}
