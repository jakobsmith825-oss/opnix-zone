//! Small pictures of things to choose from: ready parts, forms, stuffs and whole models. They are
//! drawn once, one a frame, so that opening a box full of them does not make anybody wait.

use super::parts::{self, Tip};
use super::theme;
use crate::snap;
use bevy_egui::egui::{self, Color32, ColorImage, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextureHandle, TextureId, pos2, vec2};
use gos_core::{assets::Form, kit, model::Model};
use std::collections::HashMap;

/// The pictures made so far.
#[derive(Default)]
pub struct Boxes {
    made: HashMap<String, (Option<Model>, TextureHandle)>,
    /// The pass in which the last one was made.
    last: Option<u64>,
}

/// How many pixels wide a picture is made.
const SIDE: usize = 96;
/// How large a ready part, a form, a stuff and a whole model are shown, in points.
const PART: f32 = 62.0;
const FORM: f32 = 28.0;
const STUFF: f32 = 21.0;
const WHOLE: f32 = 94.0;

fn whole() -> Rect {
    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0))
}

impl Boxes {
    fn picture(&mut self, ctx: &egui::Context, key: &str, of: Option<&Model>, side: usize, make: impl FnOnce() -> Vec<[u8; 4]>) -> Option<TextureId> {
        let known = self.made.get(key);
        if let Some((was, t)) = known && was.as_ref() == of {
            return Some(t.id());
        }
        let old = known.map(|k| k.1.id());
        let pass = ctx.cumulative_pass_nr();
        // (One a frame, and none of something while the hand is changing it. The others show what
        // they had until it is their turn.)
        if self.last == Some(pass) || old.is_some() && ctx.input(|i| i.pointer.any_down()) {
            ctx.request_repaint();
            return old;
        }
        self.last = Some(pass);
        let bytes: Vec<u8> = make().into_iter().flatten().collect();
        let t = ctx.load_texture(key, ColorImage::from_rgba_unmultiplied([side, side], &bytes), egui::TextureOptions::LINEAR);
        let id = t.id();
        self.made.insert(key.into(), (of.cloned(), t));
        Some(id)
    }

    /// A plate with a picture on it.
    fn plate(ui: &mut egui::Ui, side: f32, on: bool, picture: Option<TextureId>, name: &str) -> Response {
        /// The letters of its name, and the room they take, in points.
        const LETTERS: f32 = 10.0;
        let room = if name.is_empty() { 0.0 } else { LETTERS + 4.0 };
        let (rect, r) = ui.allocate_exact_size(vec2(side, side + room), Sense::click_and_drag());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            if on { parts::glow(p, rect, theme::ROUND, 0.0) } else { parts::plate(p, rect, r.hovered() as u8 as f32, false) }
            if on || r.hovered() {
                p.rect_stroke(rect, theme::ROUND, Stroke::new(1.5, theme::HOT), StrokeKind::Inside);
            }
            if let Some(t) = picture {
                p.image(t, Rect::from_min_size(rect.min, vec2(side, side)).shrink(2.0), whole(), Color32::WHITE);
            }
            if !name.is_empty() {
                let g = p.layout_no_wrap(theme::nice(name), egui::FontId::proportional(LETTERS), if r.hovered() || on { theme::INK } else { theme::SOFT });
                p.with_clip_rect(rect).galley(pos2(rect.center().x - g.size().x * 0.5, rect.bottom() - LETTERS - 5.0), g, theme::INK);
            }
        }
        r
    }

    /// A ready part.
    pub fn piece(&mut self, ui: &mut egui::Ui, p: &'static kit::Piece) -> Response {
        let turn = if p.leans { snap::on_a_wall() } else { snap::best() };
        let t = self.picture(ui.ctx(), &format!("part {}", p.name), None, SIDE, || snap::small(&(p.make)(), SIDE, turn));
        Self::plate(ui, PART, false, t, p.name)
    }
    /// A form.
    pub fn form(&mut self, ui: &mut egui::Ui, form: Form, make: impl FnOnce() -> Model) -> Response {
        let t = self.picture(ui.ctx(), &format!("form {form:?}"), None, SIDE, || snap::small(&make(), SIDE, snap::best()));
        Self::plate(ui, FORM, false, t, "").tip(format!("{}: drag it onto the model, or click to put it on top", theme::nice(format!("{form:?}"))))
    }
    /// A stuff to make things of.
    pub fn stuff(&mut self, ui: &mut egui::Ui, s: &'static kit::Stuff, on: bool) -> Response {
        let t = self.picture(ui.ctx(), &format!("stuff {}", s.name), None, SIDE, || {
            let mut p = gos_core::assets::Part::new(Form::Ball, [0.0; 3], [1.0; 3], s.color);
            s.on(&mut p);
            snap::sample(&p, SIDE)
        });
        Self::plate(ui, STUFF, on, t, "").tip(theme::nice(s.name))
    }
    /// A whole model to begin with.
    pub fn starter(&mut self, ui: &mut egui::Ui, name: &str, make: fn() -> Model, on: bool) -> Response {
        let t = self.picture(ui.ctx(), &format!("whole {name}"), None, SIDE * 2, || { let m = make(); snap::small(&m, SIDE * 2, snap::nicest(&m)) });
        Self::plate(ui, WHOLE, on, t, name)
    }
    /// One of the project's own models, as it is now.
    pub fn model(&mut self, ctx: &egui::Context, name: &str, m: &Model) -> Option<TextureId> {
        self.picture(ctx, &format!("model {name}"), Some(m), SIDE, || snap::small(m, SIDE, snap::nicest(m)))
    }
}
