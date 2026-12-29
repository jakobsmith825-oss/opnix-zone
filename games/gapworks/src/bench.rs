//! The workbench, without a pixel of it: tools, ghosts, selection, undo. Everything here works
//! on a ray and a click, so tests drive it exactly as a mouse or a stick-moved pointer does.

use bevy::math::{IVec3, Vec3};
use oz_brick::{
    build::{Belt, Build, Finish, Part, PartId, Rope, RopeKind, Source, Sticker, Wire},
    catalog::{def, kind},
    grid::Orient,
    part::{Device, Family, Material, PartDef},
};

/// Half the size of the mat, in cells.
pub const MAT: IVec3 = IVec3::new(24, 26, 14);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Build,
    Select,
    Paint,
    Sticker,
    Link,
    Wire,
    Rope,
    Bungee,
    Belt,
    Erase,
}

impl Tool {
    pub const ALL: [Tool; 10] = [Tool::Build, Tool::Select, Tool::Paint, Tool::Sticker, Tool::Link, Tool::Wire, Tool::Rope, Tool::Bungee, Tool::Belt, Tool::Erase];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Build => "Build",
            Tool::Select => "Select",
            Tool::Paint => "Paint",
            Tool::Sticker => "Sticker",
            Tool::Link => "Loosen",
            Tool::Wire => "Wire",
            Tool::Rope => "Rope",
            Tool::Bungee => "Bungee",
            Tool::Belt => "Belt",
            Tool::Erase => "Erase",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Tool::Build => "Pick a part, point at a face, click. R, T and Y turn it.",
            Tool::Select => "Click a part. Shift adds. G picks it up, Ctrl D copies it.",
            Tool::Paint => "Click a part to paint it. Alt-click picks up its paint.",
            Tool::Sticker => "Click a face. Click again to take it off. R turns it.",
            Tool::Link => "Click two touching parts to let them slide past each other, or to lock them again.",
            Tool::Wire => "Pick a channel, or click a sensor. Then click what it should power.",
            Tool::Rope => "Click two parts with rope eyes. Winches and hooks have one too.",
            Tool::Bungee => "Like rope, but it stretches and pulls back.",
            Tool::Belt => "Click two pulleys that face the same way.",
            Tool::Erase => "Click a part to remove it.",
        }
    }
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// None = the mat.
    pub part: Option<PartId>,
    pub cell: IVec3,
    pub dir: IVec3,
}

/// Some parts and everything between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    pub parts: Vec<Part>,
    wires: Vec<Wire>,
    ropes: Vec<Rope>,
    belts: Vec<Belt>,
    cuts: Vec<(PartId, PartId)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Placed,
    Removed,
    Clicked,
    Painted,
    Refused(&'static str),
}

pub struct Bench {
    pub build: Build,
    undo: Vec<Build>,
    redo: Vec<Build>,
    pub tool: Tool,
    pub part: u16,
    /// The player's own turning, on top of the automatic one.
    pub spin: Orient,
    pub colour: [u8; 3],
    /// New parts take the brush colour instead of their own.
    pub brush: bool,
    pub material: Option<Material>,
    pub finish: Finish,
    pub picture: u8,
    pub picture_turn: u8,
    pub selected: Vec<PartId>,
    /// A copied, duplicated or lifted group in hand.
    pub hand: Option<Clip>,
    /// The build before a group was lifted, to put back on Escape.
    lifted: Option<Build>,
    pub clipboard: Option<Clip>,
    pub first: Option<PartId>,
    pub channel: u8,
    pub mirror: bool,
    pub auto_turn: bool,
    pub keep_part: bool,
    pub drawer: Family,
    pub hover: Option<Hit>,
    /// Parts about to be placed, and whether they fit.
    pub ghost: Vec<(Part, bool)>,
    /// Counts changes, for saving and redrawing.
    pub version: u64,
    /// Parts the player owns: unlock level up to this.
    pub owned: u8,
    /// What the level does not allow.
    pub limit: oz_brick::level::Limit,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            build: Build { name: "My machine".into(), ..Build::default() }, undo: Vec::new(), redo: Vec::new(), tool: Tool::Build, part: kind("beam8"), spin: Orient(0), colour: [0xd8, 0x3a, 0x2f], brush: false,
            material: None, finish: Finish::Gloss, picture: 0, picture_turn: 0, selected: Vec::new(), hand: None, lifted: None, clipboard: None, first: None, channel: 0, mirror: false,
            auto_turn: true, keep_part: true, drawer: Family::Beams, hover: None, ghost: Vec::new(), version: 1, owned: 0, limit: Default::default(),
        }
    }
}

