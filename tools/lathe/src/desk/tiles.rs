//! Where the tiles of grids are made.

use super::{Desk, inspector::{name_of, row}, theme};
use bevy_egui::egui::{self, Color32, Sense, Stroke, vec2};
use oz_lathe::{assets::{Lay, SURFACES, Sprite, Tile, Tiles}, doc::Shelf};
use theme::HOT;

/// Which tile is chosen.
#[derive(Default)]
pub struct Bench {
    at: usize,
}

/// A tile as one sees it from the front: its sprite, or its color.
pub(super) fn face(p: &egui::Painter, r: egui::Rect, t: &Tile, sprite: Option<&Sprite>) {
    let Some(s) = sprite else {
        p.rect_filled(r, 4.0, theme::paint(t.color));
        return;
    };
    p.rect_filled(r, 0.0, theme::WELL);
    let (w, h) = s.size();
    let k = vec2(r.width() / w as f32, r.height() / h as f32);
    for (x, y, long, ink) in crate::shapes::tile_pixels(s, [!t.joins; 4]) {
        let at = r.min + vec2(x as f32 * k.x, y as f32 * k.y);
        p.rect_filled(egui::Rect::from_min_size(at, vec2(long as f32 * k.x + 0.3, k.y + 0.3)), 0.0, theme::paint(unlight(ink)));
    }
}

/// A color of light as it is on the screen.
fn unlight(c: glam::Vec3) -> glam::Vec3 {
    let one = |c: f32| if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    glam::Vec3::new(one(c.x), one(c.y), one(c.z))
}

/// A sprite to begin a tile with: its color, uneven as if made of something.
fn first_sprite(t: &Tile) -> Sprite {
    /// How many pixels are lighter and darker than the rest, of a hundred.
    const LIGHT: f32 = 0.16;
    const DARK: f32 = 0.2;
    let mut s = Sprite::default();
    s.inks = [1.0, 1.18, 0.82, 0.64].iter().map(|k| (t.color * *k).min(glam::Vec3::ONE)).chain(s.inks).take(36).collect();
    let (w, h) = s.size();
    let letter = |i: usize| oz_lathe::assets::INKS.as_bytes()[i] as char;
    s.frames[0] = (0..h).map(|y| (0..w).map(|x| {
        let k = oz_arcade::sky::hash(glam::IVec3::new(x as i32, y as i32, 0), 11);
        letter(if k < LIGHT { 1 } else if k > 1.0 - DARK { if k > 1.0 - DARK * 0.25 { 3 } else { 2 } } else { 0 })
    }).collect()).collect();
    s
}

/// A tile as a block seen from a corner.
fn block(p: &egui::Painter, r: egui::Rect, t: &Tile) {
    let (mid, size) = t.form.fills();
    let c = theme::paint(t.color);
    let k = r.width() * 0.34;
    let o = r.center() + vec2(0.0, r.height() * 0.06);
    let at = |x: f32, y: f32, z: f32| o + vec2((x - z) * k * 1.2, (x + z) * k * 0.62 - y * k * 1.3);
    let (a, b) = (mid - size * 0.5, mid + size * 0.5);
    let low = if t.form == Lay::Ramp { a.y } else { b.y };
    let shade = |k: f32| Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8);
    let face = |v: [egui::Pos2; 4], c: Color32| { p.add(egui::Shape::convex_polygon(v.to_vec(), c, Stroke::new(1.0, c))); };
    face([at(a.x, b.y, a.z), at(b.x, b.y, a.z), at(b.x, low, b.z), at(a.x, low, b.z)], shade(1.0));
    face([at(a.x, low, b.z), at(b.x, low, b.z), at(b.x, a.y, b.z), at(a.x, a.y, b.z)], shade(0.7));
    face([at(b.x, low, b.z), at(b.x, b.y, a.z), at(b.x, a.y, a.z), at(b.x, a.y, b.z)], shade(0.5));
}

