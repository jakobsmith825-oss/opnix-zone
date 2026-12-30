//! What is known of the chosen node, each with a fitting control. The controls come from the
//! kind's own entry in `oz_lathe::kinds`; there is no second list here.

use super::{Desk, Space, icons::{self, Icon}, theme, tree::Carried};
use bevy_egui::egui::{self, RichText, vec2};
use glam::Vec3;
use oz_lathe::{
    doc::{Shelf, Sort},
    kinds::Kind,
    project::Project,
    scene::{Id, Node, Place},
    script::{Export, facts},
    value::Value,
};
use theme::{AXES, DIM, HOT};

/// Three numbers side by side, colored as the axes are.
pub fn three(ui: &mut egui::Ui, v: &mut Vec3, speed: f32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let wide = ((ui.available_width() - 6.0) / 3.0).clamp(34.0, 90.0);
        for i in 0..3 {
            let (rect, _) = ui.allocate_exact_size(vec2(wide, 20.0), egui::Sense::hover());
            changed |= ui.put(rect, egui::DragValue::new(&mut v[i]).speed(speed).max_decimals(2)).changed();
            ui.painter().rect_filled(egui::Rect::from_min_size(rect.left_top(), vec2(2.5, rect.height())), 1.0, AXES[i]);
        }
    });
    changed
}

/// One of the names of a shelf, or none; things can be dropped on it.
pub fn name_of(ui: &mut egui::Ui, p: &Project, salt: &str, shelf: Shelf, now: &str) -> Option<String> {
    let mut new = None;
    let names = p.names(shelf);
    let missing = !now.is_empty() && !names.iter().any(|n| n == now);
    let shown = if now.is_empty() { RichText::new("none").color(DIM) } else if missing { RichText::new(format!("{now} (GONE)")).color(theme::BAD) } else { RichText::new(now) };
    let r = egui::ComboBox::from_id_salt(salt).selected_text(shown).width(ui.available_width() - 8.0).truncate().show_ui(ui, |ui| {
        if ui.selectable_label(now.is_empty(), "none").clicked() {
            new = Some(String::new());
        }
        for n in names {
            if ui.selectable_label(now == n, &n).clicked() {
                new = Some(n);
            }
        }
    }).response;
    if r.dnd_hover_payload::<Carried>().is_some_and(|c| c.0 == shelf) {
        ui.painter().rect_stroke(r.rect, 4.0, egui::Stroke::new(2.0, HOT), egui::StrokeKind::Outside);
        if let Some(c) = r.dnd_release_payload::<Carried>() {
            new = Some(c.1.clone());
        }
    }
    new
}

