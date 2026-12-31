//! What a property can hold.

use crate::doc::Sort;
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// One filled cell of a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    /// Where, counted in cells.
    pub at: [i16; 3],
    /// Which tile of the grid's set.
    pub tile: u8,
    /// Quarter turns to the left.
    pub turn: u8,
}

impl Cell {
    /// Where, for counting with.
    pub fn place(&self) -> IVec3 {
        IVec3::new(self.at[0] as i32, self.at[1] as i32, self.at[2] as i32)
    }
}

/// The value of a property.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// On or off.
    Flag(bool),
    /// A number.
    Number(f32),
    /// Three numbers; a color is one too, as it looks on the screen (sRGB, 0 to 1).
    Vec(Vec3),
    /// Words, and names of things.
    Text(String),
    /// Places, one after another.
    Points(Vec<Vec3>),
    /// The filled cells of a grid. Shared, because there may be thousands.
    Cells(Arc<Vec<Cell>>),
}

impl Value {
    /// True for a flag that is on.
    pub fn on(&self) -> bool {
        matches!(self, Value::Flag(true))
    }
    /// The number, or 0.
    pub fn number(&self) -> f32 {
        if let Value::Number(n) = self { *n } else { 0.0 }
    }
    /// The vector, or zero.
    pub fn vec(&self) -> Vec3 {
        if let Value::Vec(v) = self { *v } else { Vec3::ZERO }
    }
    /// The words, or none.
    pub fn text(&self) -> &str {
        if let Value::Text(t) = self { t } else { "" }
    }
    /// The places, or none.
    pub fn points(&self) -> &[Vec3] {
        if let Value::Points(p) = self { p } else { &[] }
    }
    /// The cells, or none.
    pub fn cells(&self) -> &[Cell] {
        if let Value::Cells(c) = self { c } else { &[] }
    }

    /// This value made fit for a property: the right kind, within its range. Projects come from
    /// strangers and scripts write anything; `None` if nothing can be made of it.
    pub fn fit(self, sort: Sort) -> Option<Value> {
        let whole = |v: Vec3| if v.is_finite() { Some(Value::Vec(v)) } else { None };
        Some(match (sort, self) {
            (Sort::Flag, v @ Value::Flag(_)) => v,
            (Sort::Flag, Value::Number(n)) => Value::Flag(n != 0.0),
            (Sort::Number(lo, hi, _), Value::Number(n)) if n.is_finite() => Value::Number(n.clamp(lo, hi)),
            (Sort::Vec, Value::Vec(v)) => whole(v)?,
            (Sort::Vec, Value::Number(n)) => whole(Vec3::splat(n))?,
            (Sort::Color, Value::Vec(v)) => whole(v.max(Vec3::ZERO))?,
            (Sort::Color, Value::Text(t)) => Value::Vec(color(&t)?),
            (Sort::Pick(of), Value::Text(t)) => Value::Text(of.contains(&t.as_str()).then_some(t)?),
            (Sort::Text | Sort::Of(_) | Sort::Node, v @ Value::Text(_)) => v,
            (Sort::Text, Value::Number(n)) => Value::Text(tidy(n)),
            (Sort::Text, Value::Flag(b)) => Value::Text(b.to_string()),
            (Sort::Points, Value::Points(p)) => Value::Points(p.into_iter().filter(|p| p.is_finite()).collect()),
            (Sort::Cells, v @ Value::Cells(_)) => v,
            _ => return None,
        })
    }
}

/// A number as people write it: `3`, not `3.0`.
pub fn tidy(n: f32) -> String {
    if n == n.round() && n.abs() < 1e7 { format!("{n:.0}") } else { format!("{:.2}", n).trim_end_matches('0').trim_end_matches('.').to_string() }
}

/// Names for colors, for whoever does not think in numbers.
pub const COLORS: &[(&str, u32)] = &[
    ("white", 0xff_ff_ff), ("black", 0x0c_0c_12), ("grey", 0x8a_90_9c), ("silver", 0xc4_cc_d8), ("red", 0xf0_3c_3c), ("orange", 0xff_8a_2a), ("gold", 0xff_c4_3c), ("yellow", 0xff_e8_4a),
    ("lime", 0xa4_f0_3c), ("green", 0x3c_c8_5a), ("teal", 0x2a_b8_a4), ("cyan", 0x4a_e0_ff), ("sky", 0x6a_b4_ff), ("blue", 0x3a_6a_f0), ("navy", 0x1c_2a_5a), ("purple", 0x9a_5a_f0), ("violet", 0xb4_7a_ff),
    ("pink", 0xff_7a_c0), ("brown", 0x8a_5a_36), ("sand", 0xe0_c4_8a), ("skin", 0xe0_a8_84),
];

/// Reads a color: `#ff8800`, or one of [`COLORS`].
pub fn color(text: &str) -> Option<Vec3> {
    let hex = match text.strip_prefix('#') {
        Some(h) if h.len() == 6 => u32::from_str_radix(h, 16).ok()?,
        Some(_) => return None,
        None => COLORS.iter().find(|(n, _)| n.eq_ignore_ascii_case(text))?.1,
    };
    Some(Vec3::new((hex >> 16) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32) / 255.0)
}

/// Writes a color as `#ff8800`.
pub fn hex(c: Vec3) -> String {
    let b = (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).round();
    format!("#{:02x}{:02x}{:02x}", b.x as u8, b.y as u8, b.z as u8)
}

/// A color of the screen as light, for whatever works things out in light.
pub fn light(c: Vec3) -> Vec3 {
    let one = |c: f32| if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    Vec3::new(one(c.x), one(c.y), one(c.z))
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Flag(v)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self {
        Value::Number(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::Number(v as f32)
    }
}
impl From<Vec3> for Value {
    fn from(v: Vec3) -> Self {
        Value::Vec(v)
    }
}
impl From<[f32; 3]> for Value {
    fn from(v: [f32; 3]) -> Self {
        Value::Vec(v.into())
    }
}
/// A text that names a color stays text until it is [`Value::fit`] for a property.
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Text(v.into())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::Text(v)
    }
}
impl From<Vec<Vec3>> for Value {
    fn from(v: Vec<Vec3>) -> Self {
        Value::Points(v)
    }
}
impl From<Vec<Cell>> for Value {
    fn from(v: Vec<Cell>) -> Self {
        Value::Cells(Arc::new(v))
    }
}
