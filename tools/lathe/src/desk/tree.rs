//! The scene as a tree, the shelves with everything else of the project, and the two boxes that
//! come up over them: what to add, and what to call it.

use super::parts::{self, Tip};
use super::{Desk, Hear, Space, icons::{self, Icon}, theme};
use bevy_egui::egui::{self, Key as K, Modifiers as M, RichText, Sense, vec2};
use oz_lathe::{
    assets::{Song, Sound, Sprite, Tiles},
    doc::{Shelf, Sort},
    edit::Edit,
    kinds::{Group, Kind},
    project::clean,
    scene::{Id, Node, Scene},
    script::{Export, facts},
    value::Value,
};
use std::collections::BTreeSet;
use theme::{BAD, DIM, HOT, INK};

/// What is open in the tree.
#[derive(Default)]
pub struct Tree {
    /// Branches that are closed.
    shut: BTreeSet<(String, Id)>,
    /// The box for adding is up, with what was typed into it.
    pub adding: Option<String>,
    /// The box for a name is up.
    naming: Option<Naming>,
    /// Which shelf is shown.
    shelf: Option<Shelf>,
    find: String,
    /// Which whole model a new one begins as.
    starter: usize,
}

impl Tree {
    /// Whether one of the two boxes is up.
    pub fn boxed(&self) -> bool {
        self.adding.is_some() || self.naming.is_some()
    }
}

/// What is to be named, and how it is called so far.
struct Naming {
    what: Named,
    text: String,
    fresh: bool,
}
#[derive(Clone, PartialEq)]
enum Named {
    Node(Id),
    New(Shelf),
    Thing(Shelf, String),
    /// A new script for that node.
    ScriptFor(Id),
    /// The branch becomes a scene of its own.
    SceneOf(Id),
}

/// Something picked up from a shelf.
#[derive(Clone)]
pub struct Carried(pub Shelf, pub String);

