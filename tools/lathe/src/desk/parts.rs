//! The desk's own controls: numbers, sliders, lists to pick from, fields, colors, menus, tips and
//! sheets. All of them are drawn here; egui only says where the pointer is and moves the letters
//! that are typed.

use super::{icons::{self, Icon}, theme::{self, BASE, DIM, EDGE, FAINT, HOT, INK, LIT, OVER, PLATE, ROUND, SOFT, WELL, heavy}};
use bevy_egui::egui::{self, Align, Align2, Color32, CursorIcon, FontId, Id, Key as K, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, Widget, emath::Numeric, pos2, vec2};
use std::ops::RangeInclusive;

/// How long a color takes to come and go under the hand, in seconds.
pub const QUICK: f32 = 0.08;
/// How wide a menu is at most, in points.
pub const MENU: f32 = 230.0;
/// How high a control is, in points.
pub const TALL: f32 = 26.0;
/// The size of its words.
pub const WORDS: f32 = 14.0;

/// What a hand does with a control.
#[derive(Clone, Copy, PartialEq)]
pub enum Hand {
    /// Whatever it really does.
    Real,
    Over,
    Down,
}
thread_local!(static PRETEND: std::cell::Cell<Hand> = const { std::cell::Cell::new(Hand::Real) });
/// Controls look from now on as if a hand did this; for the sheet that shows all of them.
pub fn pretend(hand: Hand) {
    PRETEND.set(hand);
}
/// Whether a hand, or the keyboard, is on it.
pub fn is_over(r: &Response) -> bool {
    r.enabled() && (r.hovered() || r.dragged() || r.has_focus() || PRETEND.get() != Hand::Real)
}
/// Whether it is held down.
pub fn is_down(r: &Response) -> bool {
    r.enabled() && (r.is_pointer_button_down_on() || PRETEND.get() == Hand::Down)
}

fn words(ui: &Ui, text: &str, font: FontId, color: Color32, most: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(most.max(8.0));
    ui.painter().layout_job(job)
}

/// A number, and its unit in a quieter color.
fn with_unit(ui: &Ui, text: &str, unit: &str, most: f32) -> std::sync::Arc<egui::Galley> {
    let look = |color| egui::TextFormat { font_id: FontId::proportional(WORDS), color, ..Default::default() };
    let mut job = egui::text::LayoutJob::default();
    job.append(text.strip_suffix(unit).unwrap_or(text), 0.0, look(INK));
    job.append(unit, 0.0, look(DIM));
    job.wrap = egui::text::TextWrapping::truncate_at_width(most.max(8.0));
    ui.painter().layout_job(job)
}

/// The place a control gets: all there is if whoever lays it out says so, or else so wide.
fn place(ui: &mut Ui, wide: f32, sense: Sense) -> (Rect, Response) {
    let filled = ui.layout().main_justify || ui.layout().cross_justify;
    let size = if filled { vec2(ui.available_width(), ui.available_height().clamp(20.0, TALL)) } else { vec2(wide, TALL) };
    ui.allocate_exact_size(size, sense)
}

// ---- What they are painted with ----

/// A plate with round corners whose color goes from one to another: down, or to the right.
pub fn shade(p: &egui::Painter, rect: Rect, round: f32, from: Color32, to: Color32, down: bool) {
    /// Corners at every turn.
    const STEPS: usize = 6;
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let round = round.min(rect.width() * 0.5).min(rect.height() * 0.5);
    // (Half a pixel in and half a pixel out: what is between them fades, and so the edge is smooth.)
    let soft = 0.5 / p.pixels_per_point();
    let mut m = Mesh::default();
    let color = |at: Pos2| {
        let k = if down { (at.y - rect.top()) / rect.height() } else { (at.x - rect.left()) / rect.width() };
        from.lerp_to_gamma(to, k.clamp(0.0, 1.0))
    };
    m.colored_vertex(rect.center(), color(rect.center()));
    let core = rect.shrink(round);
    for (i, c) in [core.right_bottom(), core.left_bottom(), core.left_top(), core.right_top()].into_iter().enumerate() {
        for s in 0..=STEPS {
            let out = Vec2::angled((i as f32 + s as f32 / STEPS as f32) * std::f32::consts::FRAC_PI_2);
            let (a, b) = (c + out * (round - soft), c + out * (round + soft));
            m.colored_vertex(a, color(a));
            m.colored_vertex(b, Color32::TRANSPARENT);
        }
    }
    let many = 4 * (STEPS as u32 + 1);
    for i in 0..many {
        let (a, b) = (1 + i * 2, 1 + (i + 1) % many * 2);
        m.add_triangle(0, a, b);
        m.add_triangle(a, a + 1, b);
        m.add_triangle(b, a + 1, b + 1);
    }
    p.add(Shape::mesh(m));
}
/// The light along the upper edge of a plate.
pub fn shine(p: &egui::Painter, rect: Rect, round: f32, color: Color32) {
    let one = 1.0 / p.pixels_per_point();
    p.hline(rect.left() + round * 0.7..=rect.right() - round * 0.7, rect.top() + one * 1.5, Stroke::new(one, color));
}
/// The ground of what is chosen: warm at its left, fading to the right.
pub fn glow(p: &egui::Painter, rect: Rect, round: f32, more: f32) {
    let c = |k: f32| theme::PANEL.lerp_to_gamma(HOT, k + more);
    shade(p, rect, round, c(0.30), c(0.13), false);
}
/// The ground of a button: light from above, and it sinks when it is pressed. `over` goes from
/// 0 to 1 while a hand is on it.
pub fn plate(p: &egui::Painter, rect: Rect, over: f32, down: bool) {
    let lift = |c: Color32| c.lerp_to_gamma(Color32::WHITE, 0.07 * over);
    let (top, low) = if down { (theme::STRIP, PLATE) } else { (lift(PLATE.lerp_to_gamma(OVER, 0.55)), lift(PLATE.lerp_to_gamma(BASE, 0.12))) };
    shade(p, rect, ROUND, top, low, true);
    p.rect_stroke(rect, ROUND, Stroke::new(1.0, EDGE.lerp_to_gamma(if down { HOT } else { theme::EDGE_OVER }, over)), StrokeKind::Inside);
    if !down {
        shine(p, rect, ROUND, theme::SHINE.gamma_multiply(0.8 + 0.2 * over));
    }
}
/// An arrow that turns from the right (0) to down (1).
pub fn chevron(p: &egui::Painter, at: Pos2, open: f32, color: Color32) {
    const REACH: f32 = 3.4;
    let turn = egui::emath::Rot2::from_angle(open * std::f32::consts::FRAC_PI_2);
    let points: Vec<Pos2> = [vec2(-0.5, -1.0), vec2(0.5, 0.0), vec2(-0.5, 1.0)].map(|v| at + turn * (v * REACH)).into();
    for end in [points[0], points[2]] {
        p.circle_filled(end, 0.8, color);
    }
    p.add(Shape::line(points, Stroke::new(1.6, color)));
}

