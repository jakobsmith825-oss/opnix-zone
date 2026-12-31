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

/// How tall a line of the tree is, and how far in what is inside of it stands, in points.
const TALL: f32 = 22.0;
const STEP: f32 = 14.0;

/// A line of the tree.
#[derive(Clone, Copy)]
struct Row<'a> {
    node: &'a Node,
    deep: usize,
    /// There is something in it.
    kids: bool,
    shut: bool,
}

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
    /// What is looked for among the nodes.
    look_for: String,
    /// Who was chosen last when it was drawn last.
    shown: Option<Id>,
    /// Which part is in sight: its top and its height.
    sight: (f32, f32),
    /// Where the next one is to stand, if that was said.
    place: Option<glam::Vec3>,
    /// Which whole model a new one begins as.
    starter: usize,
}

impl Tree {
    /// Asks what to add, to stand there.
    pub fn add_at(&mut self, at: Option<glam::Vec3>) {
        (self.adding, self.place) = (Some(String::new()), at);
    }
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
    /// One more like it.
    CopyOf(Shelf, String),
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
    /// All from the one chosen last to this one.
    Reach(Id),
    /// It becomes another kind.
    Become(Id, Kind),
    /// Something from a shelf was let go on it.
    Drop(Id, Carried),
}

/// The lines of a node's menu; gives what was asked for.
fn node_acts(ui: &mut egui::Ui, n: &Node, p: &oz_lathe::project::Project) -> Option<Deed> {
    let mut deed = None;
    let groups: [&[(&str, &str)]; 4] = [
        &[("Add inside  (Ctrl+A)", "add"), ("Rename  (F2)", "name"), ("Double  (Ctrl+D)", "double"), ("Group  (Ctrl+G)", "group")],
        &[("Copy  (Ctrl+C)", "copy"), ("Cut  (Ctrl+X)", "cut"), ("Paste inside  (Ctrl+V)", "paste")],
        &[("New script for it", "script"), ("Copy how a script finds it", "path"), ("Make a scene of it", "scene")],
        &[("Show in the view  (F)", "look"), ("Hide or show  (H)", "hide"), ("Fasten or free  (L)", "lock"), ("Remove  (Del)", "gone")],
    ];
    for (i, lines) in groups.iter().enumerate() {
        if i > 0 {
            parts::rule(ui);
        }
        for (word, id) in *lines {
            if parts::act(ui, word).clicked() {
                deed = Some(Deed::Menu(n.id, id));
            }
        }
        if i == 2 {
            if let Some(scene) = Some(n.text("scene")).filter(|s| matches!(n.kind, Kind::Scene | Kind::Start | Kind::Spawner) && p.scenes.contains_key(s)) && parts::act(ui, if n.kind == Kind::Start { "Open the player's scene" } else { "Open its scene" }).clicked() {
                deed = Some(Deed::Drop(0, Carried(Shelf::Scenes, scene)));
            }
            parts::more(ui, "Make it another kind", |ui| {
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for k in Kind::ALL.iter().filter(|k| k.flat() == n.kind.flat() && **k != n.kind) {
                        let r = parts::Entry::new(false, k.facts().name).inset(28.0).show(ui);
                        icons::draw(ui.painter(), Icon::Kind(*k), r.rect.left_center() + vec2(14.0, 0.0), 14.0, theme::of_group(k.facts().group));
                        if r.clicked() {
                            deed = Some(Deed::Become(n.id, *k));
                            ui.close();
                        }
                    }
                });
            });
        }
    }
    deed
}