impl Bench {
    pub fn load(&mut self, build: Build) {
        self.checkpoint();
        self.build = build;
        self.drop_hand();
        self.selected.clear();
        self.first = None;
    }

    /// Starts afresh without a way back (another slot, another mode).
    pub fn open(&mut self, build: Build) {
        self.load(build);
        self.undo.clear();
        self.redo.clear();
    }

    pub fn owns(&self, d: &PartDef) -> bool {
        d.unlock <= self.owned && self.limit.allows(d)
    }

    fn checkpoint(&mut self) {
        self.undo.push(self.build.clone());
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.version += 1;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if self.lifted.is_some() {
            self.cancel();
            return true;
        }
        let Some(b) = self.undo.pop() else { return false };
        self.redo.push(std::mem::replace(&mut self.build, b));
        self.after_time_travel();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(b) = self.redo.pop() else { return false };
        self.undo.push(std::mem::replace(&mut self.build, b));
        self.after_time_travel();
        true
    }

    fn after_time_travel(&mut self) {
        self.version += 1;
        let build = &self.build;
        self.selected.retain(|id| build.get(*id).is_some());
        self.first = self.first.filter(|id| build.get(*id).is_some());
    }

    pub fn pick(&mut self, part: u16) {
        self.cancel();
        self.part = part;
        self.tool = Tool::Build;
        self.spin = Orient(0);
    }

    pub fn use_tool(&mut self, tool: Tool) {
        self.cancel();
        self.tool = tool;
    }

    /// Puts down whatever is in hand. True if there was something.
    pub fn cancel(&mut self) -> bool {
        let had = self.hand.is_some() || self.first.is_some();
        if let Some(b) = self.lifted.take() {
            self.build = b;
            self.version += 1;
        }
        self.drop_hand();
        self.first = None;
        had
    }

    fn drop_hand(&mut self) {
        self.hand = None;
        self.lifted = None;
        self.ghost.clear();
    }

    // -------------------------------------------------------------------- pointing