/// The ground of something one writes in or pulls at.
fn well(ui: &Ui, rect: Rect, over: bool, writes: bool) {
    let edge = if writes { HOT } else if over { theme::EDGE_OVER } else { EDGE };
    if writes {
        // (A soft ring around it: here go the letters.)
        ui.painter().rect_stroke(rect, ROUND, Stroke::new(3.0, HOT.gamma_multiply(0.22)), StrokeKind::Outside);
    }
    ui.painter().rect(rect, ROUND, WELL, Stroke::new(1.0, edge), StrokeKind::Inside);
    // It is sunk in: its upper edge throws a shadow.
    shine(ui.painter(), rect, ROUND, Color32::from_black_alpha(120));
}

// ---- Numbers ----

/// A number as it is shown: no more digits than it needs.
fn shown(v: f64, whole: bool, least: usize, most: usize) -> String {
    if whole {
        return format!("{v:.0}");
    }
    let mut s = format!("{v:.most$}");
    if let Some(dot) = s.find('.') {
        while s.len() > dot + 1 + least && s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".into() } else { s }
}

/// What was written into a number: a number, or a sum such as `2*(3+1.5)`.
pub fn reckon(text: &str) -> Option<f64> {
    struct Read<'a>(&'a [u8], usize);
    impl Read<'_> {
        fn peek(&mut self) -> Option<u8> {
            while self.0.get(self.1).is_some_and(u8::is_ascii_whitespace) {
                self.1 += 1;
            }
            self.0.get(self.1).copied()
        }
        fn sum(&mut self) -> Option<f64> {
            let mut v = self.product()?;
            while let Some(c @ (b'+' | b'-')) = self.peek() {
                self.1 += 1;
                let w = self.product()?;
                v = if c == b'+' { v + w } else { v - w };
            }
            Some(v)
        }
        fn product(&mut self) -> Option<f64> {
            let mut v = self.one(0)?;
            while let Some(c @ (b'*' | b'/')) = self.peek() {
                self.1 += 1;
                let w = self.one(0)?;
                v = if c == b'*' { v * w } else { v / w };
            }
            Some(v)
        }
        fn one(&mut self, deep: u8) -> Option<f64> {
            /// Nobody writes more signs or brackets in each other than this.
            const DEEPEST: u8 = 30;
            if deep > DEEPEST {
                return None;
            }
            match self.peek()? {
                b'-' => { self.1 += 1; self.one(deep + 1).map(|v| -v) }
                b'(' => {
                    if self.0[..self.1].iter().filter(|c| **c == b'(').count() > DEEPEST as usize {
                        return None;
                    }
                    self.1 += 1;
                    let v = self.sum()?;
                    (self.peek() == Some(b')')).then(|| { self.1 += 1; v })
                }
                _ => {
                    let from = self.1;
                    while self.0.get(self.1).is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
                        self.1 += 1;
                    }
                    std::str::from_utf8(&self.0[from..self.1]).ok()?.parse().ok()
                }
            }
        }
    }
    let text = text.trim().replace(',', ".");
    let end = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '%' || c.is_whitespace()).to_string();
    let mut r = Read(end.as_bytes(), 0);
    let v = r.sum()?;
    (r.peek().is_none() && v.is_finite()).then_some(v)
}

/// What a number and a slider have in common: the value, its limits, and how it is written.
struct Value<'a> {
    with: Box<dyn FnMut(Option<f64>) -> f64 + 'a>,
    low: f64,
    high: f64,
    whole: bool,
    places: usize,
    end: String,
}

impl<'a> Value<'a> {
    fn new<N: Numeric>(v: &'a mut N, low: f64, high: f64) -> Self {
        Self { with: Box::new(move |new| { if let Some(n) = new { *v = N::from_f64(n); } v.to_f64() }), low, high, whole: N::INTEGRAL, places: 2, end: String::new() }
    }
    fn get(&mut self) -> f64 {
        (self.with)(None)
    }
    /// True if it is another one now.
    fn set(&mut self, v: f64) -> bool {
        let v = v.clamp(self.low, self.high);
        let v = if self.whole { v.round() } else { v };
        let was = self.get();
        (self.with)(Some(v)) != was
    }
    fn text(&mut self) -> String {
        let v = self.get();
        shown(v, self.whole, 0, self.places) + &self.end
    }
    /// While it is written into: the field, and whether it changed. None if nobody writes.
    fn write(&mut self, ui: &mut Ui, rect: Rect, r: &Response, begin: bool) -> Option<bool> {
        let id = r.id.with("write");
        if begin {
            let v = self.get();
            let text = shown(v, self.whole, 0, 4);
            let mut state = egui::text_edit::TextEditState::default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()))));
            state.store(ui.ctx(), id);
            ui.data_mut(|d| d.insert_temp(id, text));
            ui.memory_mut(|m| m.request_focus(id));
        }
        let mut text: String = ui.data(|d| d.get_temp(id))?;
        well(ui, rect, false, true);
        let field = egui::TextEdit::singleline(&mut text).id(id).font(FontId::proportional(WORDS)).frame(egui::Frame::NONE).margin(egui::Margin::ZERO).horizontal_align(Align::Center).vertical_align(Align::Center).desired_width(rect.width() - 8.0);
        let f = ui.put(rect.shrink2(vec2(4.0, 1.0)), field);
        let away = ui.input(|i| i.key_pressed(K::Escape));
        if f.lost_focus() || away || !f.has_focus() && !begin && !f.gained_focus() {
            ui.data_mut(|d| d.remove::<String>(id));
            return Some(!away && reckon(&text).is_some_and(|v| self.set(v)));
        }
        ui.data_mut(|d| d.insert_temp(id, text));
        Some(false)
    }
}

/// A number: pull it sideways, click its ends for a step, or click it and write. Shift is finer.
pub struct Number<'a> {
    v: Value<'a>,
    speed: f64,
    wide: f32,
    mark: Option<Color32>,
}

impl<'a> Number<'a> {
    pub fn new<N: Numeric>(v: &'a mut N) -> Self {
        Self { v: Value::new(v, N::MIN.to_f64(), N::MAX.to_f64()), speed: if N::INTEGRAL { 0.1 } else { 0.05 }, wide: 68.0, mark: None }
    }
    pub fn range<N: Numeric>(mut self, r: RangeInclusive<N>) -> Self {
        (self.v.low, self.v.high) = (r.start().to_f64(), r.end().to_f64());
        self
    }
    /// How much it changes for each point it is pulled.
    pub fn speed(mut self, s: impl Into<f64>) -> Self {
        self.speed = s.into();
        self
    }
    pub fn max_decimals(mut self, n: usize) -> Self {
        self.v.places = n;
        self
    }
    /// What stands behind it: its unit.
    pub fn suffix(mut self, s: impl ToString) -> Self {
        self.v.end = s.to_string();
        self
    }
    pub fn wide(mut self, w: f32) -> Self {
        self.wide = w;
        self
    }
    /// A stripe in this color at its left end: which direction it is.
    pub fn mark(mut self, c: Color32) -> Self {
        self.mark = Some(c);
        self
    }
}

