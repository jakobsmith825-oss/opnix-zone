//! Where everything sits on a panel. Nobody places a knob by hand: the entry says what there is
//! and in what order, and it is laid out the same way every time: name, lights, screen, knobs,
//! then inputs, then outputs at the bottom.

use crate::def::{Ctl, Def, Form};

/// Cells a rack module is high.
pub const ROWS: f32 = 9.0;
/// Outputs stand on a lighter plate this much higher than a jack.
const TITLE: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// The number of the setting, input, output or light it is.
    Param(usize),
    In(usize),
    Out(usize),
    Led(usize),
    Screen,
    Keys,
    Pads,
}

/// One thing on the panel, in cells from the top left corner.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub ctl: Ctl,
    pub spot: Spot,
    /// Its middle.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Place {
    pub fn holds(&self, x: f32, y: f32) -> bool {
        (x - self.x).abs() <= self.w * 0.5 && (y - self.y).abs() <= self.h * 0.5
    }
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub w: f32,
    pub h: f32,
    pub places: Vec<Place>,
    /// The plate behind the outputs: x, y, w, h.
    pub plate: Option<[f32; 4]>,
}

struct Bit {
    ctl: Ctl,
    spot: Spot,
    w: f32,
    h: f32,
}

fn bits(def: &Def) -> [Vec<Bit>; 6] {
    let [mut lights, mut screens, mut knobs, mut ins, mut outs, mut keys] = [const { Vec::new() }; 6];
    let (mut p, mut i, mut o, mut l) = (0, 0, 0, 0);
    let next = |n: &mut usize, by: usize| {
        *n += by;
        *n - by
    };
    for ctl in &def.ctls {
        let ctl = *ctl;
        match ctl {
            Ctl::Knob { big, .. } => {
                let size = if big { 2.0 } else { 1.0 };
                knobs.push(Bit { ctl, spot: Spot::Param(next(&mut p, 1)), w: size, h: size });
            }
            Ctl::Slider { .. } => knobs.push(Bit { ctl, spot: Spot::Param(next(&mut p, 1)), w: 0.75, h: 2.6 }),
            Ctl::Switch { .. } | Ctl::Button { .. } | Ctl::Toggle { .. } => knobs.push(Bit { ctl, spot: Spot::Param(next(&mut p, 1)), w: 1.0, h: 1.0 }),
            Ctl::Steps { n, .. } => {
                let first = next(&mut p, n as usize);
                for k in 0..n as usize {
                    knobs.push(Bit { ctl, spot: Spot::Param(first + k), w: if n > 8 { 0.5 } else { 0.62 }, h: 0.7 });
                }
            }
            Ctl::In(_) => ins.push(Bit { ctl, spot: Spot::In(next(&mut i, 1)), w: 1.0, h: 1.0 }),
            Ctl::Out(_) => outs.push(Bit { ctl, spot: Spot::Out(next(&mut o, 1)), w: 1.0, h: 1.0 }),
            Ctl::Led(..) => lights.push(Bit { ctl, spot: Spot::Led(next(&mut l, 1)), w: 0.5, h: 0.45 }),
            Ctl::Screen(_) => screens.push(Bit { ctl, spot: Spot::Screen, w: 0.0, h: 2.0 }),
            Ctl::Keys { .. } => keys.push(Bit { ctl, spot: Spot::Keys, w: 0.0, h: 4.4 }),
            Ctl::Pads { n } => keys.push(Bit { ctl, spot: Spot::Pads, w: 0.0, h: if n > 8 { 5.6 } else { 2.8 } }),
        }
    }
    [lights, screens, knobs, ins, outs, keys]
}

