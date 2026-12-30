//! Where the tiles of grids are made.

use super::{Desk, inspector::{name_of, row}, theme};
use bevy_egui::egui::{self, Color32, Sense, Stroke, vec2};
use oz_lathe::{assets::{Lay, SURFACES, Tile, Tiles}, doc::Shelf};
use theme::HOT;

/// Which tile is chosen.
#[derive(Default)]
pub struct Bench {
    at: usize,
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
                        block(ui.painter(), egui::Rect::from_min_size(r.min, vec2(96.0, 84.0)), t);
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
    }
}