impl Widget for Number<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        /// How wide its ends are, where a click is a step.
        const ENDS: f32 = 13.0;
        let (rect, mut r) = place(ui, self.wide, Sense::click_and_drag());
        let ends = rect.width() > 58.0;
        let side = r.hover_pos().filter(|_| ends).map_or(0, |p| if p.x < rect.left() + ENDS { -1 } else if p.x > rect.right() - ENDS { 1 } else { 0 });
        let mut changed = false;
        let step = if self.v.whole { 1.0 } else { (self.speed * 10.0).max(0.01) };
        if r.clicked() && side != 0 {
            let v = self.v.get();
            changed |= self.v.set(((v + side as f64 * step) / step * 1e6).round() / 1e6 * step);
        }
        let begin = r.clicked() && side == 0 || r.gained_focus();
        if let Some(new) = self.v.write(ui, rect, &r, begin) {
            if new || changed {
                r.mark_changed();
            }
            return r;
        }
        // (What is less than a step is kept until it is one.)
        let held = r.id.with("held");
        if r.drag_started() {
            let v = self.v.get();
            ui.data_mut(|d| d.insert_temp(held, v));
        }
        if r.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            let v = ui.data(|d| d.get_temp::<f64>(held)).unwrap_or_else(|| self.v.get());
            let v = (v + r.drag_delta().x as f64 * self.speed * fine).clamp(self.v.low, self.v.high);
            ui.data_mut(|d| d.insert_temp(held, v));
            let round = 10f64.powi(self.v.places as i32);
            changed |= self.v.set((v * round).round() / round);
        }
        if ui.is_rect_visible(rect) {
            let over = is_over(&r);
            well(ui, rect, over, r.dragged());
            if let Some(c) = self.mark {
                // (Fills the round left end.)
                const BAND: f32 = 4.0;
                let band = Rect::from_min_size(rect.min, vec2(BAND, rect.height()));
                ui.painter().with_clip_rect(band.intersect(ui.clip_rect())).rect_filled(rect, ROUND, c);
            }
            if over && ends && !r.dragged() {
                for (at, icon, on) in [(rect.left() + ENDS * 0.5 + 1.0, Icon::Left, side < 0), (rect.right() - ENDS * 0.5 - 1.0, Icon::Right, side > 0)] {
                    icons::draw(ui.painter(), icon, pos2(at, rect.center().y), 10.0, if on { HOT } else { DIM });
                }
            }
            let text = self.v.text();
            let g = with_unit(ui, &text, &self.v.end, rect.width() - 8.0);
            let shift = if self.mark.is_some() { 2.0 } else { 0.0 };
            ui.painter().galley(rect.center() + vec2(shift, 0.0) - g.size() * 0.5, g, INK);
        }
        if changed {
            r.mark_changed();
        }
        r.on_hover_and_drag_cursor(if side != 0 { CursorIcon::PointingHand } else { CursorIcon::ResizeHorizontal })
    }
}

/// A number between two ends, as a bar that fills. Pull it, or click twice and write.
pub struct Slide<'a> {
    v: Value<'a>,
    step: f64,
    log: bool,
    bare: bool,
    wide: Option<f32>,
}

/// How much more room the small end gets where a slider begins at nothing.
const BEND: f64 = 2.2;

impl<'a> Slide<'a> {
    pub fn new<N: Numeric>(v: &'a mut N, r: RangeInclusive<N>) -> Self {
        Self { v: Value::new(v, r.start().to_f64(), r.end().to_f64()), step: 0.0, log: false, bare: false, wide: None }
    }
    pub fn step_by(mut self, s: f64) -> Self {
        self.step = s;
        self
    }
    pub fn max_decimals(mut self, n: usize) -> Self {
        self.v.places = n;
        self
    }
    /// The small end gets more room.
    pub fn logarithmic(mut self, on: bool) -> Self {
        self.log = on && self.v.low >= 0.0;
        self
    }
    pub fn suffix(mut self, s: impl ToString) -> Self {
        self.v.end = s.to_string();
        self
    }
    pub fn wide(mut self, w: f32) -> Self {
        self.wide = Some(w);
        self
    }
    /// Without its number.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
    fn share(&self, v: f64) -> f32 {
        let (l, h) = (self.v.low, self.v.high);
        if h <= l {
            return 0.0;
        }
        let k = (v - l) / (h - l);
        (if !self.log { k } else if l > 0.0 { (v.max(l) / l).ln() / (h / l).ln() } else { k.max(0.0).powf(1.0 / BEND) }).clamp(0.0, 1.0) as f32
    }
    /// What stands so far along it, from 0 to 1.
    fn at(&self, k: f64) -> f64 {
        let (l, h) = (self.v.low, self.v.high);
        if !self.log { l + (h - l) * k } else if l > 0.0 { l * (h / l).powf(k) } else { h * k.powf(BEND) }
    }
}