enum Deed {
    Choose(Id, bool),
    Shut(Id),
    Move(Id, Id, Option<Id>),
    Hide(Id),
    Script(String),
    Menu(Id, &'static str),
}

impl Desk {
    pub(super) fn tree(&mut self, ui: &mut egui::Ui) {
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            theme::head(ui, &theme::nice(&self.scene));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::hot(ui, Icon::Plus, "Add").tip("Adds a node to the one that is chosen (Shift+A)").clicked() {
                    self.tree.adding = Some(String::new());
                }
            });
        });
        let Some(scene) = self.project.scenes.get(&self.scene).cloned() else { return };
        let mut deeds = Vec::new();
        egui::ScrollArea::both().id_salt("tree").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(top) = scene.top() {
                self.branch(ui, &scene, top, 0, &mut deeds);
            }
            // Below everything: lets go of what is chosen.
            let rest = ui.allocate_response(ui.available_size().max(vec2(10.0, 30.0)), Sense::click());
            if rest.clicked() {
                self.chosen.clear();
            }
        });
        for deed in deeds {
            self.tree_deed(&scene, deed);
        }
        if !ui.ctx().text_edit_focused() && !self.held && self.tree.naming.is_none() && self.tree.adding.is_none() {
            let hit = |k| ui.input_mut(|i| i.consume_key(M::NONE, k));
            if hit(K::F2) && let Some(n) = self.node() {
                self.tree.naming = Some(Naming { what: Named::Node(n.id), text: n.name.clone(), fresh: true });
            }
            // Up and down through what is seen.
            let step = hit(K::ArrowDown) as i32 - hit(K::ArrowUp) as i32;
            if step != 0 {
                let seen = self.seen(&scene);
                let at = self.chosen.last().and_then(|c| seen.iter().position(|s| s == c)).map_or(0, |i| (i as i32 + step).clamp(0, seen.len() as i32 - 1) as usize);
                self.chosen = seen.get(at).copied().into_iter().collect();
            }
        }
    }

    fn seen(&self, scene: &Scene) -> Vec<Id> {
        let mut out = Vec::new();
        let mut todo: Vec<Id> = scene.top().map(|t| t.id).into_iter().collect();
        while let Some(id) = todo.pop() {
            out.push(id);
            if !self.tree.shut.contains(&(self.scene.clone(), id)) {
                let kids: Vec<Id> = scene.kids(id).map(|k| k.id).collect();
                todo.extend(kids.into_iter().rev());
            }
        }
        out
    }

    fn branch(&self, ui: &mut egui::Ui, scene: &Scene, n: &Node, deep: usize, deeds: &mut Vec<Deed>) {
        const TALL: f32 = 22.0;
        /// How far in what is inside of it stands, in points.
        const STEP: f32 = 14.0;
        let kids: Vec<&Node> = scene.kids(n.id).collect();
        let shut = self.tree.shut.contains(&(self.scene.clone(), n.id));
        let wide = ui.available_width().max(deep as f32 * STEP + 130.0);
        let (rect, row) = ui.allocate_exact_size(vec2(wide, TALL), Sense::click_and_drag());
        let on = self.chosen.contains(&n.id);
        let painter = ui.painter();
        if on {
            painter.rect_filled(rect, theme::ROUND, theme::LIT);
        } else if row.hovered() {
            painter.rect_filled(rect, theme::ROUND, theme::STRIP);
        }
        let x = rect.left() + 4.0 + deep as f32 * STEP;
        // Thin lines show what is inside of what.
        for i in 0..deep {
            painter.vline(rect.left() + 8.0 + i as f32 * STEP, rect.y_range(), egui::Stroke::new(1.0, theme::PLATE));
        }
        if !kids.is_empty() {
            let spot = egui::Rect::from_center_size(egui::pos2(x + 4.0, rect.center().y), vec2(14.0, TALL));
            painter.rect_filled(spot.shrink2(vec2(1.0, 5.0)), 2.0, if on { theme::LIT } else { theme::PANEL });
            icons::draw(painter, if shut { Icon::Right } else { Icon::Down }, spot.center(), 9.0, theme::SOFT);
            if ui.interact(spot, row.id.with("shut"), Sense::click()).clicked() {
                deeds.push(Deed::Shut(n.id));
            }
        }
        let f = n.kind.facts();
        let c = theme::of_group(f.group);
        icons::draw(painter, Icon::Kind(n.kind), egui::pos2(x + 20.0, rect.center().y), 14.0, if n.hidden { theme::FAINT } else { c });
        let words = painter.text(egui::pos2(x + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, &n.name, egui::FontId::proportional(12.5), if n.hidden { theme::FAINT } else { INK });
        // On the right: its script, and whether it is drawn.
        let mut right = ui.clip_rect().right().min(rect.right()) - 10.0;
        if (row.hovered() || n.hidden) && deep > 0 {
            let eye = egui::Rect::from_center_size(egui::pos2(right, rect.center().y), vec2(16.0, TALL));
            icons::draw(painter, if n.hidden { Icon::Shut } else { Icon::Eye }, eye.center(), 14.0, if n.hidden { BAD } else { DIM });
            if ui.interact(eye, row.id.with("eye"), Sense::click()).tip("Drawn or not").clicked() {
                deeds.push(Deed::Hide(n.id));
            }
        }
        right -= 18.0;
        if n.locked && right > words.right() {
            icons::draw(painter, Icon::Lock, egui::pos2(right, rect.center().y), 13.0, theme::SOFT);
            right -= 18.0;
        }
        if !n.script.is_empty() && right > words.right() {
            let mark = egui::Rect::from_center_size(egui::pos2(right, rect.center().y), vec2(16.0, TALL));
            let bad = self.log.iter().any(|l| l.wrong && l.place.as_ref().is_some_and(|p| p.0 == n.script));
            icons::draw(painter, Icon::Shelf(Shelf::Scripts), mark.center(), 13.0, if bad { BAD } else { theme::SOFT });
            if ui.interact(mark, row.id.with("script"), Sense::click()).tip(format!("{} - opens its script", n.script)).clicked() {
                deeds.push(Deed::Script(n.script.clone()));
            }
        }
        if row.clicked() {
            deeds.push(Deed::Choose(n.id, ui.input(|i| i.modifiers.command || i.modifiers.shift)));
        }
        if row.double_clicked() {
            deeds.push(Deed::Menu(n.id, "look"));
        }
        if row.secondary_clicked() && !on {
            deeds.push(Deed::Choose(n.id, false));
        }
        row.context_menu(|ui| {
                    ui.set_max_width(parts::MENU);
            ui.set_min_width(190.0);
            for (word, id) in [("Add inside", "add"), ("Rename  (F2)", "name"), ("Double  (Ctrl+D)", "double"), ("Group  (Ctrl+G)", "group"), ("Copy  (Ctrl+C)", "copy"), ("Cut  (Ctrl+X)", "cut"), ("Paste inside  (Ctrl+V)", "paste"), ("New script for it", "script"), ("Make a scene of it", "scene"), ("Show in the view  (F)", "look"), ("Fasten or free  (L)", "lock"), ("Remove  (Del)", "gone")] {
                if parts::act(ui, word).clicked() {
                    deeds.push(Deed::Menu(n.id, id));
                    ui.close();
                }
            }
        });
        // Dragged onto another: into it, or before it when dropped on its upper edge.
        if deep > 0 {
            row.dnd_set_drag_payload(n.id);
        }
        if let (Some(p), Some(_)) = (ui.input(|i| i.pointer.interact_pos()), row.dnd_hover_payload::<Id>()) {
            let before = deep > 0 && p.y < rect.top() + TALL * 0.3;
            let line = egui::Stroke::new(2.0, HOT);
            if before { painter.hline(rect.x_range(), rect.top(), line); } else { painter.rect_stroke(rect, 3.0, line, egui::StrokeKind::Inside); }
            if let Some(who) = row.dnd_release_payload::<Id>() {
                deeds.push(if before { Deed::Move(*who, n.parent, Some(n.id)) } else { Deed::Move(*who, n.id, Some(oz_lathe::edit::LAST)) });
            }
        }
        row.on_hover_text_at_pointer(format!("{}: {}", f.name, f.about.lines().next().unwrap_or("")));
        if !shut {
            for k in kids {
                self.branch(ui, scene, k, deep + 1, deeds);
            }
        }
    }

    fn tree_deed(&mut self, scene: &Scene, deed: Deed) {
        match deed {
            Deed::Choose(id, more) => {
                self.choose(id, more);
                self.hear.push(Hear::Click(0));
            }
            Deed::Shut(id) => {
                let key = (self.scene.clone(), id);
                if !self.tree.shut.remove(&key) {
                    self.tree.shut.insert(key);
                }
            }
            Deed::Move(id, to, before) => {
                let Some(n) = scene.node(id) else { return };
                if id == to || scene.within(to, id) {
                    return self.say("Nothing stands in itself", true);
                }
                // It stays where it is in the world.
                let (on, now) = (scene.spot(to), scene.spot(id));
                let mut n = n.clone();
                n.parent = to;
                n.place = oz_lathe::scene::Place { at: on.inward(now.at), turn: oz_lathe::scene::degrees(on.turn.inverse() * now.turn), size: now.size / on.size.map(|k| if k.abs() < 1e-4 { 1e-4_f32.copysign(k) } else { k }) };
                self.edit(vec![Edit::Node { scene: self.scene.clone(), node: Box::new(n), before }]);
            }
            Deed::Hide(id) => {
                if let Some(n) = scene.node(id) {
                    self.put_node(Node { hidden: !n.hidden, ..n.clone() });
                }
            }
            Deed::Script(s) => self.show(Shelf::Scripts, &s),
            Deed::Menu(id, what) => {
                if !self.chosen.contains(&id) {
                    self.chosen = vec![id];
                }
                let name = scene.node(id).map_or(String::new(), |n| n.name.clone());
                match what {
                    "add" => {
                        self.chosen = vec![id];
                        self.tree.adding = Some(String::new());
                    }
                    "name" => self.tree.naming = Some(Naming { what: Named::Node(id), text: name, fresh: true }),
                    "double" => self.double(),
                    "group" => self.group(),
                    "copy" => self.copy(),
                    "cut" => {
                        self.copy();
                        self.remove_chosen();
                    }
                    "paste" => self.paste(id),
                    "script" => self.tree.naming = Some(Naming { what: Named::ScriptFor(id), text: self.project.free_name(Shelf::Scripts, &clean(&name)), fresh: true }),
                    "scene" => self.tree.naming = Some(Naming { what: Named::SceneOf(id), text: self.project.free_name(Shelf::Scenes, &clean(&name)), fresh: true }),
                    "look" => self.find_chosen(),
                    "lock" => self.lock_or_not(),
                    _ => self.remove_chosen(),
                }
            }
        }
    }

    /// A new script for a node, by name.
    pub(super) fn name_script(&mut self, id: Id, name: &str) {
        self.tree.naming = Some(Naming { what: Named::ScriptFor(id), text: self.project.free_name(Shelf::Scripts, &clean(name)), fresh: true });
    }

    // ---- Shelves ----

    /// Everything the project has besides nodes.
    pub(super) fn shelves(&mut self, ui: &mut egui::Ui) {
        // In a workspace, its own shelf.
        let own = if let Space::Bench(s) = self.space { Some(s) } else { None };
        let shelf = own.or(self.tree.shelf).unwrap_or(Shelf::Scenes);
        ui.add_space(3.0);
        if own.is_none() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // (Seven words would take three lines: the name of the open one is under them.)
                let each = vec2((ui.available_width() - 2.0 * 6.0) / Shelf::ALL.len() as f32, 0.0).min(vec2(44.0, 0.0));
                for s in Shelf::ALL {
                    let how = if s == shelf { theme::Press::On } else { theme::Press::Quiet };
                    if theme::press_wide(ui, Icon::Shelf(s), "", how, each).tip(theme::nice(&s.folder())).clicked() {
                        self.tree.shelf = Some(s);
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            theme::head(ui, &theme::nice(shelf.folder()));
            ui.label(theme::dim(self.project.names(shelf).len().to_string()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::hot(ui, Icon::Plus, "New").tip(format!("Makes a new {}", shelf.one())).clicked() {
                    self.tree.naming = Some(Naming { what: Named::New(shelf), text: String::new(), fresh: true });
                }
            });
        });
        // (A few are found by looking.)
        const MANY: usize = 8;
        if self.project.names(shelf).len() > MANY {
            ui.add(theme::line(&mut self.tree.find, "Find"));
        } else {
            self.tree.find.clear();
        }
        let names: Vec<String> = self.project.names(shelf).into_iter().filter(|n| n.contains(&self.tree.find.to_lowercase())).collect();
        let open = if shelf == Shelf::Scenes { Some(self.scene.clone()) } else { self.opened(shelf) };
        let mut deed: Option<(String, &str)> = None;
        egui::ScrollArea::vertical().id_salt(shelf.folder()).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for name in &names {
                let on = open.as_ref() == Some(name) && (own.is_some() || shelf == Shelf::Scenes);
                let start = shelf == Shelf::Scenes && *name == self.project.about.start;
                // (Room on the left for its picture.)
                let r = parts::Entry::new(on, name).inset(30.0).right(if start { "start" } else { "" }).drags().show(ui);
                let face = if shelf == Shelf::Models && ui.is_rect_visible(r.rect) { self.face_of(ui, name) } else { None };
                if let Some(t) = face {
                    let at = egui::Rect::from_center_size(r.rect.left_center() + vec2(15.0, 0.0), vec2(22.0, 22.0));
                    ui.painter().image(t, at, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                } else if let Some(s) = self.project.sprites.get(name).filter(|_| shelf == Shelf::Sprites && ui.is_rect_visible(r.rect)) {
                    super::sprite::show(ui.painter(), s, 0, egui::Rect::from_center_size(r.rect.left_center() + vec2(15.0, 0.0), vec2(20.0, 20.0)));
                } else {
                    icons::draw(ui.painter(), Icon::Shelf(shelf), r.rect.left_center() + vec2(15.0, 0.0), 13.0, if on { HOT } else { DIM });
                }
                r.dnd_set_drag_payload(Carried(shelf, name.clone()));
                if r.dragged() && let Some(p) = ui.ctx().pointer_interact_pos() {
                    ui.ctx().debug_painter().text(p + vec2(14.0, 10.0), egui::Align2::LEFT_TOP, name, theme::heavy(12.0), HOT);
                }
                if r.clicked() {
                    deed = Some((name.clone(), "open"));
                }
                r.context_menu(|ui| {
                    ui.set_max_width(parts::MENU);
                    ui.set_min_width(170.0);
                    for (word, id) in [("Open", "open"), ("Rename", "name"), ("Double", "double"), ("Where is it used?", "uses"), ("Remove", "gone")] {
                        if parts::act(ui, word).clicked() {
                            deed = Some((name.clone(), id));
                            ui.close();
                        }
                    }
                    if shelf == Shelf::Scenes && parts::act(ui, "Begin the game with it").clicked() {
                        deed = Some((name.clone(), "start"));
                        ui.close();
                    }
                });
                let used = if shelf == Shelf::Scenes || shelf == Shelf::Models { "Drag it into the view, or open it" } else { "Drag it onto a node, or open it" };
                r.tip(used);
            }
            if names.is_empty() {
                ui.label(theme::dim(format!("No {} yet.", shelf.folder())));
            }
        });
        let Some((name, what)) = deed else { return };
        match what {
            "open" => {
                // (One that is open already is heard again; another is when it is opened.)
                if let Some(s) = self.project.sounds.get(&name).filter(|_| shelf == Shelf::Sounds && self.opened(shelf).as_ref() == Some(&name)) {
                    self.ears.sound(s);
                }
                self.show(shelf, &name);
            }
            "name" => self.tree.naming = Some(Naming { what: Named::Thing(shelf, name.clone()), text: name, fresh: true }),
            "uses" => self.seek_uses(shelf, &name),
            "double" => {
                let new = self.project.free_name(shelf, &name);
                self.edit(vec![Edit::Thing { shelf, name: new.clone(), text: self.project.text(shelf, &name) }]);
                self.open.insert(shelf, new);
            }
            "start" => {
                let mut about = self.project.about.clone();
                about.start = name;
                self.edit(vec![Edit::About(Box::new(about))]);
            }
            _ => {
                if shelf == Shelf::Scenes && self.project.scenes.len() < 2 {
                    return self.say("A game needs at least one scene", true);
                }
                self.edit(vec![Edit::Thing { shelf, name: name.clone(), text: None }]);
                self.say(format!("{} is gone. Undo brings it back", theme::nice(&name)), false);
            }
        }
    }

    // ---- The box for adding ----

    pub(super) fn adder(&mut self, ctx: &egui::Context) {
        let Some(mut find) = self.tree.adding.take() else { return };
        if self.space != Space::Scene {
            return;
        }
        let mut made: Option<Node> = None;
        let mut close = false;
        // (Its upper edge stays where it is while the list gets shorter.)
        let place = egui::Modal::default_area("adding".into()).anchor(egui::Align2::CENTER_TOP, vec2(0.0, 70.0));
        let modal = egui::Modal::new("adding".into()).frame(parts::card()).area(place).show(ctx, |ui| {
            ui.set_width(720.0);
            ui.horizontal(|ui| {
                theme::head(ui, "Add a node");
                let into = self.node().map_or("The scene".to_string(), |n| n.name.clone());
                ui.label(theme::dim(format!("Into {into}")));
            });
            let text = ui.add(theme::line(&mut find, "Find: a name, what it does, or what Godot calls it"));
            text.request_focus();
            let words = find.to_lowercase();
            let fits = |k: &Kind| {
                let f = k.facts();
                words.is_empty() || f.name.to_lowercase().contains(&words) || f.godot.to_lowercase().contains(&words) || f.about.to_lowercase().contains(&words)
            };
            let first = Kind::ALL.iter().filter(|k| k.facts().name.to_lowercase().starts_with(&words)).chain(Kind::ALL).find(|k| fits(k));
            if ui.input(|i| i.key_pressed(K::Enter)) && let Some(k) = first {
                made = Some(self.fresh_node(*k));
            }
            egui::ScrollArea::vertical().max_height((ctx.viewport_rect().height() - 190.0).min(500.0)).auto_shrink([false, true]).show(ui, |ui| {
                ui.columns(3, |cols| {
                    let homes = [vec![Group::Order, Group::Play], vec![Group::Look, Group::Screen], vec![Group::Physics]];
                    for (ui, groups) in cols.iter_mut().zip(homes) {
                        for g in groups {
                            let kinds: Vec<&Kind> = Kind::ALL.iter().filter(|k| k.facts().group == g && fits(k)).collect();
                            if kinds.is_empty() {
                                continue;
                            }
                            ui.add_space(4.0);
                            ui.label(RichText::new(g.title()).font(theme::heavy(11.0)).color(theme::of_group(g)));
                            for k in kinds {
                                let f = k.facts();
                                let r = ui.horizontal(|ui| {
                                    theme::kind_sign(ui, *k);
                                    let lit = Some(k) == first && !words.is_empty();
                                    parts::Entry::new(lit, f.name).show(ui)
                                }).inner;
                                let r = r.on_hover_ui(|ui| {
                                    ui.set_max_width(330.0);
                                    theme::head(ui, f.name);
                                    ui.label(f.about);
                                    if !f.godot.is_empty() {
                                        ui.label(theme::dim(format!("In Godot: {}", f.godot)));
                                    }
                                });
                                if r.clicked() {
                                    made = Some(self.fresh_node(*k));
                                }
                            }
                        }
                        // The project's own things, at the end of the last column.
                        if ui.id() == ui.id() && ui.max_rect().right() > ctx.viewport_rect().center().x + 200.0 {
                            for (shelf, kind, prop, word) in [(Shelf::Scenes, Kind::Scene, "scene", "Your scenes"), (Shelf::Models, Kind::Model, "model", "Your models")] {
                                let names: Vec<String> = self.project.names(shelf).into_iter().filter(|n| n.contains(&words) && *n != self.scene).collect();
                                if names.is_empty() {
                                    continue;
                                }
                                ui.add_space(4.0);
                                ui.label(RichText::new(word).font(theme::heavy(11.0)).color(HOT));
                                for name in names {
                                    let r = ui.horizontal(|ui| {
                                        let (at, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                                        icons::draw(ui.painter(), Icon::Shelf(shelf), at.center(), 15.0, HOT);
                                        parts::Entry::new(false, &name).show(ui)
                                    }).inner;
                                    if r.clicked() {
                                        made = Some(Node::new(kind, nice(&name)).with(prop, name));
                                    }
                                }
                            }
                        }
                    }
                });
            });
            ui.add_space(4.0);
            close = theme::press(ui, None, "Cancel  (Esc)", theme::Press::Quiet).clicked();
        });
        if let Some(node) = made {
            self.add(node, None);
        } else if !close && !modal.should_close() {
            self.tree.adding = Some(find);
        }
    }

    /// One of a kind, set up so that something is seen of it.
    fn fresh_node(&self, kind: Kind) -> Node {
        let n = Node::new(kind, kind.facts().name);
        let first = |s: Shelf| self.project.names(s).into_iter().next().unwrap_or_default();
        match kind {
            Kind::Model => n.with("model", first(Shelf::Models)),
            Kind::Sprite => n.with("sprite", first(Shelf::Sprites)),
            _ => n,
        }
    }

    /// Adds a node to the chosen one: at a place of the world, or where the view looks.
    pub(super) fn add(&mut self, mut node: Node, at: Option<glam::Vec3>) {
        let Some(scene) = self.sheet() else { return };
        // (What is dropped into the view goes to the top; what is added goes into the chosen one.)
        let top = scene.top().map_or(0, |t| t.id);
        let under = if at.is_some() { top } else { self.node().map_or(top, |n| n.id) };
        let on = scene.spot(under);
        if let Some(at) = at.or_else(|| (under == top && node.kind.facts().group != Group::Screen).then(|| self.orbit_ground())) {
            // Boxes have their place in the middle; new ones stand on the ground all the same.
            let half = if matches!(node.kind, Kind::Solid | Kind::Body | Kind::Zone | Kind::Mover) { node.vec("size").y * 0.5 } else { 0.0 };
            node.place.at = on.inward(at + glam::Vec3::Y * half);
        }
        self.plant(vec![node], under);
        self.hear.push(Hear::Click(1));
    }

    // ---- The box for a name ----

    pub(super) fn namer(&mut self, ctx: &egui::Context) {
        let Some(mut naming) = self.tree.naming.take() else { return };
        let (title, free) = match &naming.what {
            Named::Node(_) => ("Rename".to_string(), true),
            Named::New(s) => (format!("New {}", theme::nice(&s.one())), false),
            Named::Thing(s, _) => (format!("Rename this {}", theme::nice(&s.one())), false),
            Named::ScriptFor(_) => ("New script".into(), false),
            Named::SceneOf(_) => ("New scene".into(), false),
        };
        let mut done = false;
        let mut close = false;
        let modal = egui::Modal::new("naming".into()).frame(parts::card()).show(ctx, |ui| {
            let whole = matches!(naming.what, Named::New(Shelf::Models));
            ui.set_width(if whole { 500.0 } else { 320.0 });
            theme::head(ui, &title);
            if whole {
                super::model::starters(ui, &mut self.model.boxes, &mut self.tree.starter);
            }
            let id = egui::Id::new("its name");
            if naming.fresh {
                naming.fresh = false;
                let mut state = egui::text_edit::TextEditState::default();
                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(naming.text.chars().count()))));
                state.store(ctx, id);
            }
            ui.add(theme::line(&mut naming.text, "Its name").id(id)).request_focus();
            let name = if free { naming.text.trim().to_string() } else { clean(&naming.text) };
            if !free && !name.is_empty() && name != naming.text {
                ui.label(theme::dim(format!("It will be called {name}")));
            }
            ui.horizontal(|ui| {
                done = theme::hot(ui, None, "OK").clicked() || ui.input(|i| i.key_pressed(K::Enter));
                close = theme::press(ui, None, "Cancel", theme::Press::Plain).clicked();
            });
        });
        if done {
            let name = if free { naming.text.trim().to_string() } else { clean(&naming.text) };
            if name.is_empty() {
                self.say("It needs a name", true);
                self.tree.naming = Some(naming);
                return;
            }
            self.named(naming.what, name);
        } else if !close && !modal.should_close() {
            self.tree.naming = Some(naming);
        }
    }

    fn named(&mut self, what: Named, name: String) {
        match what {
            Named::Node(id) => {
                if let Some(n) = self.sheet().and_then(|s| s.node(id)).cloned() {
                    let mut edits = self.follow_node(&n, &name);
                    edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(Node { name, ..n }), before: None });
                    self.edit(edits);
                }
            }
            Named::New(shelf) => {
                let name = self.project.free_name(shelf, &name);
                let json = |v: &dyn erased::Json| v.json();
                let text = match shelf {
                    Shelf::Scenes => json(&Scene::new(Node::new(Kind::Group, nice(&name)))),
                    Shelf::Scripts => format!("--- What this does.\n\nfunction start()\n    print(\"hello from {name}\")\nend\n"),
                    Shelf::Models => json(&(oz_lathe::kit::STARTERS[self.tree.starter.min(oz_lathe::kit::STARTERS.len() - 1)].1)()),
                    Shelf::Sprites => json(&Sprite::default()),
                    Shelf::Sounds => json(&Sound::preset("coin", self.clock.to_bits() as u64)),
                    Shelf::Songs => json(&Song::dream(self.clock.to_bits() as u64)),
                    Shelf::Tiles => json(&Tiles::default()),
                };
                self.edit(vec![Edit::Thing { shelf, name: name.clone(), text: Some(text) }]);
                self.settle(false);
                self.show(shelf, &name);
            }
            Named::Thing(shelf, was) => {
                if was == name {
                    return;
                }
                let name = self.project.free_name(shelf, &name);
                let mut edits = vec![Edit::Thing { shelf, name: name.clone(), text: self.project.text(shelf, &was) }, Edit::Thing { shelf, name: was.clone(), text: None }];
                edits.extend(self.follow_name(shelf, &was, &name));
                self.edit(edits);
                self.settle(false);
                self.show(shelf, &name);
            }
            Named::ScriptFor(id) => {
                let Some(n) = self.sheet().and_then(|s| s.node(id)).cloned() else { return };
                let name = self.project.free_name(Shelf::Scripts, &name);
                let edits = vec![
                    Edit::Thing { shelf: Shelf::Scripts, name: name.clone(), text: Some(starter(&n)) },
                    Edit::Node { scene: self.scene.clone(), node: Box::new(Node { script: name.clone(), ..n }), before: None },
                ];
                self.edit(edits);
                self.settle(false);
                self.show(Shelf::Scripts, &name);
                // (So that one can type at once.)
                self.code.go(1);
            }
            Named::SceneOf(id) => {
                let Some(s) = self.sheet().cloned() else { return };
                let Some(n) = s.node(id).filter(|n| n.parent != 0).cloned() else { return self.say("The top is a scene already", true) };
                let name = self.project.free_name(Shelf::Scenes, &name);
                let mut new = Scene { nodes: s.branch(id).iter().filter_map(|i| s.node(*i).cloned()).collect() };
                new.nodes[0].parent = 0;
                new.nodes[0].place = Default::default();
                let there = Node { id, parent: n.parent, name: n.name.clone(), place: n.place, ..Node::new(Kind::Scene, "") }.with("scene", name.clone());
                let scene = self.scene.clone();
                self.edit(vec![
                    Edit::Thing { shelf: Shelf::Scenes, name: name.clone(), text: serde_json::to_string_pretty(&new).ok() },
                    Edit::Cut { scene: scene.clone(), id },
                    Edit::Node { scene, node: Box::new(there), before: None },
                ]);
                self.say(format!("{} is a scene now, and can be used again and again", theme::nice(&name)), false);
            }
        }
    }

    /// The variables a node can be given: those of its script, or of the one on top of the scene
    /// it stands for.
    fn exports_of(&self, n: &Node) -> Vec<Export> {
        let inner = (n.kind == Kind::Scene && n.script.is_empty()).then(|| self.project.scenes.get(&n.text("scene"))?.top()).flatten();
        let script = inner.map_or(&n.script, |t| &t.script);
        self.project.scripts.get(script).map_or(Vec::new(), |t| facts(t).exports)
    }
    /// A node of the open scene gets another name: whoever meant it by the old one goes along,
    /// unless another node has that one too.
    pub(super) fn follow_node(&self, n: &Node, name: &str) -> Vec<Edit> {
        let Some(s) = self.sheet().filter(|s| s.nodes.iter().filter(|o| o.name == n.name).count() == 1) else { return Vec::new() };
        s.nodes.iter().filter(|o| o.id != n.id).filter_map(|o| {
            let mut new = o.clone();
            for p in o.kind.props().filter(|p| p.sort == Sort::Node && o.text(p.name) == n.name) {
                new.set(p.name, name);
            }
            for e in self.exports_of(o).into_iter().filter(|e| e.sort == Sort::Node) {
                if o.vars.get(&e.name).is_some_and(|v| v.text() == n.name) {
                    new.vars.insert(e.name, Value::Text(name.into()));
                }
            }
            (new != *o).then(|| Edit::Node { scene: self.scene.clone(), node: Box::new(new), before: None })
        }).collect()
    }

    /// Whoever meant it by its old name means it by the new one.
    fn follow_name(&self, shelf: Shelf, was: &str, name: &str) -> Vec<Edit> {
        let mut edits = Vec::new();
        for (scene, s) in &self.project.scenes {
            for n in &s.nodes {
                let mut new = n.clone();
                if shelf == Shelf::Scripts && n.script == was {
                    new.script = name.into();
                }
                for p in n.kind.props().filter(|p| p.sort == oz_lathe::doc::Sort::Of(shelf)) {
                    if n.text(p.name) == was {
                        new.set(p.name, name);
                    }
                }
                for e in self.exports_of(n).into_iter().filter(|e| e.sort == Sort::Of(shelf)) {
                    if n.vars.get(&e.name).is_some_and(|v| v.text() == was) {
                        new.vars.insert(e.name, Value::Text(name.into()));
                    }
                }
                if new != *n {
                    // (The scene itself may be what gets the new name.)
                    let scene = if shelf == Shelf::Scenes && scene == was { name } else { scene };
                    edits.push(Edit::Node { scene: scene.into(), node: Box::new(new), before: None });
                }
            }
        }
        if matches!(shelf, Shelf::Models | Shelf::Sprites) {
            let of = |t: &oz_lathe::assets::Tile| if shelf == Shelf::Models { t.model == was } else { t.sprite == was };
            for (set, tiles) in self.project.tiles.iter().filter(|(_, t)| t.tiles.iter().any(of)) {
                let mut new = tiles.clone();
                new.tiles.iter_mut().filter(|t| of(t)).for_each(|t| if shelf == Shelf::Models { t.model = name.into() } else { t.sprite = name.into() });
                edits.push(Edit::Thing { shelf: Shelf::Tiles, name: set.clone(), text: serde_json::to_string_pretty(&new).ok() });
            }
        }
        let mut about = self.project.about.clone();
        if shelf == Shelf::Scenes {
            about.levels.iter_mut().chain([&mut about.start]).filter(|l| *l == was).for_each(|l| *l = name.into());
        }
        if shelf == Shelf::Songs && about.song == was {
            about.song = name.into();
        }
        if about != self.project.about {
            edits.push(Edit::About(Box::new(about)));
        }
        edits
    }
}