/// Breaks a list into rows no wider than `w`; a new row for each set of steps.
fn rows(list: &[Bit], w: f32) -> Vec<(Vec<&Bit>, f32)> {
    let mut out: Vec<(Vec<&Bit>, f32)> = Vec::new();
    let mut used = f32::MAX;
    let mut last: Option<(&'static str, bool)> = None;
    for bit in list {
        let steps = match bit.ctl {
            Ctl::Steps { name, .. } => Some((name, true)),
            _ => None,
        };
        if used + bit.w > w + 0.01 || steps != last {
            out.push((Vec::new(), 0.0));
            used = 0.0;
        }
        last = steps;
        let row = out.last_mut().expect("just made");
        row.0.push(bit);
        row.1 = row.1.max(bit.h);
        used += bit.w;
    }
    out
}

/// Lays the panel out `w` cells wide; the height it wants comes back in `h`.
fn lay(def: &Def, w: f32, h: Option<f32>) -> Face {
    let [lights, screens, knobs, ins, outs, keys] = bits(def);
    let inner = w - 0.2;
    let mut sections: Vec<(Vec<(Vec<&Bit>, f32)>, bool)> = Vec::new();
    if !lights.is_empty() {
        sections.push((rows(&lights, inner), false));
    }
    if !screens.is_empty() {
        sections.push((screens.iter().map(|b| (vec![b], b.h)).collect(), false));
    }
    let deck = matches!(def.form, Form::Deck { .. });
    if deck {
        // Jacks along the back, where cables do not lie over the knobs.
        let mut jacks = rows(&ins, inner);
        let mut o = rows(&outs, inner);
        // One row for all if they fit.
        let count = |r: &[(Vec<&Bit>, f32)]| r.iter().map(|r| r.0.len()).sum::<usize>() as f32;
        if jacks.len() <= 1 && o.len() <= 1 && count(&jacks) + count(&o) <= inner
            && let Some(o) = o.pop() {
                match jacks.last_mut() {
                    Some(row) => row.0.extend(o.0),
                    None => jacks.push(o),
                }
            }
        jacks.extend(o);
        sections.insert(0, (jacks, false));
        sections.push((rows(&knobs, inner), false));
        sections.push((keys.iter().map(|b| (vec![b], b.h)).collect(), false));
    } else {
        sections.push((rows(&knobs, inner), false));
        sections.push((rows(&ins, inner), false));
        sections.push((rows(&outs, inner), true));
    }
    sections.retain(|s| !s.0.is_empty());
    let need: f32 = TITLE + sections.iter().flat_map(|s| s.0.iter().map(|r| r.1)).sum::<f32>() + 0.15;
    let full = h.unwrap_or(need);
    // Spare room goes between the sections, but never a gaping hole.
    let gap = ((full - need) / sections.len().max(1) as f32).max(0.0);
    let mut places = Vec::new();
    let mut plate: Option<[f32; 4]> = None;
    let mut y = TITLE;
    let last = sections.len();
    for (n, (rows, is_out)) in sections.iter().enumerate() {
        y += if n + 1 == last { gap } else { gap * 0.5 };
        let top = y;
        for (row, rh) in rows {
            let sum: f32 = row.iter().map(|b| if b.w == 0.0 { inner } else { b.w }).sum();
            // Rows breathe: spread over the width, but knobs never drift apart by more than half a cell.
            let extra = ((inner - sum) / row.len() as f32).clamp(0.0, 0.5);
            let mut x = (w - (sum + extra * row.len() as f32)) * 0.5;
            for b in row {
                let bw = if b.w == 0.0 { inner } else { b.w };
                places.push(Place { ctl: b.ctl, spot: b.spot, x: x + (bw + extra) * 0.5, y: y + rh * 0.5, w: bw, h: b.h });
                x += bw + extra;
            }
            y += rh;
        }
        if *is_out {
            plate = Some([w * 0.5, (top + y) * 0.5, w - 0.16, y - top + 0.04]);
        }
        y += if n + 1 == last { 0.0 } else { gap * 0.5 };
    }
    Face { w, h: full.max(need), places, plate }
}

/// Channels side by side: everything of one channel in a column, the rest in a column at the end.
fn columns(def: &Def, w: f32, h: f32) -> Face {
    let n = def.strips as usize;
    let mut groups: Vec<Vec<Bit>> = (0..=n).map(|_| Vec::new()).collect();
    let [lights, screens, knobs, ins, outs, _] = bits(def);
    let share = |list: Vec<Bit>, groups: &mut Vec<Vec<Bit>>| {
        let each = list.len() / n;
        for (k, bit) in list.into_iter().enumerate() {
            groups[k.checked_div(each).unwrap_or(n).min(n)].push(bit);
        }
    };
    let jacks_each = ins.len() / n;
    share(ins, &mut groups);
    groups[n].extend(outs);
    share(knobs, &mut groups);
    share(lights, &mut groups);
    groups[n].extend(screens);
    let last = w - 0.2 - n as f32 * 1.0;
    let mut places = Vec::new();
    for (g, list) in groups.into_iter().enumerate() {
        let (left, wide) = if g < n { (0.1 + g as f32, 1.0) } else { (0.1 + n as f32, last) };
        let need: f32 = rows(&list, wide).iter().map(|r| r.1).sum();
        let mut y = TITLE + 0.1;
        let _ = jacks_each;
        let gap = ((h - 0.2 - y - need) / rows(&list, wide).len().max(1) as f32).clamp(0.0, 0.35);
        for (row, rh) in rows(&list, wide) {
            let sum: f32 = row.iter().map(|b| if b.w == 0.0 { wide } else { b.w }).sum();
            let mut x = left + (wide - sum) * 0.5;
            for b in row {
                let bw = if b.w == 0.0 { wide } else { b.w };
                places.push(Place { ctl: b.ctl, spot: b.spot, x: x + bw * 0.5, y: y + rh * 0.5, w: bw, h: b.h });
                x += bw;
            }
            y += rh + gap;
        }
    }
    Face { w, h, places, plate: None }
}

pub fn face(def: &Def) -> Face {
    match def.form {
        Form::Deck { w, h } if def.strips > 0 => columns(def, w, h),
        Form::Deck { w, h } => lay(def, w, Some(h)),
        Form::Module => {
            // As narrow as fits, but never so narrow the name does not.
            let least = (def.name.len() as f32 * 0.27 + 0.4).max(2.0);
            let steps = def.ctls.iter().map(|c| if let Ctl::Steps { n, .. } = c { *n as f32 * if *n > 8 { 0.5 } else { 0.62 } } else { 0.0 }).fold(0.0, f32::max);
            let screen = def.ctls.iter().any(|c| matches!(c, Ctl::Screen(_)));
            let mut w = (least.max(steps + 0.2).max(if screen { 4.0 } else { 0.0 }) * 2.0).ceil() * 0.5;
            loop {
                let face = lay(def, w, None);
                if face.h <= ROWS || w > 30.0 {
                    return lay(def, w, Some(ROWS));
                }
                w += 0.5;
            }
        }
    }
}