impl Widget for Slide<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        /// The widest it gets by itself, and the room its number has.
        const WIDE: f32 = 200.0;
        const NUMBER: f32 = 58.0;
        /// Narrower than this the number stands on the bar, or there would be nothing to pull.
        const ROOMY: f32 = 128.0;
        /// The rail, the knob on it, and the light around a knob under the hand.
        const RAIL: f32 = 4.0;
        const KNOB: f32 = 6.5;
        const HALO: f32 = 5.0;
        let wide = self.wide.unwrap_or_else(|| ui.available_width().clamp(60.0, WIDE));
        let (rect, mut r) = place(ui, wide, Sense::click_and_drag());
        let apart = !self.bare && rect.width() >= ROOMY;
        let field = Rect::from_min_max(pos2(rect.right() - NUMBER, rect.top()), rect.max);
        // The number has a place of its own: there one click is enough to write.
        let hold = apart.then(|| ui.interact(field, r.id.with("number"), Sense::click()));
        let begin = r.double_clicked() || r.gained_focus() || hold.as_ref().is_some_and(Response::clicked);
        let on = if apart { field } else { rect };
        let written = self.v.write(ui, on, &r, begin);
        if written == Some(true) {
            r.mark_changed();
        }
        if written.is_some() && !apart {
            return r;
        }
        let run = if apart { Rect::from_min_max(rect.min, pos2(field.left() - 9.0, rect.bottom())) } else { rect };
        let (low, high) = (run.left() + KNOB, run.right() - KNOB);
        let mut changed = false;
        if let Some(p) = r.interact_pointer_pos().filter(|_| r.dragged() || r.is_pointer_button_down_on()) {
            let k = ((p.x - low) / (high - low).max(1.0)).clamp(0.0, 1.0) as f64;
            let v = self.at(k);
            let step = if self.step > 0.0 { self.step } else { 10f64.powi(-(self.v.places as i32)) };
            changed = self.v.set(if self.v.whole { v } else { ((v / step).round() * step * 1e6).round() / 1e6 });
        }
        if ui.is_rect_visible(rect) {
            let over = ui.ctx().animate_bool_with_time(r.id.with("over"), is_over(&r), QUICK);
            let p = ui.painter();
            let k = { let v = self.v.get(); self.share(v) };
            let x = egui::lerp(low..=high, k);
            let y = rect.center().y;
            let live = ui.is_enabled();
            let (cold, hot) = if live { (theme::EMBER, HOT) } else { (EDGE, FAINT) };
            // It is filled from nothing: where that is in the middle, from there.
            let zero = if self.v.low < 0.0 && self.v.high > 0.0 { egui::lerp(low..=high, self.share(0.0)) } else { run.left() };
            if self.bare || apart {
                let rail = Rect::from_min_max(pos2(run.left(), y - RAIL * 0.5), pos2(run.right(), y + RAIL * 0.5));
                p.rect(rail.expand(1.0), RAIL, WELL, Stroke::new(1.0, EDGE.lerp_to_gamma(theme::EDGE_OVER, over)), StrokeKind::Inside);
                let full = Rect::from_x_y_ranges(zero.min(x)..=zero.max(x), rail.y_range());
                let (a, b) = if x < zero { (hot, cold) } else { (cold, hot) };
                shade(p, full, RAIL * 0.5, a, b, false);
                if zero > run.left() {
                    p.vline(zero, y - 6.0..=y + 6.0, Stroke::new(1.0, DIM));
                }
                if over > 0.0 {
                    p.circle_filled(pos2(x, y), KNOB + HALO * over, HOT.gamma_multiply(0.20));
                }
                p.circle_filled(pos2(x, y + 1.0), KNOB + 0.5, Color32::from_black_alpha(110));
                p.circle_filled(pos2(x, y), KNOB, if live { SOFT.lerp_to_gamma(Color32::WHITE, 0.45 + 0.55 * over) } else { DIM });
                p.circle_filled(pos2(x, y), KNOB - 4.0, hot);
            } else {
                p.rect_filled(rect, ROUND, WELL);
                let x = rect.left() + rect.width() * k;
                let bar = Rect::from_min_max(rect.min, pos2(x, rect.bottom()));
                let c = |k: f32| WELL.lerp_to_gamma(hot, k + 0.1 * over);
                shade(&p.with_clip_rect(bar.intersect(ui.clip_rect())), rect, ROUND, c(0.18), c(0.42), false);
                p.rect_stroke(rect, ROUND, Stroke::new(1.0, EDGE.lerp_to_gamma(theme::EDGE_OVER, over)), StrokeKind::Inside);
            }
            if !self.bare && written.is_none() {
                let text = self.v.text();
                let g = with_unit(ui, &text, &self.v.end, on.width() - 8.0);
                if let Some(hold) = &hold {
                    well(ui, field, is_over(hold), false);
                }
                ui.painter().galley(on.center() - g.size() * 0.5, g, INK);
            }
        }
        if let Some(hold) = hold {
            hold.on_hover_cursor(CursorIcon::Text);
        }
        if changed {
            r.mark_changed();
        }
        r.on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal)
    }
}

// ---- Choosing ----

/// What opens under a control, a little apart from it.
pub fn popup(r: &Response) -> egui::Popup<'_> {
    egui::Popup::menu(r).gap(4.0)
}

/// One of a list that opens: what is chosen, and a small arrow.
pub struct Pick {
    id: Id,
    text: String,
    wide: Option<f32>,
}

impl Pick {
    pub fn new(salt: &str) -> Self {
        Self { id: Id::new(salt), text: String::new(), wide: None }
    }
    /// What is chosen now.
    pub fn now(mut self, t: impl Into<String>) -> Self {
        self.text = t.into();
        self
    }
    pub fn wide(mut self, w: f32) -> Self {
        self.wide = Some(w);
        self
    }
    /// Draws it. `add` fills the list, with [`option`] and [`option_of`].
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut Ui)) -> Response {
        const LIST: f32 = 340.0;
        let wide = self.wide.unwrap_or_else(|| ui.available_width().clamp(60.0, 190.0)).max(44.0);
        let (rect, r) = ui.push_id(self.id, |ui| place(ui, wide, Sense::click())).inner;
        let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
        if ui.is_rect_visible(rect) {
            let over = is_over(&r) || open;
            let k = ui.ctx().animate_bool_with_time(r.id.with("over"), over, QUICK);
            plate(ui.painter(), rect, k, is_down(&r));
            if open {
                ui.painter().rect_stroke(rect, ROUND, Stroke::new(1.0, HOT), StrokeKind::Inside);
            }
            let color = if self.text == "none" { DIM } else { INK };
            let g = words(ui, &self.text, FontId::proportional(WORDS), color, rect.width() - 30.0);
            ui.painter().galley(pos2(rect.left() + 9.0, rect.center().y - g.size().y * 0.5), g, INK);
            // An arrow up and one down: there are others on both sides of this one.
            let c = DIM.lerp_to_gamma(HOT, k);
            for up in [-1.0, 1.0] {
                let tip = pos2(rect.right() - 12.0, rect.center().y + up * 5.0);
                ui.painter().add(Shape::line(vec![tip + vec2(-3.0, -3.0 * up), tip, tip + vec2(3.0, -3.0 * up)], Stroke::new(1.5, c)));
            }
        }
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, &self.text));
        popup(&r).width(rect.width()).show(|ui| {
            ui.set_min_width((rect.width() - 12.0).max(110.0));
            egui::ScrollArea::vertical().max_height(LIST).show(ui, add);
        });
        r
    }
}

/// How an entry of a list is drawn.
pub struct Entry<'a> {
    pub on: bool,
    pub icon: Option<(Icon, Color32)>,
    pub text: &'a str,
    /// Small and dim at the right end: a key, or a word more.
    pub right: &'a str,
    pub tall: f32,
    pub sense: Sense,
    /// How far in its words begin.
    pub inset: f32,
    /// A tick at its end: it is the one of a list that opened.
    pub check: bool,
}