/// The control for a property. Gives the new value when it was changed.
pub fn control(ui: &mut egui::Ui, p: &Project, nodes: &[String], salt: &str, sort: Sort, v: &Value) -> Option<Value> {
    match sort {
        Sort::Flag => {
            let mut on = v.on();
            theme::tick(ui, &mut on).changed().then_some(Value::Flag(on))
        }
        Sort::Number(lo, hi, step) => {
            let mut n = v.number();
            // A short range is a slider; a long one is pulled or typed.
            let r = if hi - lo <= 40.0 * step.max(0.05) || hi - lo <= 2.0 {
                ui.spacing_mut().slider_width = (ui.available_width() - 56.0).max(30.0);
                ui.add(egui::Slider::new(&mut n, lo..=hi).step_by(step as f64).max_decimals(3))
            } else {
                ui.add_sized(vec2(ui.available_width().min(110.0), 20.0), egui::DragValue::new(&mut n).range(lo..=hi).speed((step * 0.5).max((v.number().abs() * 0.01).min(20.0))).max_decimals(3))
            };
            r.changed().then_some(Value::Number(n))
        }
        Sort::Vec => {
            let mut x = v.vec();
            three(ui, &mut x, 0.05).then_some(Value::Vec(x))
        }
        Sort::Color => {
            let mut c = v.vec();
            theme::color(ui, &mut c).then_some(Value::Vec(c))
        }
        Sort::Text => {
            let mut t = v.text().to_string();
            ui.add(egui::TextEdit::multiline(&mut t).desired_rows(1).desired_width(f32::INFINITY)).changed().then_some(Value::Text(t))
        }
        Sort::Pick(of) => {
            let now = v.text();
            // (A few words stand side by side; many come down in a list.)
            let mut new = None;
            if of.len() <= 3 && of.iter().map(|w| w.len()).sum::<usize>() < 18 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for w in of {
                        if theme::choice(ui, now == *w, *w).clicked() {
                            new = Some(*w);
                        }
                    }
                });
            } else {
                egui::ComboBox::from_id_salt(salt).selected_text(now).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                    for w in of {
                        if ui.selectable_label(now == *w, *w).clicked() {
                            new = Some(*w);
                        }
                    }
                });
            }
            new.map(Value::from)
        }
        Sort::Of(shelf) => name_of(ui, p, salt, shelf, v.text()).map(Value::Text),
        Sort::Node => {
            let mut new = None;
            egui::ComboBox::from_id_salt(salt).selected_text(if v.text().is_empty() { "none" } else { v.text() }).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                for n in std::iter::once("").chain(nodes.iter().map(String::as_str)) {
                    if ui.selectable_label(v.text() == n, if n.is_empty() { "none" } else { n }).clicked() {
                        new = Some(n.to_string());
                    }
                }
            });
            new.map(Value::Text)
        }
        Sort::Points => {
            let mut all = v.points().to_vec();
            let mut changed = false;
            let mut gone = None;
            ui.vertical(|ui| {
                for (i, p) in all.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        changed |= three(ui, p, 0.05);
                        if theme::sign(ui, Icon::Cross, "Takes this place out").clicked() {
                            gone = Some(i);
                        }
                    });
                }
                if theme::press(ui, Icon::Plus, "PLACE", theme::Press::Plain).clicked() {
                    let last = all.last().copied().unwrap_or(Vec3::ZERO);
                    all.push(last + Vec3::X * 3.0);
                    changed = true;
                }
            });
            if let Some(i) = gone {
                all.remove(i);
                changed = true;
            }
            changed.then_some(Value::Points(all))
        }
        Sort::Cells => {
            ui.label(theme::dim(format!("{} CELLS. LAY THEM IN THE VIEW", v.cells().len())));
            None
        }
    }
}

/// A name on the left, its control on the right, and what it is for when one points at it. A
/// value that is not as usual is lit, with a sign to take it back.
pub fn row(ui: &mut egui::Ui, name: &str, about: &str, own: bool, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut back = false;
    let whole = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let left = (whole * 0.37).max(74.0);
        ui.allocate_ui_with_layout(vec2(left, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(left);
            if own {
                let (rect, r) = ui.allocate_exact_size(vec2(11.0, 20.0), egui::Sense::click());
                icons::draw(ui.painter(), Icon::Back, rect.center(), 11.0, if r.hovered() { theme::INK } else { HOT });
                back = r.on_hover_text("Back to what is usual").clicked();
            }
            let ink = if own { HOT } else { theme::SOFT };
            ui.add(egui::Label::new(RichText::new(name.replace('_', " ")).size(12.0).color(ink)).truncate().sense(egui::Sense::hover())).on_hover_ui(|ui| {
                ui.set_max_width(300.0);
                ui.label(RichText::new(name).font(theme::code(12.0)).color(HOT));
                ui.label(about);
            });
        });
        ui.vertical(add);
    });
    back
}