    /// The first cell or bit of mat a ray meets. Cell (0,0,0) spans -0.5 to 0.5.
    pub fn cast(&self, from: Vec3, dir: Vec3) -> Option<Hit> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        let cells = self.build.occupied();
        let level = self.level();
        let top = level as f32 - 0.5;
        let mut cell = (from + 0.5).floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let mut next = Vec3::ZERO;
        let mut each = Vec3::ZERO;
        for a in 0..3 {
            each[a] = if dir[a].abs() < 1e-9 { f32::INFINITY } else { 1.0 / dir[a].abs() };
            let edge = cell[a] as f32 + 0.5 * step[a] as f32;
            next[a] = if dir[a].abs() < 1e-9 { f32::INFINITY } else { ((edge - from[a]) / dir[a]).abs() };
        }
        let mut face = IVec3::Y;
        for _ in 0..600 {
            if let Some((i, _)) = cells.get(&cell) {
                return Some(Hit { part: Some(self.build.parts[*i].id), cell, dir: face });
            }
            if cell.y < level && step.y <= 0 {
                break;
            }
            let a = if next.x <= next.y && next.x <= next.z { 0 } else if next.y <= next.z { 1 } else { 2 };
            next[a] += each[a];
            cell[a] += step[a];
            face = IVec3::ZERO;
            face[a] = -step[a];
        }
        // The mat.
        if dir.y < -1e-4 && from.y > top {
            let p = from + dir * ((top - from.y) / dir.y);
            let c = IVec3::new(p.x.round() as i32, level - 1, p.z.round() as i32);
            if c.x.abs() <= MAT.x && c.z.abs() <= MAT.z {
                return Some(Hit { part: None, cell: c, dir: IVec3::Y });
            }
        }
        None
    }

    /// Height of the mat: it makes way for wheels that reach below the frame.
    pub fn level(&self) -> i32 {
        self.build.bounds().map_or(0, |(lo, _)| lo.y.min(0))
    }

    /// Wheels, motors and the like sit with their shaft where you point.
    fn has_axis(d: &PartDef) -> bool {
        matches!(d.family, Family::Wheels | Family::Drive | Family::Motors | Family::Joints) && !d.id.starts_with("tread")
            || ["saw_", "spin_", "motor_"].iter().any(|b| d.id.starts_with(b))
    }

    fn base_turn(&self, d: &PartDef, dir: IVec3) -> Orient {
        if self.auto_turn && Self::has_axis(d) && dir.y == 0 { Orient(0).pointing(IVec3::X, dir) } else { Orient(0) }
    }

    /// A fresh part as it would land on `hit`.
    pub fn poised(&self, hit: Hit) -> Part {
        let d = def(self.part);
        let rot = self.spin.after(self.base_turn(d, hit.dir));
        let mut p = Part::new(self.part, IVec3::ZERO, rot);
        if self.brush {
            p.colour = self.colour;
            p.finish = self.finish;
        }
        if let Some(m) = self.material.filter(|_| d.material_choice()) {
            p.material = m;
        }
        let reach = p.cells().map(|(c, _)| c.dot(hit.dir)).min().unwrap_or(0);
        p.at = hit.cell + hit.dir - hit.dir * reach;
        if !Self::has_axis(d) {
            // Everything else hangs by its middle.
            let (lo, hi) = p.cells().fold((IVec3::MAX, IVec3::MIN), |(lo, hi), (c, _)| (lo.min(c), hi.max(c)));
            let off = (lo + hi).div_euclid(IVec3::splat(2)) - (hit.cell + hit.dir);
            p.at -= off * (IVec3::ONE - hit.dir.abs());
        }
        p
    }

    fn on_mat(p: &Part) -> bool {
        p.cells().all(|(c, _)| c.y >= -12 && c.y <= MAT.y && c.x.abs() <= MAT.x && c.z.abs() <= MAT.z)
    }

    /// Call whenever the pointer moved or anything changed: works out hover and ghost.
    pub fn point(&mut self, hit: Option<Hit>) {
        self.hover = hit;
        self.ghost.clear();
        let Some(hit) = hit else { return };
        let mut parts = if let Some(clip) = &self.hand {
            let lo = clip.parts.iter().flat_map(|p| p.cells().map(|c| c.0)).map(|c| c.dot(hit.dir)).min().unwrap_or(0);
            let mid = clip.parts[0].at;
            let mut by = hit.cell + hit.dir - mid;
            by += hit.dir * (mid.dot(hit.dir) - lo);
            clip.parts.iter().map(|p| Part { at: p.at + by, ..p.clone() }).collect()
        } else if self.tool == Tool::Build {
            vec![self.poised(hit)]
        } else {
            return;
        };
        if self.mirror {
            let twins: Vec<Part> = parts.iter().map(|p| self.build.mirrored(p, 0)).collect();
            let taken: std::collections::HashSet<IVec3> = parts.iter().flat_map(|p| p.cells().map(|c| c.0).collect::<Vec<_>>()).collect();
            // A part on the middle line is its own twin.
            if twins.iter().all(|t| t.cells().all(|(c, _)| !taken.contains(&c))) {
                parts.extend(twins);
            }
        }
        self.ghost = parts.into_iter().map(|p| { let ok = Self::on_mat(&p) && self.build.fits(&p, &[]); (p, ok) }).collect();
    }

    pub fn turn(&mut self, axis: usize, quarters: i32) {
        if let Some(clip) = &mut self.hand {
            let about = clip.parts[0].at;
            let r = Orient(0).turned(axis, quarters);
            for p in &mut clip.parts {
                p.at = about + r.apply(p.at - about);
                p.rot = r.after(p.orient()).0;
            }
        } else if self.tool == Tool::Sticker {
            self.picture_turn = (self.picture_turn as i32 + quarters).rem_euclid(4) as u8;
        } else if self.tool == Tool::Build {
            self.spin = Orient(0).turned(axis, quarters).after(self.spin);
        } else if self.selected.len() == 1 {
            // Turn it where it stands, if there is room.
            let id = self.selected[0];
            let Some(p) = self.build.get(id) else { return };
            let q = Part { rot: Orient(0).turned(axis, quarters).after(p.orient()).0, ..p.clone() };
            if Self::on_mat(&q) && self.build.fits(&q, &[id]) {
                self.checkpoint();
                if let Some(p) = self.build.get_mut(id) { p.rot = q.rot; }
            }
        }
        self.point(self.hover);
    }

    // -------------------------------------------------------------------- clicking

    /// The main button: does what the tool does.
    pub fn click(&mut self, add: bool, sample: bool) -> Note {
        if self.hand.is_some() {
            return self.set_down();
        }
        let hit = self.hover;
        let on = hit.and_then(|h| h.part);
        if sample {
            if let Some(p) = on.and_then(|id| self.build.get(id)) {
                (self.colour, self.finish) = (p.colour, p.finish);
                self.material = p.def().material_choice().then_some(p.material);
                self.part = p.kind;
                self.drawer = p.def().family;
                self.version += 1;
                return Note::Clicked;
            }
            return Note::Refused("Nothing to copy there");
        }
        match self.tool {
            Tool::Build => {
                if self.ghost.is_empty() { return Note::Refused("Point at the mat or at a part") }
                if !self.owns(def(self.part)) { return Note::Refused(if self.limit.allows(def(self.part)) { "Not unlocked yet" } else { "Not allowed in this puzzle" }) }
                if !self.ghost[0].1 { return Note::Refused("It does not fit there") }
                self.checkpoint();
                let onto = on;
                let parts = std::mem::take(&mut self.ghost);
                for (i, (p, ok)) in parts.into_iter().enumerate() {
                    if ok {
                        self.build.place(p, onto.filter(|_| i == 0));
                    }
                }
                if !self.keep_part { self.tool = Tool::Select }
                self.point(None);
                Note::Placed
            }
            Tool::Select => {
                match on {
                    Some(id) if add => if self.selected.contains(&id) { self.selected.retain(|s| *s != id) } else { self.selected.push(id) },
                    Some(id) => self.selected = vec![id],
                    None if !add => self.selected.clear(),
                    None => {}
                }
                self.version += 1;
                Note::Clicked
            }
            Tool::Erase => {
                let Some(id) = on else { return Note::Refused("Nothing there") };
                let mut ids = vec![id];
                ids.extend(self.twin(id));
                self.remove(&ids);
                Note::Removed
            }
            Tool::Paint => {
                let Some(id) = on else { return Note::Refused("Click a part to paint it") };
                self.checkpoint();
                let twin = self.twin(id);
                for id in std::iter::once(id).chain(twin) {
                    let (colour, finish, material) = (self.colour, self.finish, self.material);
                    if let Some(p) = self.build.get_mut(id) {
                        (p.colour, p.finish) = (colour, finish);
                        if let Some(m) = material.filter(|_| p.def().material_choice()) { p.material = m }
                    }
                }
                Note::Painted
            }
            Tool::Sticker => {
                let (Some(id), Some(h)) = (on, hit) else { return Note::Refused("Click a face to put a sticker on it") };
                self.checkpoint();
                let (picture, turn) = (self.picture, self.picture_turn);
                let p = self.build.get_mut(id).expect("hovered part");
                let back = p.orient();
                let inverse = |v: IVec3| back.axes().map(|a| a.dot(v));
                let (cell, dir) = (IVec3::from_array(inverse(h.cell - p.at)), IVec3::from_array(inverse(h.dir)));
                let old = p.stickers.iter().position(|s| s.cell == cell && s.dir == dir);
                let same = old.is_some_and(|i| p.stickers[i].picture == picture && p.stickers[i].turn == turn);
                if let Some(i) = old { p.stickers.remove(i); }
                if !same { p.stickers.push(Sticker { cell, dir, picture, turn }); }
                Note::Painted
            }
            Tool::Link | Tool::Rope | Tool::Bungee | Tool::Belt => self.pair(on),
            Tool::Wire => {
                let Some(id) = on else { return Note::Refused("Click a motor, or a sensor") };
                let Some(d) = self.build.get(id).and_then(|p| p.def().device) else { return Note::Refused("That part has nothing to power") };
                // A sensor starts a wire; so does a gate, unless a wire is already on its way to it.
                if d.has_output() && self.first.is_none() {
                    self.first = Some(id);
                    self.version += 1;
                    return Note::Clicked;
                }
                if !d.has_input() { return Note::Refused("That part takes no wire") }
                if self.build.receiver().is_none() && self.first.is_none() { return Note::Refused("Add a receiver first: channels live there") }
                let from = match self.first.take() {
                    Some(s) if s == id => return Note::Refused("It cannot power itself"),
                    Some(s) => Source::Part(s),
                    None => Source::Channel(self.channel),
                };
                self.checkpoint();
                self.build.toggle_wire(from, id);
                self.selected = vec![id];
                Note::Clicked
            }
        }
    }

    fn pair(&mut self, on: Option<PartId>) -> Note {
        let Some(id) = on else { return Note::Refused("Click a part") };
        let p = self.build.get(id).expect("hovered part");
        if matches!(self.tool, Tool::Rope | Tool::Bungee) && p.def().tie.is_none() {
            return Note::Refused("No rope eye on that part. Add a Rope Eye.");
        }
        let Some(first) = self.first.take() else {
            self.first = Some(id);
            self.version += 1;
            return Note::Clicked;
        };
        self.version += 1;
        if first == id {
            return Note::Clicked;
        }
        let before = self.build.clone();
        let done = match self.tool {
            Tool::Link => self.build.toggle_link(first, id).map(|_| ()).ok_or("Those two do not touch"),
            Tool::Belt => self.build.toggle_belt(first, id).map(|_| ()),
            _ => self.build.toggle_rope(first, id, if self.tool == Tool::Bungee { RopeKind::Bungee } else { RopeKind::Rope }).map(|_| ()).ok_or("No rope eye there"),
        };
        match done {
            Ok(()) => {
                let after = std::mem::replace(&mut self.build, before);
                self.checkpoint();
                self.build = after;
                Note::Clicked
            }
            Err(e) => Note::Refused(e),
        }
    }

    /// The part standing where this one's mirror image would, when mirroring.
    fn twin(&self, id: PartId) -> Option<PartId> {
        if !self.mirror {
            return None;
        }
        let p = self.build.get(id)?;
        let t = self.build.mirrored(p, 0);
        let first = t.cells().next()?.0;
        let (i, _) = *self.build.occupied().get(&first)?;
        let q = &self.build.parts[i];
        (q.id != id && q.kind == p.kind).then_some(q.id)
    }

    pub fn remove(&mut self, ids: &[PartId]) {
        if !ids.is_empty() {
            self.checkpoint();
            self.build.remove(ids);
            self.after_time_travel();
            self.point(None);
        }
    }

    /// Delete: the selection, or what is under the pointer.
    pub fn delete(&mut self) -> Note {
        if self.hand.is_some() {
            if self.lifted.take().is_some() {
                self.version += 1;
                self.hand = None;
                self.ghost.clear();
                return Note::Removed;
            }
            self.cancel();
            return Note::Clicked;
        }
        let ids: Vec<PartId> = if self.selected.is_empty() || self.tool == Tool::Build { self.hover.and_then(|h| h.part).into_iter().flat_map(|id| [Some(id), self.twin(id)]).flatten().collect() } else { self.selected.clone() };
        if ids.is_empty() {
            return Note::Refused("Nothing to remove");
        }
        self.remove(&ids);
        Note::Removed
    }

    pub fn clear(&mut self) {
        self.checkpoint();
        self.build = Build { name: self.build.name.clone(), channels: self.build.channels.clone(), ..Build::default() };
        self.after_time_travel();
    }

    // -------------------------------------------------------------------- groups

    fn target(&self) -> Vec<PartId> {
        if self.selected.is_empty() { self.hover.and_then(|h| h.part).into_iter().collect() } else { self.selected.clone() }
    }

    fn clip(&self, ids: &[PartId], outside: bool) -> Clip {
        let has = |id: &PartId| ids.contains(id);
        let b = &self.build;
        let touches = |a: &PartId, c: &PartId| if outside { has(a) || has(c) } else { has(a) && has(c) };
        Clip {
            parts: ids.iter().filter_map(|id| b.get(*id).cloned()).collect(),
            wires: b.wires.iter().filter(|w| match w.from { Source::Channel(_) => has(&w.to), Source::Part(p) => touches(&p, &w.to) }).copied().collect(),
            ropes: b.ropes.iter().filter(|r| touches(&r.a, &r.b)).cloned().collect(),
            belts: b.belts.iter().filter(|r| touches(&r.a, &r.b)).cloned().collect(),
            cuts: b.cuts.iter().filter(|(a, c)| has(a) && has(c)).copied().collect(),
        }
    }

    pub fn copy(&mut self) -> Note {
        let ids = self.target();
        if ids.is_empty() { return Note::Refused("Select something first") }
        self.clipboard = Some(self.clip(&ids, false));
        Note::Clicked
    }

    pub fn paste(&mut self) -> Note {
        let Some(c) = self.clipboard.clone() else { return Note::Refused("Nothing copied yet") };
        self.cancel();
        self.hand = Some(c);
        self.point(self.hover);
        self.version += 1;
        Note::Clicked
    }

    pub fn duplicate(&mut self) -> Note {
        let keep = self.clipboard.take();
        let note = self.copy();
        if note == Note::Clicked { self.paste(); }
        self.clipboard = keep.or(self.clipboard.take());
        note
    }

    /// Picks the selection up to carry it somewhere else.
    pub fn lift(&mut self) -> Note {
        let ids = self.target();
        if ids.is_empty() { return Note::Refused("Select something first") }
        let clip = self.clip(&ids, true);
        self.checkpoint();
        self.lifted = Some(self.build.clone());
        self.build.remove(&ids);
        self.hand = Some(clip);
        self.selected.clear();
        self.point(self.hover);
        Note::Clicked
    }

    fn set_down(&mut self) -> Note {
        if self.ghost.is_empty() { return Note::Refused("Point at the mat or at a part") }
        let mine = self.hand.as_ref().map_or(0, |c| c.parts.len());
        if !self.ghost.iter().take(mine).all(|g| g.1) { return Note::Refused("It does not fit there") }
        if self.lifted.is_none() { self.checkpoint() }
        let clip = self.hand.clone().unwrap_or_default();
        let onto = self.hover.and_then(|h| h.part);
        let ghost = std::mem::take(&mut self.ghost);
        let mut new = Vec::new();
        let mut map = |old: PartId, id: PartId| new.push((old, id));
        for (i, (p, ok)) in ghost.into_iter().enumerate() {
            let old = p.id;
            if ok && let Some(id) = self.build.place(p, onto.filter(|_| i == 0)) && i < mine {
                map(old, id);
            }
        }
        let to = |id: PartId| new.iter().find(|n| n.0 == id).map(|n| n.1).or_else(|| self.build.get(id).map(|_| id));
        let wires: Vec<Wire> = clip.wires.iter().filter_map(|w| Some(Wire { from: match w.from { Source::Part(p) => Source::Part(to(p)?), c => c }, to: to(w.to)?, gain: w.gain })).collect();
        let ropes: Vec<Rope> = clip.ropes.iter().filter_map(|r| Some(Rope { a: to(r.a)?, b: to(r.b)?, ..*r })).collect();
        let belts: Vec<Belt> = clip.belts.iter().filter_map(|r| Some(Belt { a: to(r.a)?, b: to(r.b)? })).collect();
        let cuts: Vec<(PartId, PartId)> = clip.cuts.iter().filter_map(|(a, b)| Some((to(*a)?, to(*b)?))).map(|(a, b)| (a.min(b), a.max(b))).collect();
        self.build.wires.extend(wires);
        self.build.ropes.extend(ropes);
        self.build.belts.extend(belts);
        for c in cuts {
            if !self.build.cuts.contains(&c) { self.build.cuts.push(c) }
        }
        // A belt whose pulleys no longer line up falls off.
        let b = &self.build;
        let good: Vec<Belt> = b.belts.iter().filter(|r| {
            let (Some(p), Some(q)) = (b.get(r.a), b.get(r.b)) else { return false };
            (p.at - q.at).dot(p.orient().apply(IVec3::X)) == 0
        }).cloned().collect();
        self.build.belts = good;
        if self.lifted.take().is_some() {
            self.hand = None;
            self.selected = new.iter().map(|n| n.1).collect();
            self.tool = Tool::Select;
        }
        self.version += 1;
        self.point(self.hover);
        Note::Placed
    }

    pub fn select_all(&mut self) {
        self.tool = Tool::Select;
        self.selected = self.build.parts.iter().map(|p| p.id).collect();
        self.version += 1;
    }

    /// Everything fixed to the selection, moving parts included.
    pub fn select_joined(&mut self) {
        let Some(id) = self.target().first().copied() else { return };
        let s = self.build.skeleton();
        let whole = self.build.assemblies(&s);
        let Some(i) = self.build.index(id) else { return };
        let me = whole[s.body[i][0]];
        self.selected = self.build.parts.iter().enumerate().filter(|(i, _)| whole[s.body[*i][0]] == me).map(|(_, p)| p.id).collect();
        self.tool = Tool::Select;
        self.version += 1;
    }

    /// Edits every selected part as one undo step.
    pub fn edit(&mut self, change: impl Fn(&mut Part)) {
        if self.selected.is_empty() {
            return;
        }
        self.checkpoint();
        for id in self.selected.clone() {
            if let Some(p) = self.build.get_mut(id) { change(p) }
        }
    }

    /// Edits the build as one undo step (channels, wires, name).
    pub fn change(&mut self, change: impl FnOnce(&mut Build)) {
        self.checkpoint();
        change(&mut self.build);
    }

    /// Like `change`, but slides belonging to one drag share an undo step.
    pub fn slide(&mut self, fresh: bool, change: impl FnOnce(&mut Build)) {
        if fresh { self.checkpoint() }
        self.version += 1;
        change(&mut self.build);
    }

    /// The machine moved so its middle is over the middle of the mat.
    pub fn centre(&mut self) {
        if let Some((lo, hi)) = self.build.bounds() {
            let by = IVec3::new(-(lo.x + hi.x) / 2, -lo.y, 0);
            self.build.shift(by);
        }
    }

    /// Wires reaching a device: (index into the build's list, wire).
    pub fn wires_to(&self, id: PartId) -> Vec<(usize, Wire)> {
        self.build.wires.iter().enumerate().filter(|(_, w)| w.to == id).map(|(i, w)| (i, *w)).collect()
    }

    /// What a channel drives, in words: "Motor x2, Winch".
    pub fn drives(&self, channel: u8) -> String {
        drives(&self.build, channel)
    }
}