impl<'a> Entry<'a> {
    pub fn new(on: bool, text: &'a str) -> Self {
        Self { on, icon: None, text, right: "", tall: TALL, sense: Sense::click(), inset: 10.0, check: false }
    }
    #[allow(dead_code)]
    pub fn icon(mut self, i: Icon, c: Color32) -> Self {
        self.icon = Some((i, c));
        self
    }
    pub fn right(mut self, t: &'a str) -> Self {
        self.right = t;
        self
    }
    pub fn drags(mut self) -> Self {
        self.sense = Sense::click_and_drag();
        self
    }
    /// Room for a picture that whoever asks draws there.
    pub fn inset(mut self, by: f32) -> Self {
        self.inset = by;
        self
    }
    /// Over the whole width there is.
    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), self.tall), self.sense);
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), self.on, self.text));
        if !ui.is_rect_visible(rect) {
            return r;
        }
        let over = is_over(&r);
        let k = ui.ctx().animate_bool_with_time(r.id.with("over"), over, QUICK);
        if self.on {
            glow(ui.painter(), rect, ROUND, 0.06 * k);
            let bar = Rect::from_min_size(rect.min, vec2(3.0, rect.height()));
            ui.painter().with_clip_rect(bar.intersect(ui.clip_rect())).rect_filled(rect, ROUND, HOT);
        } else if k > 0.0 {
            ui.painter().rect_filled(rect, ROUND, if is_down(&r) { LIT } else { OVER.gamma_multiply(0.7 * k) });
        }
        let ink = if self.on || over { INK } else { SOFT.lerp_to_gamma(INK, k) };
        let mut x = rect.left() + self.inset;
        if let Some((icon, c)) = self.icon {
            icons::draw(ui.painter(), icon, pos2(x + 7.5, rect.center().y), 15.0, c);
            x += 23.0;
        }
        let mut end = rect.right() - 9.0;
        if self.check {
            end -= 13.0;
            icons::draw(ui.painter(), Icon::Check, pos2(end + 7.0, rect.center().y), 14.0, HOT);
            end -= 6.0;
        }
        if !self.right.is_empty() {
            let g = words(ui, self.right, FontId::proportional(12.0), DIM, rect.width() * 0.5);
            end -= g.size().x;
            ui.painter().galley(pos2(end, rect.center().y - g.size().y * 0.5), g, DIM);
            end -= 8.0;
        }
        let g = words(ui, self.text, FontId::proportional(WORDS), ink, end - x);
        ui.painter().galley(pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
        r
    }
}

/// One entry of a [`Pick`].
pub fn option(ui: &mut Ui, on: bool, text: impl AsRef<str>) -> Response {
    let mut entry = Entry::new(on, text.as_ref());
    entry.check = on;
    let r = entry.show(ui);
    if r.clicked() {
        ui.close();
    }
    r
}
/// One that becomes the value.
pub fn option_of<T: PartialEq>(ui: &mut Ui, now: &mut T, new: T, text: impl AsRef<str>) {
    if option(ui, *now == new, text).clicked() {
        *now = new;
    }
}

/// What can be done, as a line of a menu. A key in brackets at its end is set apart.
pub fn act(ui: &mut Ui, text: impl AsRef<str>) -> Response {
    let (text, key) = keyed(text.as_ref());
    act_key(ui, text, key)
}
/// The same with its key.
pub fn act_key(ui: &mut Ui, text: impl AsRef<str>, key: impl AsRef<str>) -> Response {
    let (text, key) = (text.as_ref(), key.as_ref());
    // (As wide as the widest of its menu.)
    let long = |t: &str, s: f32| ui.painter().layout_no_wrap(t.to_string(), FontId::proportional(s), INK).size().x;
    let need = long(text, WORDS) + 18.0 + if key.is_empty() { 0.0 } else { long(key, 11.5) + 26.0 };
    // (The widest may come last: what it needed the time before counts for the first as well, or
    // their keys would not stand under each other.)
    let id = ui.id().with("widest");
    let widest = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0).max(need);
    ui.data_mut(|d| d.insert_temp(id, widest));
    ui.set_min_width(widest.max(ui.min_rect().width()));
    let r = Entry::new(false, text).right(key).show(ui);
    if r.clicked() {
        ui.close();
    }
    r
}
/// A line of a menu that opens another menu beside it.
pub fn more(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui)) {
    let r = Entry::new(false, text).show(ui);
    chevron(ui.painter(), r.rect.right_center() - vec2(12.0, 0.0), 0.0, if is_over(&r) { HOT } else { DIM });
    egui::containers::menu::SubMenu::new().show(ui, &r, add);
}
/// Words and the key in brackets behind them.
fn keyed(text: &str) -> (&str, &str) {
    match text.rfind('(') {
        Some(i) if text.ends_with(')') && text.len() - i < 22 && looks_like_keys(&text[i + 1..text.len() - 1]) => (text[..i].trim_end(), text[i + 1..text.len() - 1].trim()),
        _ => (text, ""),
    }
}
fn looks_like_keys(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && s.split(['+', ' ']).all(|w| w.is_empty() || w.chars().count() == 1 || matches!(w, "Ctrl" | "Shift" | "Alt" | "Del" | "Space" | "Home" | "End" | "Esc" | "Enter" | "Tab") || w.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok()))
}

/// A thin line between two groups of things.
pub fn rule(ui: &mut Ui) -> Response {
    let down = !ui.layout().is_horizontal();
    let size = if down { vec2(ui.available_width(), 9.0) } else { vec2(9.0, 18.0) };
    let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
    let s = Stroke::new(1.0, EDGE);
    if down { ui.painter().hline(rect.x_range(), rect.center().y, s) } else { ui.painter().vline(rect.center().x, rect.y_range(), s) };
    r
}

/// A line across the page.
pub fn rule_across(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, EDGE));
}

/// Words that lead somewhere.
pub fn link(ui: &mut Ui, text: impl AsRef<str>, color: Color32, font: FontId) -> Response {
    let g = ui.painter().layout(text.as_ref().to_string(), font, color, ui.available_width());
    let (rect, r) = ui.allocate_exact_size(g.size(), Sense::click());
    ui.painter().galley(rect.min, g, color);
    if r.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, color));
    }
    r.on_hover_cursor(CursorIcon::PointingHand)
}

// ---- Fields ----

/// One line to write in.
pub struct Line<'t> {
    text: &'t mut String,
    hint: String,
    wide: Option<f32>,
    id: Option<Id>,
    find: bool,
    font: FontId,
    middle: bool,
}

impl<'t> Line<'t> {
    pub fn new(text: &'t mut String, hint: &str) -> Self {
        Self { text, hint: hint.into(), wide: None, id: None, find: false, font: FontId::proportional(WORDS), middle: false }
    }
    pub fn wide(mut self, w: f32) -> Self {
        self.wide = Some(w);
        self
    }
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
    pub fn font(mut self, f: FontId) -> Self {
        self.font = f;
        self
    }
    pub fn middle(mut self) -> Self {
        self.middle = true;
        self
    }
    /// For finding things: a glass before it, and a cross to empty it.
    pub fn finds(mut self) -> Self {
        self.find = true;
        self
    }
}