impl Desk {
    pub(super) fn tiles_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Tiles).and_then(|n| Some((n.clone(), self.project.tiles.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO TILES ARE OPEN. + NEW MAKES A SET."));
            return;
        };
        let mut s: Tiles = was.clone();
        let mut draw = None;
        egui::Panel::right("tile").default_size(272.0).show(ui, |ui| {
            ui.add_space(4.0);
            let i = self.tiles.at.min(s.tiles.len().saturating_sub(1));
            self.tiles.at = i;
            let Some(t) = s.tiles.get_mut(i) else { return };
            theme::head(ui, "THIS TILE");
            row(ui, "name", "Scripts ask for it by this name.", false, |ui| { ui.push_id(i, |ui| ui.add(theme::line(&mut t.name, ""))); });
            row(ui, "form", "What it fills of its cell.", false, |ui| {
                egui::ComboBox::from_id_salt("lay").selected_text(format!("{:?}", t.form)).show_ui(ui, |ui| Lay::ALL.iter().for_each(|f| { ui.selectable_value(&mut t.form, *f, format!("{f:?}")); }));
            });
            row(ui, "color", "Its color.", false, |ui| { theme::color(ui, &mut t.color); });
            row(ui, "surface", "What it is made of.", t.surface != "plain", |ui| {
                egui::ComboBox::from_id_salt("tile surface").selected_text(&t.surface).show_ui(ui, |ui| SURFACES.iter().for_each(|f| { ui.selectable_value(&mut t.surface, f.to_string(), *f); }));
            });
            row(ui, "glow", "How brightly it shines by itself.", t.glow > 0.0, |ui| { ui.add(egui::DragValue::new(&mut t.glow).range(0.0..=12.0).speed(0.05)); });
            row(ui, "solid", "Whether one bumps into it.", !t.solid, |ui| { theme::tick(ui, &mut t.solid); });
            row(ui, "model", "A model shown instead, one cell large.", !t.model.is_empty(), |ui| {
                if let Some(m) = name_of(ui, &self.project, "tile model", Shelf::Models, &t.model) {
                    t.model = m;
                }
            });
            theme::head(ui, "IN A GRID THAT IS LIT");
            for (word, about, which) in [("top", "Another picture for its upper side.", &mut t.top), ("under", "And one for its lower side.", &mut t.under)] {
                row(ui, word, about, !which.is_empty(), |ui| {
                    if let Some(m) = name_of(ui, &self.project, word, Shelf::Sprites, which) {
                        *which = m;
                    }
                });
            }
            row(ui, "sheer", "How much is seen through it: water, glass. What a sprite leaves empty is seen through anyway.", t.sheer > 0.0, |ui| { ui.add(egui::DragValue::new(&mut t.sheer).range(0.0..=1.0).speed(0.01)); });
            row(ui, "casts", "How many cells far its light reaches.", t.casts > 0.0, |ui| { ui.add(egui::DragValue::new(&mut t.casts).range(0.0..=15.0).speed(0.1)); });
            row(ui, "wet", "One swims in it.", t.wet, |ui| { theme::tick(ui, &mut t.wet); });
            if matches!(t.form, Lay::Full | Lay::Cross) && t.model.is_empty() {
                row(ui, "sprite", "A picture on its sides instead of the plain color.", !t.sprite.is_empty(), |ui| {
                    if let Some(m) = name_of(ui, &self.project, "tile sprite", Shelf::Sprites, &t.sprite) {
                        t.sprite = m;
                    }
                });
                row(ui, "joins", "Grows together with others of its kind, and gets an edge where none stands beside it.", t.joins, |ui| { theme::tick(ui, &mut t.joins); });
                let word = if t.sprite.is_empty() { "DRAW IT" } else { "OPEN ITS SPRITE" };
                if theme::press(ui, super::icons::Icon::Pen, word, theme::Press::Plain).on_hover_text("Pixels for this tile, in the place for sprites").clicked() {
                    if t.sprite.is_empty() {
                        t.sprite = self.project.free_name(Shelf::Sprites, &t.name);
                        t.joins = true;
                        draw = Some((t.sprite.clone(), Some(first_sprite(t))));
                    } else {
                        draw = Some((t.sprite.clone(), None));
                    }
                }
            }
        });
        egui::CentralPanel::default().show(ui, |ui| {
            theme::head(ui, &name.to_uppercase());
            ui.label(theme::dim("Drag the set from the shelf into a scene to get a grid, then lay them. Grids know tiles by their place here, so new ones go to the end."));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                    for (i, t) in s.tiles.iter().enumerate() {
                        let (r, hit) = ui.allocate_exact_size(vec2(96.0, 104.0), Sense::click());
                        ui.painter().rect_filled(r, 8.0, if hit.hovered() { theme::PLATE } else { theme::WELL });
                        match self.project.sprites.get(&t.sprite) {
                            Some(p) => face(ui.painter(), egui::Rect::from_center_size(r.center() - vec2(0.0, 10.0), vec2(64.0, 64.0)), t, Some(p)),
                            None => block(ui.painter(), egui::Rect::from_min_size(r.min, vec2(96.0, 84.0)), t),
                        }
                        ui.painter().text(r.center_bottom() - vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, &t.name, egui::FontId::proportional(12.0), theme::INK);
                        if self.tiles.at == i {
                            ui.painter().rect_stroke(r, 8.0, Stroke::new(2.0, HOT), egui::StrokeKind::Inside);
                        }
                        if hit.clicked() {
                            self.tiles.at = i;
                        }
                    }
                    if s.tiles.len() < 250 && theme::press_wide(ui, super::icons::Icon::Plus, "TILE", theme::Press::Plain, vec2(96.0, 104.0)).clicked() {
                        s.tiles.push(Tile::new(&format!("tile_{}", s.tiles.len() + 1), Lay::Full, "#c0a070", "plain"));
                        self.tiles.at = s.tiles.len() - 1;
                    }
                });
            });
        });
        if s != was {
            self.put(Shelf::Tiles, &name, &s);
        }
        if let Some((sprite, new)) = draw {
            if let Some(new) = new {
                self.put(Shelf::Sprites, &sprite, &new);
            }
            self.show(Shelf::Sprites, &sprite);
        }
    }
}