impl Desk {
    pub(super) fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.add_space(3.0);
        let Some(n) = self.node().cloned() else {
            theme::head(ui, "NOTHING IS CHOSEN");
            ui.label(theme::dim("Click something in the view or in the tree. Here you see everything there is to change about it."));
            ui.add_space(10.0);
            ui.label(theme::dim("New here? Try this:"));
            for t in ["Press PLAY. Then click STOP.", "Pull a tree somewhere else with its arrows.", "Drag a model or a scene from the shelves into the view.", "Shift+A adds a node.", "A script says what happens: right-click a node, NEW SCRIPT FOR IT."] {
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("-").color(HOT));
                    ui.add(egui::Label::new(RichText::new(t).size(12.0)).wrap());
                });
            }
            return;
        };
        let f = n.kind.facts();
        ui.horizontal(|ui| {
            theme::kind_sign(ui, n.kind);
            theme::head(ui, f.name);
            if theme::sign(ui, Icon::Help, "Everything about this kind of node").clicked() {
                self.help.open(f.name);
                self.space = Space::Help;
            }
            let many = self.chosen.len();
            if many > 1 {
                ui.label(theme::dim(format!("AND {} MORE", many - 1)));
            }
        });
        let mut new = n.clone();
        ui.add(theme::line(&mut new.name, "ITS NAME"));
        ui.label(theme::dim(f.about.lines().next().unwrap_or("")));
        ui.add_space(2.0);
        let mut nodes: Vec<String> = self.sheet().map(|s| s.nodes.iter().map(|n| n.name.clone()).collect()).unwrap_or_default();
        nodes.sort();
        nodes.dedup();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 4.0);
            if !n.kind.flat() {
                theme::section(ui, "PLACE", true, |ui| {
                    let usual = Place::default();
                    if row(ui, "at", "Where it is, in metres: right, up, toward you.", n.place.at != usual.at, |ui| { three(ui, &mut new.place.at, 0.05); }) {
                        new.place.at = usual.at;
                    }
                    if row(ui, "turn", "How it is turned, in degrees around each axis.", n.place.turn != usual.turn, |ui| { three(ui, &mut new.place.turn, 1.0); }) {
                        new.place.turn = usual.turn;
                    }
                    if row(ui, "scale", "How large it is. 1 is as it was made.", n.place.size != usual.size, |ui| { three(ui, &mut new.place.size, 0.02); }) {
                        new.place.size = usual.size;
                    }
                    row(ui, "hidden", "Not drawn, and nothing in it either.", false, |ui| { theme::tick(ui, &mut new.hidden); });
                });
            }
            if n.kind.props().next().is_some() {
                theme::section(ui, &f.name.to_uppercase(), true, |ui| {
                    // (What stands in a stack is put in its place by it.)
                    let piled = n.kind.flat() && self.sheet().and_then(|s| s.node(n.parent)).is_some_and(|p| p.kind.piles());
                    for p in n.kind.props().filter(|p| !piled || !matches!(p.name, "anchor" | "offset")) {
                        let own = n.props.contains_key(p.name);
                        let mut value = None;
                        if row(ui, p.name, p.about, own, |ui| value = control(ui, &self.project, &nodes, p.name, p.sort, &n.get(p.name))) {
                            value = Some((p.usual)());
                        }
                        if let Some(v) = value {
                            new.set(p.name, v);
                        }
                    }
                });
            }
            self.script_part(ui, &n, &mut new, &nodes);
            theme::section(ui, "GROUPS", !n.groups.is_empty(), |ui| {
                ui.label(theme::dim("Words it can be found by: world.all(\"enemies\")"));
                let split = |words: &str| words.split(',').map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect::<Vec<_>>();
                // (What is typed is kept as it is, or the comma after a word would be gone at once.)
                let id = ui.make_persistent_id(("groups", n.id));
                let mut words = ui.data(|d| d.get_temp::<String>(id)).filter(|w| split(w) == n.groups).unwrap_or_else(|| n.groups.join(", "));
                if ui.add(theme::line(&mut words, "enemies, red")).changed() {
                    new.groups = split(&words);
                    ui.data_mut(|d| d.insert_temp(id, words));
                }
            });
            if self.session.is_some() {
                self.running(ui, n.id);
            }
        });
        if new != n {
            self.spread(&n, new);
        }
    }

    /// The change goes to all chosen that have such a thing.
    fn spread(&mut self, was: &Node, new: Node) {
        let others: Vec<Node> = self.chosen.iter().filter(|c| **c != was.id).filter_map(|c| self.sheet()?.node(*c).cloned()).collect();
        let scene = self.scene.clone();
        let mut edits = Vec::new();
        for mut o in others {
            let before = o.clone();
            for p in o.kind.props() {
                if was.get(p.name) != new.get(p.name) && was.kind.prop(p.name).is_some() {
                    o.set(p.name, new.get(p.name));
                }
            }
            o.place.at += new.place.at - was.place.at;
            o.place.turn += new.place.turn - was.place.turn;
            if was.place.size != new.place.size {
                o.place.size = new.place.size;
            }
            if was.hidden != new.hidden {
                o.hidden = new.hidden;
            }
            if was.script != new.script {
                o.script = new.script.clone();
            }
            if o != before {
                edits.push(oz_lathe::edit::Edit::Node { scene: scene.clone(), node: Box::new(o), before: None });
            }
        }
        if new.name != was.name {
            edits.extend(self.follow_node(was, &new.name));
        }
        edits.push(oz_lathe::edit::Edit::Node { scene, node: Box::new(new), before: None });
        self.edit(edits);
    }

    fn script_part(&mut self, ui: &mut egui::Ui, n: &Node, new: &mut Node, nodes: &[String]) {
        theme::section(ui, "SCRIPT", true, |ui| {
            if let Some(s) = name_of(ui, &self.project, "script", Shelf::Scripts, &n.script) {
                new.script = s;
                new.vars.clear();
            }
            ui.horizontal(|ui| {
                if n.script.is_empty() {
                    if theme::press(ui, Icon::Plus, "NEW SCRIPT", theme::Press::Plain).clicked() {
                        self.name_script(n.id, &n.name);
                    }
                } else if theme::press(ui, Icon::Shelf(Shelf::Scripts), "OPEN IT", theme::Press::Plain).clicked() {
                    self.show(Shelf::Scripts, &n.script);
                }
            });
            // (An instance of a scene shows what the script on its top asks for.)
            let inner = (n.kind == Kind::Scene && n.script.is_empty()).then(|| self.project.scenes.get(&n.text("scene")).and_then(|s| s.top()).cloned()).flatten();
            let script = if n.script.is_empty() { inner.as_ref().map(|t| t.script.clone()).unwrap_or_default() } else { n.script.clone() };
            let Some(text) = self.project.scripts.get(&script) else { return };
            let facts = facts(text);
            if !facts.about.is_empty() {
                ui.label(theme::dim(facts.about.clone()));
            }
            for Export { name, about, sort, usual } in facts.exports {
                let usual = inner.as_ref().and_then(|t| t.vars.get(&name)).cloned().unwrap_or(usual);
                let now = n.vars.get(&name).cloned().unwrap_or_else(|| usual.clone());
                let mut value = None;
                if row(ui, &name, &about, n.vars.contains_key(&name), |ui| value = control(ui, &self.project, nodes, &name, sort, &now)) {
                    new.vars.remove(&name);
                } else if let Some(v) = value {
                    if v == usual { new.vars.remove(&name); } else { new.vars.insert(name, v); }
                }
            }
        });
    }

    /// What its script holds at this moment, while the game runs.
    fn running(&mut self, ui: &mut egui::Ui, id: Id) {
        let Some(s) = &self.session else { return };
        let who = {
            let stage = s.engine.stage();
            stage.lives.iter().find(|(_, l)| l.from.1 == id && *l.from.0 == *self.scene).map(|(id, _)| *id)
        };
        let Some(who) = who else { return };
        let all = s.engine.variables(who);
        theme::section(ui, "NOW", true, |ui| {
            for (name, value) in all {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).font(theme::code(11.5)).color(DIM));
                    ui.add(egui::Label::new(RichText::new(value).font(theme::code(11.5)).color(HOT)).truncate());
                });
            }
        });
    }
}