impl Widget for Line<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let filled = ui.layout().main_justify;
        let tall = if filled { ui.available_height() } else { TALL.max(self.font.size + 12.0) };
        let (rect, back) = ui.allocate_exact_size(vec2(self.wide.unwrap_or(f32::INFINITY).min(ui.available_width()), tall), Sense::hover());
        let id = self.id.unwrap_or_else(|| back.id.with("line"));
        let writes = ui.memory(|m| m.has_focus(id));
        well(ui, rect, back.contains_pointer(), writes);
        let mut inner = rect.shrink2(vec2(9.0, 2.0));
        if self.find {
            icons::draw(ui.painter(), Icon::Find, pos2(rect.left() + 15.0, rect.center().y), 14.0, if writes { HOT } else { DIM });
            inner.min.x += 18.0;
            if !self.text.is_empty() {
                let x = Rect::from_center_size(pos2(rect.right() - 13.0, rect.center().y), Vec2::splat(18.0));
                let c = ui.interact(x, id.with("empty"), Sense::click());
                ui.painter().circle_filled(x.center(), 8.0, if is_over(&c) { theme::EDGE_OVER } else { PLATE });
                icons::draw(ui.painter(), Icon::Cross, x.center(), 9.0, if is_over(&c) { INK } else { SOFT });
                if c.clicked() {
                    self.text.clear();
                }
                inner.max.x -= 14.0;
            }
        }
        let align = if self.middle { Align::Center } else { Align::Min };
        if self.text.is_empty() && !self.hint.is_empty() {
            let g = words(ui, &self.hint, self.font.clone(), FAINT, inner.width());
            let x = if self.middle { inner.center().x - g.size().x * 0.5 } else { inner.left() };
            ui.painter().galley(pos2(x, rect.center().y - g.size().y * 0.5), g, FAINT);
        }
        let field = egui::TextEdit::singleline(self.text).id(id).font(self.font).frame(egui::Frame::NONE).margin(egui::Margin::ZERO).horizontal_align(align).vertical_align(Align::Center).desired_width(inner.width());
        // (Not put into this ui, which would then go on from the end of the letters and not of
        // the field.)
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)));
        inside.add(field)
    }
}

/// Several lines to write in, growing with what is written.
pub fn lines(ui: &mut Ui, text: &mut String) -> Response {
    let r = egui::Frame::new().fill(WELL).stroke(Stroke::new(1.0, EDGE)).corner_radius(ROUND as u8).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| ui.add(egui::TextEdit::multiline(text).desired_rows(1).desired_width(f32::INFINITY).frame(egui::Frame::NONE).margin(egui::Margin::ZERO)));
    if r.inner.has_focus() {
        ui.painter().rect_stroke(r.response.rect, ROUND, Stroke::new(1.5, HOT), StrokeKind::Inside);
    }
    r.inner
}

// ---- Color ----

/// Colors that go well with each other, to begin with.
const READY: [u32; 16] = [0xf4f1e8, 0x9aa1b0, 0x4a5060, 0x15171e, 0xd8504a, 0xf08a3c, 0xf5c84a, 0x8fce5a, 0x3f9a4c, 0x4ac8b8, 0x4a9ae8, 0x4458c0, 0x8a58d0, 0xe070b8, 0x9a6a42, 0xdcb98a];

/// A color: a plate of it that opens a field of all of them. True if it was changed.
pub fn color(ui: &mut Ui, c: &mut glam::Vec3) -> bool {
    /// How wide its plate is.
    const PLATE_WIDE: f32 = 52.0;
    /// The field of shades, and the bar of colors under it.
    const FIELD: Vec2 = Vec2::new(210.0, 140.0);
    const BAR: f32 = 16.0;
    let (rect, r) = place(ui, PLATE_WIDE, Sense::click());
    let now = theme::paint(*c);
    // A dark rim and a light one in it: every color stands apart from the panel, dark or light.
    let k = ui.ctx().animate_bool_with_time(r.id.with("over"), is_over(&r), QUICK);
    ui.painter().rect_filled(rect, ROUND, theme::EDGE_OVER.lerp_to_gamma(HOT, k));
    ui.painter().rect_filled(rect.shrink(1.0), ROUND - 1.0, WELL);
    shade(ui.painter(), rect.shrink(3.0), ROUND - 3.0, now.lerp_to_gamma(Color32::WHITE, 0.10), now, true);
    let mut changed = false;
    popup(&r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(FIELD.x);
        // (Gray has no color of its own: what it was is kept while this is open.)
        let id = r.id.with("hue");
        let mut hsv = egui::ecolor::Hsva::from(now);
        let was: Option<(f32, f32)> = ui.data(|d| d.get_temp(id));
        if let Some((h, s)) = was {
            if hsv.s < 0.01 || hsv.v < 0.01 {
                hsv.h = h;
            }
            if hsv.v < 0.01 {
                hsv.s = s;
            }
        }
        // As the eye has it: even steps on the screen are even steps here.
        let mut v = egui::ecolor::HsvaGamma::from(hsv);
        let before = (v.h, v.s, v.v);
        let (f, fr) = ui.allocate_exact_size(FIELD, Sense::click_and_drag());
        let pure: Color32 = egui::ecolor::HsvaGamma { h: v.h, s: 1.0, v: 1.0, a: 1.0 }.into();
        gradient(ui, f, [Color32::WHITE, pure, pure, Color32::WHITE]);
        gradient(ui, f, [Color32::TRANSPARENT, Color32::TRANSPARENT, Color32::BLACK, Color32::BLACK]);
        round_off(ui, f);
        if let Some(p) = fr.interact_pointer_pos() {
            v.s = ((p.x - f.left()) / f.width()).clamp(0.0, 1.0);
            v.v = 1.0 - ((p.y - f.top()) / f.height()).clamp(0.0, 1.0);
        }
        let dot = pos2(f.left() + v.s * f.width(), f.top() + (1.0 - v.v) * f.height());
        ui.painter().circle(dot, 6.0, v, Stroke::new(2.0, Color32::WHITE));
        ui.painter().circle_stroke(dot, 7.5, Stroke::new(1.0, Color32::BLACK));
        ui.add_space(4.0);
        let (b, br) = ui.allocate_exact_size(vec2(FIELD.x, BAR), Sense::click_and_drag());
        for i in 0..6 {
            let hue = |i: usize| Color32::from(egui::ecolor::HsvaGamma { h: i as f32 / 6.0, s: 1.0, v: 1.0, a: 1.0 });
            let w = b.width() / 6.0;
            gradient(ui, Rect::from_min_size(b.min + vec2(i as f32 * w, 0.0), vec2(w, BAR)), [hue(i), hue(i + 1), hue(i + 1), hue(i)]);
        }
        round_off(ui, b);
        if let Some(p) = br.interact_pointer_pos() {
            v.h = ((p.x - b.left()) / b.width()).clamp(0.0, 0.999);
        }
        let x = b.left() + v.h * b.width();
        ui.painter().rect(Rect::from_center_size(pos2(x, b.center().y), vec2(6.0, BAR + 4.0)), 3.0, pure, Stroke::new(2.0, Color32::WHITE), StrokeKind::Inside);
        let mut new = None;
        if (v.h, v.s, v.v) != before {
            let c: Color32 = v.into();
            new = Some(c);
            ui.data_mut(|d| d.insert_temp(id, (v.h, v.s)));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for c in READY {
                let c = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
                let (q, qr) = ui.allocate_exact_size(vec2(22.7, 18.0), Sense::click());
                ui.painter().rect(q, 3.0, c, Stroke::new(1.0, if qr.hovered() || c == now { Color32::WHITE } else { EDGE }), StrokeKind::Inside);
                if qr.clicked() {
                    new = Some(c);
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            let hold = r.id.with("hex");
            let written = ui.memory(|m| m.has_focus(hold));
            let hex = format!("#{:02x}{:02x}{:02x}", now.r(), now.g(), now.b());
            let mut text = if written { ui.data(|d| d.get_temp(hold)).unwrap_or(hex) } else { hex };
            if ui.add(Line::new(&mut text, "#rrggbb").wide(92.0).id(hold)).changed()
                && let Ok(n) = u32::from_str_radix(text.trim().trim_start_matches('#'), 16)
                && text.trim().trim_start_matches('#').len() == 6
            {
                new = Some(Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
            }
            ui.data_mut(|d| d.insert_temp(hold, text));
            let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::hover());
            ui.painter().rect_filled(q, ROUND, now);
        });
        if let Some(n) = new.filter(|n| *n != now) {
            *c = glam::Vec3::new(n.r() as f32, n.g() as f32, n.b() as f32) / 255.0;
            changed = true;
        }
    });
    changed
}