/// Anything that can be written, for one table of all shelves.
mod erased {
    pub trait Json {
        fn json(&self) -> String;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> String {
            serde_json::to_string_pretty(self).unwrap_or_default()
        }
    }
}

/// `sky_island` as people write it.
pub fn nice(name: &str) -> String {
    let words = name.replace('_', " ");
    let mut c = words.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// What a new script begins with: something that works for its kind of node.
fn starter(n: &Node) -> String {
    let what = match n.kind {
        Kind::Walker => "local power = export(\"power\", 8, \"How hard it is thrown.\", 1, 30)\n\nfunction tick(dt)\n    if self.player and self.player:hit(\"use\") then\n        self:push(self.ahead * power + vec(0, 3, 0))\n    end\nend\n",
        Kind::Zone => "function enter(who)\n    print(who.name, \"is here\")\n    fx.burst(self.at, \"gold\")\nend\n",
        Kind::Body | Kind::Model | Kind::Solid | Kind::Sprite => "local speed = export(\"speed\", 90, \"How fast it turns, in degrees a second.\", 0, 720)\n\nfunction tick(dt)\n    self.own_turn += vec(0, speed * dt, 0)\nend\n",
        _ => "function start()\n    wait(1)\n    print(\"a second has passed\")\nend\n",
    };
    format!("--- What {} does.\n\n{what}", n.name)
}
