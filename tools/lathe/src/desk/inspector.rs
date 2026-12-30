//! What is known of the chosen node, each with a fitting control. The controls come from the
//! kind's own entry in `oz_lathe::kinds`; there is no second list here.

use super::parts::{self, Number, Slide, Pick, Tip};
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
            let (rect, _) = ui.allocate_exact_size(vec2(wide, 24.0), egui::Sense::hover());
            changed |= ui.put(rect, Number::new(&mut v[i]).speed(speed).max_decimals(2).mark(AXES[i])).changed();
        }
    });
    changed
}

/// One of the names of a shelf, or none; things can be dropped on it.
pub fn name_of(ui: &mut egui::Ui, p: &Project, salt: &str, shelf: Shelf, now: &str) -> Option<String> {
    let mut new = None;
    let names = p.names(shelf);
    let missing = !now.is_empty() && !names.iter().any(|n| n == now);
    let shown = if now.is_empty() { "none".into() } else if missing { format!("{now} (gone)") } else { now.to_string() };
    let r = Pick::new(salt).now(shown).wide(ui.available_width()).show(ui, |ui| {
        if parts::option(ui, now.is_empty(), "none").clicked() {
            new = Some(String::new());
        }
        for n in names {
            if parts::option(ui, now == n, &n).clicked() {
                new = Some(n);
            }
        }
    });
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
                ui.add(Slide::new(&mut n, lo..=hi).step_by(step as f64).max_decimals(3).wide(ui.available_width()))
            } else {
                ui.add(Number::new(&mut n).wide(ui.available_width().min(120.0)).range(lo..=hi).speed((step * 0.5).max((v.number().abs() * 0.01).min(20.0))).max_decimals(3))
            };
            r.changed().then_some(Value::Number(n))
        }
        Sort::Vec => {
            let mut x = v.vec();
            three(ui, &mut x, 0.05).then_some(Value::Vec(x))
        }
        Sort::Color => {
            let mut c = v.vec();
            parts::color(ui, &mut c).then_some(Value::Vec(c))
        }
        Sort::Text => {
            let mut t = v.text().to_string();
            parts::lines(ui, &mut t).changed().then_some(Value::Text(t))
        }
        Sort::Pick(of) => {
            let now = v.text();
            // (A few words stand side by side; many come down in a list.)
            let mut new = None;
            if of.len() <= 3 && of.iter().map(|w| w.len()).sum::<usize>() < 18 {
                let on = of.iter().position(|w| *w == now).unwrap_or(usize::MAX);
                new = parts::segments(ui, on, of).map(|i| of[i]);
            } else {
                Pick::new(salt).now(now).wide(ui.available_width()).show(ui, |ui| {
                    for w in of {
                        if parts::option(ui, now == *w, *w).clicked() {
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
            Pick::new(salt).now(if v.text().is_empty() { "none" } else { v.text() }).wide(ui.available_width()).show(ui, |ui| {
                for n in std::iter::once("").chain(nodes.iter().map(String::as_str)) {
                    if parts::option(ui, v.text() == n, if n.is_empty() { "none" } else { n }).clicked() {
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
                if theme::press(ui, Icon::Plus, "Place", theme::Press::Plain).clicked() {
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
            ui.label(theme::dim(format!("{} cells. Lay them in the view", v.cells().len())));
            None
        }
    }
}

/// What is looked for among the properties of a node, and whether only those are shown that are
/// not as usual. (Rows are drawn from many places; this is where all of them find it.)
#[derive(Clone, Default)]
struct Sieve {
    words: String,
    changed: bool,
}
fn sieve(ui: &egui::Ui) -> Sieve {
    ui.data(|d| d.get_temp(egui::Id::new("sieve"))).unwrap_or_default()
}
/// All letters of `words` are in `name`, in their order: `vsb` finds `visible`.
fn fits(name: &str, words: &str) -> bool {
    let mut left = words.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).peekable();
    name.to_lowercase().chars().for_each(|c| { left.next_if_eq(&c); });
    left.peek().is_none()
}

/// What a row asks for.
enum Asked {
    Nothing,
    /// Back to what is usual.
    Usual,
    /// What was copied elsewhere.
    Put(Value),
}

/// A row for a value: with the right button on its name it can be copied, and put elsewhere.
fn value_row(ui: &mut egui::Ui, name: &str, about: &str, own: bool, now: &Value, add: impl FnOnce(&mut egui::Ui)) -> Asked {
    let s = sieve(ui);
    if s.changed && !own || !fits(name, &s.words) {
        return Asked::Nothing;
    }
    let mut asked = Asked::Nothing;
    let r = egui::Id::new(("name of", name));
    if row(ui, name, about, own, add) {
        asked = Asked::Usual;
    }
    let Some(r) = ui.data(|d| d.get_temp::<egui::Rect>(r)) else { return asked };
    let id = ui.id().with(("value of", name));
    ui.interact(r, id, egui::Sense::click()).context_menu(|ui| {
        ui.set_max_width(parts::MENU);
        let clip = egui::Id::new("a value");
        ui.label(theme::dim(name));
        if parts::act(ui, "Copy the value").clicked() {
            ui.data_mut(|d| d.insert_temp(clip, now.clone()));
        }
        let held: Option<Value> = ui.data(|d| d.get_temp(clip)).filter(|v: &Value| std::mem::discriminant(v) == std::mem::discriminant(now));
        if let Some(v) = held && parts::act(ui, "Put the copied one here").clicked() {
            asked = Asked::Put(v);
        }
        if own && parts::act(ui, "Back to what is usual").clicked() {
            asked = Asked::Usual;
        }
        parts::rule(ui);
        if parts::act(ui, "Copy its name for a script").clicked() {
            ui.ctx().copy_text(name.to_string());
        }
    });
    asked
}

/// A name on the left, its control on the right, and what it is for when one points at it. A
/// value that is not as usual is lit, with a sign to take it back.
pub fn row(ui: &mut egui::Ui, name: &str, about: &str, own: bool, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut back = false;
    let whole = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let left = (whole * 0.37).max(74.0);
        let at = egui::Rect::from_min_size(ui.cursor().min, vec2(left, parts::TALL));
        ui.data_mut(|d| d.insert_temp(egui::Id::new(("name of", name)), at));
        ui.allocate_ui_with_layout(vec2(left, parts::TALL), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(left);
            if own {
                let (rect, r) = ui.allocate_exact_size(vec2(12.0, parts::TALL), egui::Sense::click());
                icons::draw(ui.painter(), Icon::Back, rect.center(), 11.0, if r.hovered() { theme::INK } else { HOT });
                back = r.tip("Back to what is usual").clicked();
            }
            let ink = if own { HOT } else { theme::SOFT };
            ui.add(egui::Label::new(RichText::new(theme::nice(name)).size(14.0).color(ink)).truncate().sense(egui::Sense::hover())).on_hover_ui(|ui| {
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
            theme::head(ui, "Nothing is chosen");
            ui.label(theme::dim("Click something in the view or in the tree. Here you see everything there is to change about it."));
            ui.add_space(10.0);
            ui.label(theme::dim("New here? Try this:"));
            for t in ["Press Play (F5), look around, then Stop (F8).", "Pull a tree somewhere else with its arrows.", "Drag a model or a scene from the shelves into the view.", "Ctrl+A adds a node. Ctrl+/ shows all keys.", "A script says what happens: right-click a node, then New script for it."] {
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
                ui.label(theme::dim(format!("And {} more", many - 1)));
            }
        });
        let mut new = n.clone();
        ui.add(theme::line(&mut new.name, "Its name"));
        ui.label(theme::dim(f.about.lines().next().unwrap_or("")));
        ui.add_space(2.0);
        let mut s = sieve(ui);
        ui.horizontal(|ui| {
            let wide = ui.available_width() - 74.0;
            let a = ui.add(theme::line(&mut s.words, "Find a property").finds().wide(wide)).changed();
            let on = s.changed;
            let b = theme::tool(ui, on, Icon::Back, "").tip("Only what is not as usual").clicked();
            s.changed ^= b;
            if a || b {
                ui.data_mut(|d| d.insert_temp(egui::Id::new("sieve"), s.clone()));
            }
            let r = theme::sign(ui, Icon::Down, "All values together");
            parts::popup(&r).show(|ui| {
                ui.set_max_width(parts::MENU);
                let clip = egui::Id::new("all values");
                if parts::act(ui, "Copy all values").clicked() {
                    ui.data_mut(|d| d.insert_temp(clip, n.clone()));
                }
                if let Some(from) = ui.data(|d| d.get_temp::<Node>(clip)).filter(|f| f.id != n.id || f.props != n.props) && parts::act(ui, format!("Put those of {} here", from.name)).tip("All that both of them have, but not the place").clicked() {
                    for p in n.kind.props().filter(|p| from.kind.prop(p.name).is_some()) {
                        new.set(p.name, from.get(p.name));
                    }
                }
                if parts::act(ui, "All back to what is usual").clicked() {
                    new.props.clear();
                }
            });
        });
        let look = !s.words.is_empty() || s.changed;
        let mut nodes: Vec<String> = self.sheet().map(|s| s.nodes.iter().map(|n| n.name.clone()).collect()).unwrap_or_default();
        nodes.sort();
        nodes.dedup();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 4.0);
            if !n.kind.flat() && !look {
                theme::section(ui, "Place", true, |ui| {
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
                theme::section(ui, &theme::nice(f.name), true, |ui| {
                    // (What stands in a stack is put in its place by it.)
                    let piled = n.kind.flat() && self.sheet().and_then(|s| s.node(n.parent)).is_some_and(|p| p.kind.piles());
                    for p in n.kind.props().filter(|p| !piled || !matches!(p.name, "anchor" | "offset")) {
                        let own = n.props.contains_key(p.name);
                        let mut value = None;
                        let now = n.get(p.name);
                        match value_row(ui, p.name, p.about, own, &now, |ui| value = control(ui, &self.project, &nodes, p.name, p.sort, &now)) {
                            Asked::Usual => value = Some((p.usual)()),
                            Asked::Put(v) => value = Some(v),
                            Asked::Nothing => {}
                        }
                        if let Some(v) = value {
                            new.set(p.name, v);
                        }
                    }
                });
            }
            self.script_part(ui, &n, &mut new, &nodes);
            if look {
                return;
            }
            theme::section(ui, "Groups", !n.groups.is_empty(), |ui| {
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
        theme::section(ui, "Script", true, |ui| {
            if let Some(s) = name_of(ui, &self.project, "script", Shelf::Scripts, &n.script) {
                new.script = s;
                new.vars.clear();
            }
            ui.horizontal(|ui| {
                if n.script.is_empty() {
                    if theme::press(ui, Icon::Plus, "New script", theme::Press::Plain).clicked() {
                        self.name_script(n.id, &n.name);
                    }
                } else if theme::press(ui, Icon::Shelf(Shelf::Scripts), "Open it", theme::Press::Plain).clicked() {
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
                match value_row(ui, &name, &about, n.vars.contains_key(&name), &now, |ui| value = control(ui, &self.project, nodes, &name, sort, &now)) {
                    Asked::Usual => {
                        new.vars.remove(&name);
                        continue;
                    }
                    Asked::Put(v) => value = Some(v),
                    Asked::Nothing => {}
                }
                if let Some(v) = value {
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
        theme::section(ui, "Now", true, |ui| {
            for (name, value) in all {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).font(theme::code(11.5)).color(DIM));
                    ui.add(egui::Label::new(RichText::new(value).font(theme::code(11.5)).color(HOT)).truncate());
                });
            }
        });
    }
}