/// Makes the corners of a field of colors round: covers them with the ground it lies on.
fn round_off(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(rect, 5.0, Stroke::new(3.0, theme::CARD), StrokeKind::Outside);
}
/// A plate whose corners have a color each: left top, right top, right bottom, left bottom.
fn gradient(ui: &Ui, r: Rect, c: [Color32; 4]) {
    let mut m = Mesh::default();
    for (p, c) in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()].into_iter().zip(c) {
        m.colored_vertex(p, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(m));
}

// ---- Over everything ----

/// Small words that come up when one points at something.
pub trait Tip {
    /// What it does; a key in brackets at the end is drawn as one.
    fn tip(self, text: impl Into<String>) -> Self;
}
impl Tip for Response {
    fn tip(self, text: impl Into<String>) -> Self {
        /// Wider than this it goes on in the next line.
        const WIDE: f32 = 290.0;
        let text = text.into();
        self.on_hover_ui(move |ui| {
            ui.set_max_width(WIDE);
            let (words, key) = keyed(&text);
            if !words.is_empty() {
                ui.label(egui::RichText::new(words).color(INK).size(13.0));
            }
            if !key.is_empty() {
                caps(ui, key);
            }
        })
    }
}

/// Keys as they look on a keyboard.
pub fn caps(ui: &mut Ui, keys: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for k in keys.split(['+', ' ']).filter(|k| !k.is_empty()) {
            let g = ui.painter().layout_no_wrap(k.to_string(), FontId::proportional(12.0), INK);
            let (rect, _) = ui.allocate_exact_size(vec2((g.size().x + 11.0).max(20.0), 20.0), Sense::hover());
            // (The side of the key shows under its top.)
            ui.painter().rect_filled(rect, 5.0, theme::EDGE_OVER);
            let top = Rect::from_min_max(rect.min + vec2(1.0, 1.0), rect.max - vec2(1.0, 3.0));
            shade(ui.painter(), top, 4.0, OVER, PLATE, true);
            ui.painter().galley(top.center() - g.size() * 0.5, g, INK);
        }
    });
}

/// The ground of what lies over everything else.
pub fn card() -> egui::Frame {
    egui::Frame::new().fill(theme::CARD).stroke(Stroke::new(1.0, theme::EDGE_OVER)).corner_radius(10).inner_margin(egui::Margin::same(14)).shadow(egui::Shadow { offset: [0, 10], blur: 28, spread: 2, color: Color32::from_black_alpha(120) })
}

/// A sheet over the view, with a heading, a cross to close it, and a place it can be pushed to.
pub fn sheet(ctx: &egui::Context, id: &str, title: &str, open: &mut bool, at: Pos2, wide: f32, add: impl FnOnce(&mut Ui)) -> Option<Response> {
    if !*open {
        return None;
    }
    let mut gone = false;
    let r = egui::Area::new(Id::new(id)).default_pos(at).constrain(true).movable(true).order(egui::Order::Middle).show(ctx, |ui| {
        card().show(ui, |ui| {
            ui.set_width(wide);
            let top = ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).font(heavy(15.0)).color(INK));
                ui.add_space(26.0);
            }).response.rect;
            ui.add_space(4.0);
            add(ui);
            let x = Rect::from_center_size(pos2(ui.min_rect().right() - 9.0, top.center().y), Vec2::splat(22.0));
            let c = ui.interact(x, ui.id().with("close"), Sense::click());
            if c.hovered() {
                ui.painter().rect_filled(x, ROUND, OVER);
            }
            icons::draw(ui.painter(), Icon::Cross, x.center(), 12.0, if c.hovered() { INK } else { SOFT });
            gone = c.clicked();
        });
    });
    if gone {
        *open = false;
    }
    Some(r.response)
}

/// Something goes on, and nobody knows how long.
pub fn busy(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    let from = ui.input(|i| i.time) as f32 * 5.0;
    // A ring with a tail that fades.
    const PARTS: usize = 24;
    ui.painter().circle_stroke(rect.center(), 7.5, Stroke::new(2.5, OVER));
    for i in 0..PARTS {
        let at = |i: usize| rect.center() + Vec2::angled(from + i as f32 / PARTS as f32 * 4.6) * 7.5;
        let k = (i + 1) as f32 / PARTS as f32;
        ui.painter().line_segment([at(i), at(i + 1)], Stroke::new(2.5, theme::EMBER.lerp_to_gamma(HOT, k.sqrt()).gamma_multiply(k.sqrt())));
    }
    ui.painter().circle_filled(rect.center() + Vec2::angled(from + 4.6) * 7.5, 1.6, Color32::WHITE);
    ui.ctx().request_repaint();
}

/// How far something is, from 0 to 1.
pub fn progress(ui: &mut Ui, share: f32, wide: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(wide, 8.0), Sense::hover());
    ui.painter().rect(rect, 4.0, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    let full = Rect::from_min_size(rect.min, vec2((rect.width() * share.clamp(0.0, 1.0)).max(8.0), 8.0)).shrink(1.0);
    shade(ui.painter(), full, 3.0, theme::EMBER, HOT, false);
    shine(ui.painter(), full, 3.0, Color32::WHITE.gamma_multiply(0.3));
}

