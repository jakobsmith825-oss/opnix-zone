//! Every control of the desk on one sheet: at rest, under the hand, pressed and switched off.
//! For looking closely at them after changing one: `gallery 0` and `gallery 1` in a script for
//! pictures.

use super::{Desk, icons::{self, Icon}, parts::{self, Hand, Number, Pick, Slide, Tip}, theme::{self, Press}};
use bevy_egui::egui::{self, Sense, Ui, vec2};
use oz_lathe::{doc::Shelf, kinds::Kind};

/// What the controls on the sheet hold.
pub struct Gallery {
    page: usize,
    numbers: [f32; 6],
    whole: i32,
    on: [bool; 2],
    pick: usize,
    words: [String; 3],
    color: glam::Vec3,
}

impl Gallery {
    pub fn new(page: usize) -> Self {
        Self { page, numbers: [1.25, -12.5, 0.0, 0.35, 0.72, 1.0], whole: 24, on: [true, false], pick: 1, words: ["Old lantern".into(), String::new(), "lamp".into()], color: glam::Vec3::new(0.94, 0.54, 0.24) }
    }
}

impl Desk {
    pub(super) fn gallery_sheet(&mut self, ctx: &egui::Context) {
        let Some(g) = &mut self.gallery else { return };
        egui::Area::new("gallery".into()).order(egui::Order::Middle).fixed_pos(egui::Pos2::ZERO).show(ctx, |ui| {
            let all = ctx.viewport_rect();
            ui.painter().rect_filled(all, 0.0, theme::PANEL);
            ui.set_min_size(all.size());
            egui::Frame::new().inner_margin(14).show(ui, |ui| if g.page == 0 { g.controls(ui) } else { g.others(ui) });
        });
    }
}

impl Gallery {
    /// All of them four times: as they are, under the hand, pressed, and switched off.
    fn controls(&mut self, ui: &mut Ui) {
        ui.columns(4, |c| {
            for (i, (ui, name)) in c.iter_mut().zip(["At rest", "Under the hand", "Pressed", "Switched off"]).enumerate() {
                parts::pretend([Hand::Real, Hand::Over, Hand::Down, Hand::Real][i]);
                ui.push_id(i, |ui| {
                    ui.label(theme::dim(name));
                    ui.add_enabled_ui(i != 3, |ui| self.column(ui));
                });
                parts::pretend(Hand::Real);
            }
        });
    }
    fn column(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            theme::press(ui, Icon::Whole, "Plain", Press::Plain);
            theme::press(ui, Icon::Turn, "Quiet", Press::Quiet);
            theme::press(ui, Icon::Move, "On", Press::On);
        });
        ui.horizontal(|ui| {
            theme::press(ui, Icon::Plus, "Hot", Press::Hot);
            theme::press(ui, Icon::Play, "Play", Press::Go);
            theme::press(ui, Icon::Cross, "Remove", Press::Bad);
            theme::sign(ui, Icon::Find, "Find");
        });
        ui.horizontal(|ui| {
            for (v, c) in self.numbers.iter_mut().zip(theme::AXES) {
                ui.add(Number::new(v).wide(56.0).mark(c));
            }
        });
        ui.horizontal(|ui| {
            ui.add(Number::new(&mut self.whole).suffix(" px"));
            ui.add(Number::new(&mut self.numbers[0]).suffix(" m").wide(90.0));
        });
        for v in &mut self.numbers[2..] {
            ui.add(Slide::new(v, 0.0..=1.0).suffix(" s"));
        }
        ui.add(Slide::new(&mut self.numbers[3], 0.0..=1.0).bare());
        Pick::new("pick").now("tree").show(ui, |ui| {
            for (i, w) in ["none", "tree", "bush", "crystal"].iter().enumerate() {
                parts::option_of(ui, &mut self.pick, i, w);
            }
        });
        ui.horizontal(|ui| {
            theme::tick(ui, &mut self.on[0]);
            theme::tick(ui, &mut self.on[1]);
            parts::color(ui, &mut self.color);
        });
        ui.add(theme::line(&mut self.words[0], "A name"));
        ui.add(theme::line(&mut self.words[1], "Find a property").finds());
        ui.add(theme::line(&mut self.words[2], "Find").finds());
        parts::segments(ui, 1, &["Points", "Edges", "Faces"]);
        parts::Entry::new(false, "An entry").icon(Icon::Shelf(Shelf::Scenes), theme::SOFT).show(ui);
        parts::Entry::new(true, "The one that is chosen").icon(Icon::Shelf(Shelf::Scenes), theme::HOT).right("start").show(ui);
        parts::act(ui, "Double (Ctrl+D)");
        theme::section(ui, "Place", true, |ui| {
            ui.label("Words to be read");
            ui.label(theme::dim("Words that explain what it is for"));
        });
        ui.horizontal(|ui| {
            parts::rail(ui, false, Icon::Shelf(Shelf::Models), "Model");
            parts::rail(ui, true, Icon::Shelf(Shelf::Scenes), "Scene");
        });
    }
    /// What lies over others, and all pictures.
    fn others(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            theme::head(ui, "A heading 0123456789");
            parts::caps(ui, "Ctrl+Shift+F5");
            parts::progress(ui, 0.4, 160.0);
            parts::busy(ui);
            parts::link(ui, "words that lead somewhere", theme::HOT, egui::FontId::proportional(14.0));
            parts::color(ui, &mut self.color);
            theme::menu(ui, None, "A menu", |ui| {
                for w in ["Rename (F2)", "Double (Ctrl+D)", "Save the scene as another (Ctrl+Shift+S)"] {
                    parts::act(ui, w);
                }
                parts::rule(ui);
                parts::more(ui, "Make it another kind", |ui| {
                    parts::act(ui, "Model");
                });
            });
            theme::press(ui, None, "Point here", Press::Plain).tip("Plays the whole game from its first scene (Ctrl+Shift+F5)");
        });
        ui.horizontal_wrapped(|ui| {
            for icon in Kind::ALL.iter().map(|k| Icon::Kind(*k)).chain(Shelf::ALL.map(Icon::Shelf)).chain(icons::OWN) {
                let (rect, _) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::hover());
                icons::draw(ui.painter(), icon, rect.center(), 14.0, theme::INK);
                let (rect, _) = ui.allocate_exact_size(vec2(40.0, 28.0), Sense::hover());
                icons::draw(ui.painter(), icon, rect.center(), 19.0, theme::HOT);
            }
        });
    }
}