pub fn drives(build: &Build, channel: u8) -> String {
    let mut names: Vec<(&str, usize)> = Vec::new();
    for w in build.wires.iter().filter(|w| w.from == Source::Channel(channel)) {
        let Some(p) = build.get(w.to) else { continue };
        match names.iter_mut().find(|n| n.0 == p.def().name) {
            Some(n) => n.1 += 1,
            None => names.push((p.def().name, 1)),
        }
    }
    names.iter().map(|(n, c)| if *c > 1 { format!("{n} ×{c}") } else { (*n).to_string() }).collect::<Vec<_>>().join(", ")
}

/// Is this a signal source rather than something to power?
pub fn is_source(d: Option<Device>) -> bool {
    d.is_some_and(Device::has_output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aim(b: &mut Bench, from: Vec3, at: Vec3) {
        let hit = b.cast(from, at - from);
        b.point(hit);
    }

    fn put(b: &mut Bench, id: &str, from: Vec3, at: Vec3) -> PartId {
        b.pick(kind(id));
        aim(b, from, at);
        assert_eq!(b.click(false, false), Note::Placed, "{id}");
        b.build.parts.last().unwrap().id
    }

    const ABOVE: Vec3 = Vec3::new(3.0, 30.0, 9.0);

    fn bench() -> Bench {
        Bench { owned: 40, ..Bench::default() }
    }

    #[test]
    fn a_car_can_be_built_with_a_pointer_alone() {
        let mut b = bench();
        put(&mut b, "beam8", ABOVE, Vec3::new(0.0, -0.5, 0.0));
        b.mirror = true;
        let side = Vec3::new(0.0, 6.0, 30.0);
        put(&mut b, "motor", side, Vec3::new(-2.0, 0.0, 0.45));
        assert_eq!(b.build.parts.len(), 3, "mirroring adds a twin");
        let motor = b.build.parts[1].clone();
        assert_eq!(motor.orient().apply(IVec3::X), IVec3::Z, "the shaft faces outwards");
        let tip = motor.cells().map(|c| c.0.z).max().unwrap();
        put(&mut b, "wheel_m", side, Vec3::new(-2.0, 0.0, tip as f32 + 0.45));
        put(&mut b, "hub", side, Vec3::new(3.0, 0.0, 0.45));
        put(&mut b, "wheel_m", side, Vec3::new(3.0, 0.0, 1.45));
        b.mirror = false;
        put(&mut b, "receiver", ABOVE, Vec3::new(0.0, 0.4, 0.0));
        b.use_tool(Tool::Wire);
        for (z, id) in [(1.0, 0), (-1.0, 1)] {
            let _ = id;
            aim(&mut b, Vec3::new(-2.0, 10.0, z * 1.7), Vec3::new(-2.0, 0.0, z * 1.6));
            assert_eq!(b.click(false, false), Note::Clicked);
        }
        assert_eq!(b.build.wires.len(), 2);
        let at = b.build.wires.len();
        b.change(|b| b.wires[at - 1].gain = -1.0);
        assert_eq!(b.drives(0), format!("{} ×2", def(kind("motor")).name));
        b.change(|b| b.channels[0].plus = vec![oz_brick::control::Ctl::LUp]);
        let serious: Vec<_> = b.build.problems().into_iter().filter(|p| p.serious).collect();
        assert!(serious.is_empty(), "{serious:?}");
        // And it drives.
        let level = &oz_brick::levels::all()[0];
        let start = level.start.x;
        let mut run = |flip: bool| {
            if flip { let c = &mut b.build.channels[0]; std::mem::swap(&mut c.plus, &mut c.minus) }
            oz_brick::designs::attempt(level, &b.build, 2.0, |_| oz_brick::control::Pad::default().with(oz_brick::control::Ctl::LUp, 1.0)).reach - start
        };
        assert!(run(false).max(run(true)) > 6.0, "it goes forwards one way or the other");
    }

    #[test]
    fn undo_and_redo_walk_through_everything() {
        let mut b = bench();
        put(&mut b, "beam4", ABOVE, Vec3::ZERO);
        let one = b.build.clone();
        put(&mut b, "brick22", ABOVE, Vec3::new(0.0, 0.5, 0.0));
        let two = b.build.clone();
        assert!(b.undo());
        assert_eq!(b.build, one);
        assert!(b.redo());
        assert_eq!(b.build, two);
        assert!(!b.redo());
        b.undo();
        b.undo();
        assert!(b.build.parts.is_empty() && !b.undo());
    }

    #[test]
    fn groups_move_with_their_wires() {
        let mut b = bench();
        b.open(oz_brick::proven::all()[0].1.build(40));
        b.centre();
        let before = b.build.clone();
        b.select_all();
        assert_eq!(b.lift(), Note::Clicked);
        assert!(b.build.parts.is_empty());
        b.point(Some(Hit { part: None, cell: IVec3::new(4, -1, 0), dir: IVec3::Y }));
        assert_eq!(b.click(false, false), Note::Placed);
        assert_eq!((b.build.parts.len(), b.build.wires.len()), (before.parts.len(), before.wires.len()));
        assert_eq!(b.build.skeleton().bodies, before.skeleton().bodies);
        b.undo();
        assert_eq!(b.build, before);
        // Let go half way: back as it was.
        b.select_all();
        b.lift();
        b.cancel();
        assert_eq!(b.build, before);
    }

    #[test]
    fn copies_and_turns_and_erases() {
        let mut b = bench();
        put(&mut b, "beam4", ABOVE, Vec3::ZERO);
        b.use_tool(Tool::Select);
        aim(&mut b, ABOVE, Vec3::ZERO);
        b.click(false, false);
        assert_eq!(b.selected.len(), 1);
        assert_eq!(b.duplicate(), Note::Clicked);
        b.turn(1, 1);
        aim(&mut b, ABOVE, Vec3::new(0.0, -0.5, 5.0));
        assert_eq!(b.click(false, false), Note::Placed);
        let (p, q) = (&b.build.parts[0], &b.build.parts[1]);
        assert_ne!(p.orient().apply(IVec3::X).abs(), q.orient().apply(IVec3::X).abs());
        b.cancel();
        b.use_tool(Tool::Erase);
        aim(&mut b, ABOVE, Vec3::ZERO);
        assert_eq!(b.click(false, false), Note::Removed);
        assert_eq!(b.build.parts.len(), 1);
    }

    #[test]
    fn paint_and_stickers_stick_to_the_part() {
        let mut b = bench();
        put(&mut b, "brick22", ABOVE, Vec3::ZERO);
        b.use_tool(Tool::Paint);
        b.colour = [1, 2, 3];
        b.material = Some(Material::Steel);
        aim(&mut b, ABOVE, Vec3::ZERO);
        assert_eq!(b.click(false, false), Note::Painted);
        assert_eq!((b.build.parts[0].colour, b.build.parts[0].material), ([1, 2, 3], Material::Steel));
        b.use_tool(Tool::Sticker);
        b.picture = 4;
        aim(&mut b, ABOVE, Vec3::ZERO);
        b.click(false, false);
        assert_eq!(b.build.parts[0].stickers.len(), 1);
        assert_eq!(b.build.parts[0].stickers[0].dir, IVec3::Y);
        aim(&mut b, ABOVE, Vec3::ZERO);
        b.click(false, false);
        assert!(b.build.parts[0].stickers.is_empty(), "the same sticker again takes it off");
    }

    #[test]
    fn every_part_can_be_put_down_every_way_up() {
        for i in 0..oz_brick::catalog::all().len() as u16 {
            let mut b = bench();
            b.pick(i);
            for turn in 0..4 {
                b.turn(1, turn);
                b.turn(0, 1);
                b.point(Some(Hit { part: None, cell: IVec3::new(0, -1, 0), dir: IVec3::Y }));
                assert!(b.ghost[0].1, "{} does not land on the mat", def(i).id);
            }
        }
    }
}