/// A tool of the rail at the left edge: a picture with its name under it.
pub fn rail(ui: &mut Ui, on: bool, icon: Icon, text: &str) -> Response {
    /// How large it is, and its picture.
    const SIZE: Vec2 = Vec2::new(60.0, 50.0);
    const PICTURE: f32 = 20.0;
    let (rect, r) = ui.allocate_exact_size(SIZE, Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, text));
    let over = is_over(&r);
    let k = ui.ctx().animate_bool_with_time(r.id.with("over"), over, QUICK);
    let lit = ui.ctx().animate_bool_with_time(r.id.with("on"), on, QUICK * 1.5);
    ui.painter().rect_filled(rect.shrink(1.0), 8.0, OVER.gamma_multiply(0.6 * k * (1.0 - lit)));
    if lit > 0.0 {
        let c = |k: f32| theme::PANEL.lerp_to_gamma(HOT, k * lit);
        shade(ui.painter(), rect.shrink(1.0), 8.0, c(0.30), c(0.10), false);
        // (Grows from its middle.)
        let tall = (rect.height() - 20.0) * lit;
        ui.painter().rect_filled(Rect::from_center_size(rect.left_center() + vec2(1.5, 0.0), vec2(3.0, tall)), 1.5, HOT);
    }
    let ink = if on { HOT } else if over { INK } else { SOFT };
    icons::draw(ui.painter(), icon, rect.center_top() + vec2(0.0, 17.0), PICTURE, ink);
    ui.painter().text(rect.center_bottom() - vec2(0.0, 10.0), Align2::CENTER_CENTER, text, FontId::proportional(12.0), if on { INK } else { ink });
    r
}

/// Two or more that belong together in one plate; gives which was pressed.
pub fn segments(ui: &mut Ui, now: usize, names: &[&str]) -> Option<usize> {
    let mut new = None;
    let galleys: Vec<_> = names.iter().map(|n| ui.painter().layout_no_wrap((*n).to_string(), FontId::proportional(14.0), Color32::PLACEHOLDER)).collect();
    let wide: f32 = galleys.iter().map(|g| g.size().x + 22.0).sum();
    let (rect, r) = ui.allocate_exact_size(vec2(wide + 4.0, TALL), Sense::hover());
    ui.painter().rect(rect, ROUND, WELL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    // What is on slides from one to the next.
    let from: f32 = galleys.iter().take(now).map(|g| g.size().x + 22.0).sum();
    let left = ui.ctx().animate_value_with_time(r.id.with("left"), from, QUICK * 1.5);
    let long = ui.ctx().animate_value_with_time(r.id.with("wide"), galleys.get(now).map_or(0.0, |g| g.size().x + 22.0), QUICK * 1.5);
    let thumb = Rect::from_min_size(rect.min + vec2(2.0 + left, 2.0), vec2(long, TALL - 4.0));
    if long > 0.0 {
        glow(ui.painter(), thumb, ROUND - 1.0, 0.0);
        ui.painter().rect_stroke(thumb, ROUND - 1.0, Stroke::new(1.0, HOT.gamma_multiply(0.45)), StrokeKind::Inside);
    }
    let mut x = rect.left() + 2.0;
    let many = galleys.len();
    for (i, g) in galleys.into_iter().enumerate() {
        let q = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(g.size().x + 22.0, TALL - 4.0));
        let s = ui.interact(q, r.id.with(i), Sense::click());
        let over = is_over(&s);
        if i != now && over {
            ui.painter().rect_filled(q, ROUND - 1.0, PLATE);
        }
        if i > 0 && i != now && i != now + 1 && i < many {
            ui.painter().vline(q.left(), q.shrink(5.0).y_range(), Stroke::new(1.0, EDGE));
        }
        let ink = if i == now { HOT } else if over { INK } else { SOFT };
        ui.painter().galley(q.center() - g.size() * 0.5, g, ink);
        if s.clicked() {
            new = Some(i);
        }
        x = q.right();
    }
    new
}

/// What stands where there is nothing yet: a picture, what it is, and what to do.
pub fn nothing(ui: &mut Ui, icon: Icon, title: &str, about: &str) {
    ui.add_space((ui.available_height() * 0.36 - 30.0).max(10.0));
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
        ui.painter().circle(rect.center(), 32.0, BASE, Stroke::new(1.0, EDGE));
        icons::draw(ui.painter(), icon, rect.center(), 26.0, DIM);
        ui.add_space(8.0);
        ui.label(egui::RichText::new(title).font(heavy(16.0)).color(INK));
        ui.label(egui::RichText::new(about).color(DIM).size(14.0));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slider_gives_back_what_it_shows() {
        let mut v = 0.0f32;
        for (low, high, log) in [(20.0, 8000.0, true), (0.0, 3.0, true), (-24.0, 24.0, false)] {
            let s = Slide::new(&mut v, low..=high).logarithmic(log);
            for k in [0.0, 0.3, 1.0] {
                assert!((s.share(s.at(k)) as f64 - k).abs() < 1e-4, "{low} {high} {k}");
            }
        }
    }

    #[test]
    fn sums_can_be_written_into_numbers() {
        assert_eq!(reckon("12.5"), Some(12.5));
        assert_eq!(reckon(" 2*(3 + 1,5) "), Some(9.0));
        assert_eq!(reckon("-4/8"), Some(-0.5));
        assert_eq!(reckon("90 deg"), Some(90.0));
        for bad in ["", "abc", "1/0", "2*(3", "1 2", &"(".repeat(5_000), &"-".repeat(5_000)] {
            assert_eq!(reckon(bad), None, "{:.20}", bad);
        }
    }

    #[test]
    fn numbers_are_as_short_as_they_can_be() {
        assert_eq!(shown(1.0, false, 0, 2), "1");
        assert_eq!(shown(0.25, false, 0, 2), "0.25");
        assert_eq!(shown(-0.001, false, 0, 2), "0");
        assert_eq!(shown(1200.0, true, 0, 2), "1200");
    }

    #[test]
    fn a_key_at_the_end_is_told_from_other_words() {
        assert_eq!(keyed("Save (Ctrl+S)"), ("Save", "Ctrl+S"));
        assert_eq!(keyed("Plays it (F5)"), ("Plays it", "F5"));
        assert_eq!(keyed("How wide (in metres)"), ("How wide (in metres)", ""));
    }

    /// Every control of the desk is one of its own. Whoever adds one of egui's by habit
    /// finds out here.
    #[test]
    fn no_control_is_one_of_eguis_own() {
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desk");
        let stock = ["egui::Button", "egui::Slider", "egui::DragValue", "egui::ComboBox", "egui::Window", "egui::ProgressBar", "egui::CollapsingHeader", "egui::Checkbox", "ui.button(", "ui.small_button(", "ui.checkbox(", "ui.radio", "ui.text_edit", "ui.menu_button(", "ui.separator(", "ui.spinner(", "ui.link(", "ui.collapsing(", "ui.color_edit", ".on_hover_text(", ".selectable_label(", ".selectable_value("];
        for file in std::fs::read_dir(here).expect("the desk's folder").flatten() {
            let name = file.file_name();
            if name == "parts.rs" {
                continue;
            }
            let text = std::fs::read_to_string(file.path()).expect("source");
            for s in stock {
                assert!(!text.contains(s), "{name:?} has {s}");
            }
            // (The text of a script is the one large field, and no line to fill in.)
            assert!(name == "code.rs" || !text.contains("egui::TextEdit::"), "{name:?} has a plain text field");
        }
    }
}