impl Desk {
    pub(super) fn tree(&mut self, ui: &mut egui::Ui) {
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            theme::head(ui, &theme::nice(&self.scene));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::hot(ui, Icon::Plus, "Add").tip("Adds a node to the one that is chosen (Ctrl+A)").clicked() {
                    self.tree.adding = Some(String::new());
                }
                let r = theme::sign(ui, Icon::Down, "Open and close branches");
                parts::popup(&r).show(|ui| {
                    ui.set_max_width(parts::MENU);
                    if parts::act(ui, "Close all branches").clicked() {
                        self.fold_all(true);
                    }
                    if parts::act(ui, "Open all branches").clicked() {
                        self.fold_all(false);
                    }
                });
            });
        });
        // (The project is held, not copied: this is done for every picture.)
        let project = self.project.clone();
        let Some(scene) = project.scenes.get(&self.scene) else { return };
        // (A few are found by looking.)
        const MANY: usize = 12;
        if scene.nodes.len() > MANY {
            ui.add(theme::line(&mut self.tree.look_for, "Find: a name or a kind").finds());
        } else {
            self.tree.look_for.clear();
        }
        // Who was chosen elsewhere, in the view or by a search, is shown here as well.
        let last = self.chosen.last().copied();
        let reveal = last != self.tree.shown && last.is_some();
        if reveal && let Some(id) = last {
            let mut at = scene.node(id).map_or(0, |n| n.parent);
            for _ in 0..scene.nodes.len() {
                let Some(n) = scene.node(at) else { break };
                self.tree.shut.remove(&(self.scene.clone(), at));
                at = n.parent;
            }
        }
        self.tree.shown = last;
        let rows = self.lines_of(scene);
        let mut deeds = Vec::new();
        let mut area = egui::ScrollArea::both().id_salt("tree").auto_shrink(false);
        if reveal && let Some(i) = rows.iter().position(|r| Some(r.node.id) == last) {
            // (Only if it is not in sight.)
            let (top, tall) = self.tree.sight;
            let y = i as f32 * TALL;
            if y < top || y + TALL > top + tall {
                area = area.vertical_scroll_offset((y - tall * 0.4).max(0.0));
            }
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        // (Only those in sight are drawn: a large scene costs no more than a small one.)
        let out = area.show_viewport(ui, |ui, seen| {
            let wide = rows.iter().map(|r| r.deep).max().unwrap_or(0) as f32 * STEP + 130.0;
            let whole = vec2(ui.available_width().max(wide), (rows.len() as f32 * TALL + 30.0).max(ui.available_height()));
            let (rect, rest) = ui.allocate_exact_size(whole, Sense::click());
            let first = (seen.top() / TALL).max(0.0) as usize;
            let last = ((seen.bottom() / TALL).ceil() as usize + 1).min(rows.len());
            for (i, r) in rows.iter().enumerate().take(last).skip(first) {
                let at = egui::Rect::from_min_size(rect.min + vec2(0.0, i as f32 * TALL), vec2(rect.width(), TALL));
                self.branch(ui, r, at, &mut deeds);
            }
            // Below everything: lets go of what is chosen.
            if rest.clicked() {
                self.chosen.clear();
            }
        });
        self.tree.sight = (out.state.offset.y, out.inner_rect.height());
        for deed in deeds {
            self.tree_deed(scene, &rows, deed);
        }
        if !ui.ctx().text_edit_focused() && !self.held && !self.boxed && !self.screen.on {
            // Up and down through what is seen; left and right close and open.
            let hit = |k| ui.input_mut(|i| super::keys::struck(i, M::NONE, k));
            let step = hit(K::ArrowDown) as i32 - hit(K::ArrowUp) as i32;
            let at = self.chosen.last().and_then(|c| rows.iter().position(|r| r.node.id == *c));
            if step != 0 && !rows.is_empty() {
                let at = at.map_or(0, |i| (i as i32 + step).clamp(0, rows.len() as i32 - 1) as usize);
                self.chosen = vec![rows[at].node.id];
            }
            let (left, right) = (hit(K::ArrowLeft), hit(K::ArrowRight));
            if let Some(r) = at.map(|i| &rows[i]) {
                let key = (self.scene.clone(), r.node.id);
                match (left, right) {
                    (true, _) if r.kids && !r.shut => { self.tree.shut.insert(key); }
                    (true, _) if r.node.parent != 0 => self.chosen = vec![r.node.parent],
                    (_, true) if r.shut => { self.tree.shut.remove(&key); }
                    (_, true) if r.kids => self.chosen = rows.iter().find(|k| k.node.parent == r.node.id).map(|k| k.node.id).into_iter().collect(),
                    _ => {}
                }
            }
        }
    }

    fn fold_all(&mut self, shut: bool) {
        let scene = self.scene.clone();
        self.tree.shut.retain(|s| s.0 != scene);
        if shut && let Some(s) = self.project.scenes.get(&scene) {
            let holders: BTreeSet<Id> = s.nodes.iter().map(|n| n.parent).collect();
            // (The top stays open, or there would be nothing to see.)
            self.tree.shut.extend(s.nodes.iter().filter(|n| n.parent != 0 && holders.contains(&n.id)).map(|n| (scene.clone(), n.id)));
        }
    }

    /// The lines of the tree from top to bottom: what is in no closed branch, or what is looked
    /// for with all it stands in.
    fn lines_of<'a>(&self, scene: &'a Scene) -> Vec<Row<'a>> {
        let mut kids: std::collections::HashMap<Id, Vec<&Node>> = Default::default();
        for n in scene.nodes.iter().filter(|n| n.parent != n.id) {
            kids.entry(n.parent).or_default().push(n);
        }
        let words = self.tree.look_for.trim().to_lowercase();
        let only: Option<BTreeSet<Id>> = (!words.is_empty()).then(|| {
            let mut all = BTreeSet::new();
            for n in scene.nodes.iter().filter(|n| n.name.to_lowercase().contains(&words) || n.kind.facts().name.to_lowercase().contains(&words) || n.groups.iter().any(|g| g.contains(&words))) {
                let mut at = Some(n);
                while let Some(n) = at.filter(|n| all.insert(n.id)) {
                    at = scene.node(n.parent);
                }
            }
            all
        });
        let mut out = Vec::new();
        let mut todo: Vec<(&Node, usize)> = scene.top().map(|t| (t, 0)).into_iter().collect();
        while let Some((node, deep)) = todo.pop() {
            if only.as_ref().is_some_and(|o| !o.contains(&node.id)) {
                continue;
            }
            let own = kids.get(&node.id).map_or(&[][..], |k| k);
            let shut = only.is_none() && !own.is_empty() && self.tree.shut.contains(&(self.scene.clone(), node.id));
            out.push(Row { node, deep, kids: !own.is_empty(), shut });
            if !shut {
                todo.extend(own.iter().rev().map(|k| (*k, deep + 1)));
            }
        }
        out
    }

    fn branch(&self, ui: &mut egui::Ui, line: &Row, rect: egui::Rect, deeds: &mut Vec<Deed>) {
        let Row { node: n, deep, kids, shut } = *line;
        let row = ui.interact(rect, ui.id().with(("node", n.id)), Sense::click_and_drag());
        let on = self.chosen.contains(&n.id);
        let painter = ui.painter();
        let k = ui.ctx().animate_bool_with_time(row.id, row.hovered(), parts::QUICK);
        if on {
            parts::glow(painter, rect.intersect(ui.clip_rect()), theme::ROUND, 0.06 * k);
        } else if k > 0.0 {
            painter.rect_filled(rect, theme::ROUND, theme::STRIP.gamma_multiply(k));
        }
        let x = rect.left() + 4.0 + deep as f32 * STEP;
        // Thin lines show what is inside of what.
        for i in 0..deep {
            painter.vline(rect.left() + 8.0 + i as f32 * STEP, rect.y_range(), egui::Stroke::new(1.0, theme::PLATE));
        }
        if kids {
            let spot = egui::Rect::from_center_size(egui::pos2(x + 4.0, rect.center().y), vec2(14.0, TALL));
            let r = ui.interact(spot, row.id.with("shut"), Sense::click());
                        icons::draw(painter, if shut { Icon::Right } else { Icon::Down }, spot.center(), 9.0, if r.hovered() { HOT } else { theme::SOFT });
            if r.clicked() {
                deeds.push(Deed::Shut(n.id));
            }
        }
        let f = n.kind.facts();
        let c = theme::of_group(f.group);
        icons::draw(painter, Icon::Kind(n.kind), egui::pos2(x + 20.0, rect.center().y), 14.0, if n.hidden { theme::FAINT } else { c });
        let words = painter.text(egui::pos2(x + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, &n.name, egui::FontId::proportional(14.0), if n.hidden { theme::FAINT } else { INK });
        // On the right: its script, and whether it is drawn.
        let mut right = ui.clip_rect().right().min(rect.right()) - 10.0;
        if (row.hovered() || n.hidden) && deep > 0 {
            let eye = egui::Rect::from_center_size(egui::pos2(right, rect.center().y), vec2(16.0, TALL));
            icons::draw(painter, if n.hidden { Icon::Shut } else { Icon::Eye }, eye.center(), 14.0, if n.hidden { BAD } else { DIM });
            if ui.interact(eye, row.id.with("eye"), Sense::click()).tip("Drawn or not (H)").clicked() {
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
            let m = ui.input(|i| i.modifiers);
            deeds.push(if m.shift { Deed::Reach(n.id) } else { Deed::Choose(n.id, m.command) });
        }
        if row.double_clicked() {
            deeds.push(Deed::Menu(n.id, "look"));
        }
        if row.secondary_clicked() && !on {
            deeds.push(Deed::Choose(n.id, false));
        }
        row.context_menu(|ui| {
            ui.set_max_width(parts::MENU);
            if let Some(what) = node_acts(ui, n, &self.project) {
                deeds.push(what);
            }
        });
        // Dragged onto another: into it, or before it when dropped on its upper edge.
        if deep > 0 {
            row.dnd_set_drag_payload(n.id);
        }
        if row.dragged() && let Some(p) = ui.ctx().pointer_interact_pos() {
            let many = if on { self.chosen.len() } else { 1 };
            ui.ctx().debug_painter().text(p + vec2(14.0, 10.0), egui::Align2::LEFT_TOP, if many > 1 { format!("{} and {} more", n.name, many - 1) } else { n.name.clone() }, theme::heavy(12.0), HOT);
        }
        if let (Some(p), Some(_)) = (ui.input(|i| i.pointer.interact_pos()), row.dnd_hover_payload::<Id>()) {
            let before = deep > 0 && p.y < rect.top() + TALL * 0.3;
            let line = egui::Stroke::new(2.0, HOT);
            if before { painter.hline(rect.x_range(), rect.top(), line); } else { painter.rect_stroke(rect, 3.0, line, egui::StrokeKind::Inside); }
            if let Some(who) = row.dnd_release_payload::<Id>() {
                deeds.push(if before { Deed::Move(*who, n.parent, Some(n.id)) } else { Deed::Move(*who, n.id, Some(oz_lathe::edit::LAST)) });
            }
        }
        // (What is on a shelf can be let go here as well.)
        if row.dnd_hover_payload::<Carried>().is_some() {
            painter.rect_stroke(rect, 3.0, egui::Stroke::new(2.0, HOT), egui::StrokeKind::Inside);
            if let Some(c) = row.dnd_release_payload::<Carried>() {
                deeds.push(Deed::Drop(n.id, (*c).clone()));
            }
        }
        let script = if n.script.is_empty() { String::new() } else { format!("\nScript: {}", n.script) };
        row.on_hover_text_at_pointer(format!("{}: {}{script}", f.name, f.about.lines().next().unwrap_or("")));
    }

    /// The menu of a node, for wherever it is seen.
    pub(super) fn node_menu(&mut self, ui: &mut egui::Ui, id: Id) {
        let project = self.project.clone();
        let Some(scene) = project.scenes.get(&self.scene) else { return };
        if let Some(n) = scene.node(id) && let Some(deed) = node_acts(ui, n, &project) {
            self.tree_deed(scene, &[], deed);
        }
    }

    // ---- What keys do ----

    /// The box for the name of the one chosen last.
    pub(super) fn rename(&mut self) {
        if let Some(n) = self.node() {
            self.tree.naming = Some(Naming { what: Named::Node(n.id), text: n.name.clone(), fresh: true });
        }
    }
    /// The chosen one changes places with the one above it, or below.
    pub(super) fn shift(&mut self, up: bool) {
        let Some(s) = self.sheet() else { return };
        let Some(n) = self.node().filter(|n| n.parent != 0) else { return };
        let all: Vec<Id> = s.kids(n.parent).map(|k| k.id).collect();
        let Some(i) = all.iter().position(|k| *k == n.id) else { return };
        let before = if up { i.checked_sub(1).map(|i| all[i]) } else if i + 1 < all.len() { Some(all.get(i + 2).copied().unwrap_or(oz_lathe::edit::LAST)) } else { None };
        if let Some(before) = before {
            self.edit(vec![Edit::Node { scene: self.scene.clone(), node: Box::new(n.clone()), before: Some(before) }]);
        }
    }
    /// How a script finds the chosen one, for the clipboard.
    pub(super) fn copy_path(&mut self) {
        let Some(n) = self.node() else { return };
        let words = format!("world.find(\"{}\")", n.name);
        self.say(format!("{words} can be put into a script now"), false);
        self.words = Some(words);
    }
    /// The box for the name of a copy of this scene.
    pub(super) fn save_scene_as(&mut self) {
        self.tree.naming = Some(Naming { what: Named::CopyOf(Shelf::Scenes, self.scene.clone()), text: self.project.free_name(Shelf::Scenes, &self.scene), fresh: true });
    }
    /// What was copied, at a place of the world.
    pub(super) fn paste_at(&mut self, at: Option<glam::Vec3>) {
        let Some(at) = at else { return };
        let mut nodes = self.clipboard.clone();
        let Some(by) = nodes.first().map(|n| at - n.place.at) else { return };
        let heads: BTreeSet<Id> = nodes.iter().map(|n| n.id).collect();
        // (Several keep the distances between them.)
        nodes.iter_mut().filter(|n| !heads.contains(&n.parent)).for_each(|n| n.place.at += by);
        let top = self.sheet().and_then(Scene::top).map_or(0, |t| t.id);
        self.plant(nodes, top);
    }

    fn tree_deed(&mut self, scene: &Scene, rows: &[Row], deed: Deed) {
        match deed {
            Deed::Reach(id) => {
                let at = |id: Id| rows.iter().position(|r| r.node.id == id);
                if let (Some(a), Some(b)) = (self.chosen.last().and_then(|c| at(*c)), at(id)) {
                    // (From where one began: that one stays the last.)
                    let from = rows[a].node.id;
                    self.chosen = rows[a.min(b)..=a.max(b)].iter().map(|r| r.node.id).filter(|i| *i != from).chain([from]).collect();
                    self.tree.shown = Some(from);
                } else {
                    self.choose(id, false);
                }
            }
            Deed::Become(id, kind) => {
                if let Some(n) = scene.node(id) {
                    let mut new = Node { kind, ..n.clone() };
                    new.props.retain(|k, _| kind.props().any(|p| p.name == k));
                    self.put_node(new);
                }
            }
            Deed::Drop(0, Carried(shelf, name)) => self.show(shelf, &name),
            Deed::Drop(id, Carried(shelf, name)) => {
                let Some(n) = scene.node(id).cloned() else { return };
                let make = |kind, prop: &str| Node::new(kind, nice(&name)).with(prop, name.clone());
                let new = match shelf {
                    Shelf::Scripts => return self.put_node(Node { script: name.clone(), vars: Default::default(), ..n }),
                    Shelf::Scenes if name == self.scene => return self.say("A scene cannot stand in itself", true),
                    Shelf::Scenes => make(Kind::Scene, "scene"),
                    Shelf::Models if n.kind == Kind::Model => return self.put_node(n.with("model", name.clone())),
                    Shelf::Models => make(Kind::Model, "model"),
                    Shelf::Sprites if n.kind == Kind::Sprite => return self.put_node(n.with("sprite", name.clone())),
                    Shelf::Sprites => make(Kind::Sprite, "sprite"),
                    Shelf::Tiles => make(Kind::Grid, "tiles"),
                    Shelf::Sounds | Shelf::Songs => return,
                };
                self.plant(vec![new], id);
            }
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
                // (One of several that are chosen takes the others along.)
                let all = if self.chosen.contains(&id) { self.roots() } else { vec![id] };
                let top = scene.top().map_or(0, |t| t.id);
                let mut edits = Vec::new();
                for id in all.into_iter().filter(|i| *i != top) {
                    let Some(n) = scene.node(id) else { continue };
                    if id == to || scene.within(to, id) {
                        return self.say("Nothing stands in itself", true);
                    }
                    // It stays where it is in the world.
                    let (on, now) = (scene.spot(to), scene.spot(id));
                    let mut n = n.clone();
                    n.parent = to;
                    n.place = oz_lathe::scene::Place { at: on.inward(now.at), turn: oz_lathe::scene::degrees(on.turn.inverse() * now.turn), size: now.size / on.size.map(|k| if k.abs() < 1e-4 { 1e-4_f32.copysign(k) } else { k }) };
                    edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: before.filter(|b| *b != id) });
                }
                self.edit(edits);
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
                    "name" => self.rename(),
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
                    "hide" => self.hide_or_show(),
                    "path" => self.copy_path(),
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
                    if theme::press_wide(ui, Icon::Shelf(s), "", how, each).tip(theme::nice(s.folder())).clicked() {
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
                self.say(format!("{} is gone. Undo brings it back", theme::nice(name)), false);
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
        let place = egui::Modal::default_area("adding".into()).anchor(egui::Align2::CENTER_TOP, vec2(0.0, 70.0)).default_size([740.0, 620.0]);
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
                            ui.label(RichText::new(theme::nice(g.title().to_lowercase())).font(theme::heavy(11.0)).color(theme::of_group(g)));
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
            let at = self.tree.place.take();
            self.add(node, at);
        } else if !close && !modal.should_close() {
            self.tree.adding = Some(find);
        } else {
            self.tree.place = None;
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
        // (And beside it when it is one more of the same: a box inside a box would not be seen.)
        let seen = |k: Kind| k.solid() || matches!(k, Kind::Model | Kind::Sprite | Kind::Robot);
        let beside = self.node().filter(|n| at.is_none() && seen(node.kind) && n.kind == node.kind && n.parent != 0).map(|n| (n.parent, n.id));
        let under = if at.is_some() { top } else { beside.map_or_else(|| self.node().map_or(top, |n| n.id), |b| b.0) };
        let at = at.or_else(|| beside.map(|b| self.free_beside(b.1)));
        let on = scene.spot(under);
        if let Some(at) = at.or_else(|| (under == top && node.kind.facts().group != Group::Screen).then(|| self.orbit_ground())) {
            // Boxes have their place in the middle; new ones stand on the ground all the same.
            let half = if beside.is_some() { 0.0 } else if matches!(node.kind, Kind::Solid | Kind::Body | Kind::Zone | Kind::Mover) { node.vec("size").y * 0.5 } else { 0.0 };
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
            Named::New(s) => (format!("New {}", theme::nice(s.one())), false),
            Named::Thing(s, _) => (format!("Rename this {}", theme::nice(s.one())), false),
            Named::CopyOf(s, _) => (format!("Save this {} as", s.one()), false),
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
            Named::CopyOf(shelf, of) => {
                let name = self.project.free_name(shelf, &name);
                self.edit(vec![Edit::Thing { shelf, name: name.clone(), text: self.project.text(shelf, &of) }]);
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
                self.say(format!("{} is a scene now, and can be used again and again", theme::nice(name)), false);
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
