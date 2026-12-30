//! The desk games are made at: a tree of nodes, an inspector, the view with its handles, and a
//! workspace each for scripts, models, sprites, sounds, songs and tiles. Everything done here is
//! an [`Edit`]; that is all there is to undo, to a game that is changed while it runs, and to
//! building it with friends.

mod code;
mod debug;
mod ears;
mod game;
pub mod gizmo;
mod help;
mod home;
pub mod icons;
mod inspector;
mod model;
mod moves;
mod arrange;
mod board;
mod screen;
mod boxes;
mod build;
mod output;
mod parts;
mod pad;
mod seek;
mod ship;
mod song;
mod sound;
mod sprite;
mod text;
pub mod theme;
mod tiles;
mod tree;
mod view;

use self::parts::Tip;
use crate::{
    widgets::{self, Came, Touch},
    draw::{Drawer, How},
    player,
    session::{Input, Session, Workshop},
};
use bevy::{
    camera::{CameraOutputMode, visibility::RenderLayers},
    ecs::system::{NonSendMarker, SystemParam},
    render::render_resource::BlendState,
};
use bevy_egui::{EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPreUpdateSet, EguiPrimaryContextPass, PrimaryEguiContext, egui};
use egui::{Key as K, Modifiers as M, RichText};
use icons::Icon;
use gizmo::{Gizmo, Lens, Orbit, WIDE};
use oz_arcade::{app, controls::{Menu, Shakes}, prelude::*};
use oz_input::{actions::Hands, bind::Bind, pad::button_named};
use oz_lathe::{
    doc::Shelf,
    edit::{Edit, History},
    project::{MOST_ACTIONS, Project, clean},
    scene::{Id, Node, Scene},
    script::Said,
    stage::Stage,
};
use std::{collections::BTreeMap, path::PathBuf, sync::{Arc, Mutex}};
use theme::{BAD, DIM, GO, HOT, Press};

/// What fills the middle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// The scene, in 3D.
    #[default]
    Scene,
    /// Something on a shelf: a script, a model...
    Bench(Shelf),
    /// Name, buttons and levels of the game.
    Game,
    /// The manual.
    Help,
}

/// How long after the last change a project is saved by itself, in seconds.
const CALM: f32 = 1.2;
/// How long until it is tried again when that did not work, in seconds.
const AGAIN: f32 = 10.0;
/// How long a note stays, in seconds.
const NOTE: f32 = 4.0;

/// Everything that is open and chosen.
pub struct Desk {
    /// The game.
    pub project: Arc<Project>,
    /// Where it is kept; none while no project is open.
    pub folder: Option<PathBuf>,
    history: History,
    queue: Vec<Vec<Edit>>,
    /// Seconds since the last change that is not saved.
    unsaved: Option<f32>,
    /// What fills the middle.
    pub space: Space,
    /// The scene that is open.
    pub scene: String,
    /// The nodes that are chosen, the last one last.
    pub chosen: Vec<Id>,
    /// What is open on each shelf.
    open: BTreeMap<Shelf, String>,
    /// The scene as the view has it.
    stage: Option<(Arc<Project>, String, Stage)>,
    drawer: Drawer,
    orbit: Orbit,
    gizmo: Gizmo,
    /// The part of the window with the picture, in points.
    pane: egui::Rect,
    window: egui::Vec2,
    /// A box or a list is open over everything.
    boxed: bool,
    /// The game that runs in the view.
    session: Option<Session>,
    /// It is stopped for a look.
    halted: bool,
    /// The view has the mouse and the keys.
    held: bool,
    /// What a player at the pads did last.
    log: Vec<Said>,
    note: Option<(String, bool, f32)>,
    /// To be played by the speaker.
    hear: Vec<Hear>,
    /// Sounds and songs that are tried out.
    ears: ears::Ears,
    /// How loud everything is, what it is to be from now on, and whether that must be kept yet.
    loud: (f32, Option<f32>, bool),
    leave: Option<oz_shell::Leave>,
    clipboard: Vec<Node>,
    tree: tree::Tree,
    view: view::View,
    arrange: arrange::Arrange,
    screen: screen::Screen,
    /// The box that finds everything.
    seek: Option<seek::Seek>,
    ship: ship::Ship,
    cost: seek::Cost,
    /// What is asked for belongs to one pull of a brush.
    stroke: bool,
    code: code::Code,
    bug: debug::Bug,
    model: model::Bench,
    sprite: sprite::Bench,
    sound: sound::Bench,
    song: song::Bench,
    tiles: tiles::Bench,
    game: game::Bench,
    help: help::Help,
    home: home::Home,
    pad: pad::Pad,
    clock: f32,
    dressed: bool,
    /// The panel with what scripts said is open.
    output: bool,
}

/// A sound to try.
enum Hear {
    /// The program's own: a step, a yes, a no.
    Click(usize),
}

impl Desk {
    fn new() -> Self {
        Self {
            project: Arc::new(Project::fresh("My game")), folder: None, history: History::default(), queue: Vec::new(), unsaved: None, space: Space::Scene, scene: "main".into(), chosen: Vec::new(), open: BTreeMap::new(), stage: None,
            drawer: Drawer::default(), orbit: Orbit::default(), gizmo: Gizmo { step: 0.5, ..Gizmo::default() }, pane: egui::Rect::NOTHING, window: egui::Vec2::ONE, boxed: false, session: None, halted: false, held: false, log: Vec::new(), note: None, hear: Vec::new(), ears: Default::default(), loud: (1.0, None, false),
            leave: None, clipboard: Vec::new(), tree: Default::default(), view: Default::default(), arrange: Default::default(), screen: Default::default(), seek: None, ship: Default::default(), cost: Default::default(), stroke: false, code: Default::default(), bug: Default::default(), model: Default::default(), sprite: Default::default(), sound: Default::default(), song: Default::default(), tiles: Default::default(),
            game: Default::default(), help: Default::default(), home: Default::default(), pad: Default::default(), clock: 0.0, dressed: false, output: false,
        }
    }

    /// Opens a project folder.
    pub fn load(&mut self, folder: PathBuf) {
        match Project::load(&folder) {
            Ok((p, wrong)) => {
                let pad = std::mem::take(&mut self.pad);
                let clock = self.clock;
                *self = Desk { project: Arc::new(p), folder: Some(folder), pad, clock, dressed: self.dressed, window: self.window, ..Desk::new() };
                self.log = wrong.into_iter().map(|w| Said { text: w, wrong: true, place: None, times: 1 }).collect();
                self.output = !self.log.is_empty();
                self.scene = self.project.about.start.clone();
                if !self.project.scenes.contains_key(&self.scene) {
                    self.scene = self.project.scenes.keys().next().cloned().unwrap_or_default();
                }
                for shelf in Shelf::ALL {
                    if let Some(first) = self.project.names(shelf).first() {
                        self.open.insert(shelf, first.clone());
                    }
                }
                self.look_at_start();
                self.recall();
            }
            Err(e) => self.say(format!("Could not open it: {e}"), true),
        }
    }
    /// Makes a project folder and opens it.
    pub fn found(&mut self, project: &Project) {
        let Some(home) = home::folder() else { return self.say("There is no folder to keep games in", true) };
        let name = clean(&project.about.title);
        let name = if name.is_empty() { "game".to_string() } else { name };
        let folder = (1..).map(|i| home.join(if i == 1 { name.clone() } else { format!("{name}_{i}") })).find(|f| !f.exists()).unwrap_or(home);
        match project.save(&folder) {
            Ok(()) => self.load(folder),
            Err(e) => self.say(format!("Could not make it: {e}"), true),
        }
    }
    /// Writes the project into its folder. False if that did not work; then it is said.
    pub fn save(&mut self) -> bool {
        let Some(folder) = &self.folder else { return true };
        match self.project.save(folder) {
            Ok(()) => self.unsaved = None,
            Err(e) => {
                self.unsaved = Some(CALM - AGAIN);
                self.say(format!("Could not save: {e}"), true);
                return false;
            }
        }
        true
    }
    /// The same, because somebody asked for it.
    fn save_now(&mut self) {
        self.settle(false);
        if self.save() {
            self.say("Saved", false);
        }
    }
    /// A note at the bottom for a moment.
    pub fn say(&mut self, words: impl Into<String>, wrong: bool) {
        self.hear.push(Hear::Click(if wrong { 3 } else { 1 }));
        self.note = Some((words.into(), wrong, NOTE));
    }

    // ---- Changing things ----

    /// Asks for a change. It is made at the end of this frame.
    pub fn edit(&mut self, edits: Vec<Edit>) {
        if !edits.is_empty() {
            self.queue.push(edits);
        }
    }
    /// A node of the open scene is now like this.
    pub fn put_node(&mut self, node: Node) {
        self.edit(vec![Edit::Node { scene: self.scene.clone(), node: Box::new(node), before: None }]);
    }
    /// Something on a shelf is now like this.
    pub fn put(&mut self, shelf: Shelf, name: &str, thing: &impl Serialize) {
        let text = serde_json::to_string_pretty(thing).unwrap_or_default();
        self.edit(vec![Edit::Thing { shelf, name: name.into(), text: Some(text) }]);
    }
    fn sheet(&self) -> Option<&Scene> {
        self.project.scenes.get(&self.scene)
    }
    /// The node that was chosen last.
    pub fn node(&self) -> Option<&Node> {
        self.sheet()?.node(*self.chosen.last()?)
    }
    fn choose(&mut self, id: Id, more: bool) {
        // (What lies flat is worked on where it lies.)
        if let Some(n) = self.sheet().and_then(|s| s.node(id)).filter(|_| !more) {
            self.screen.on = n.kind.flat();
        }
        if !more {
            self.chosen.clear();
        }
        if let Some(i) = self.chosen.iter().position(|c| *c == id) {
            self.chosen.remove(i);
        } else {
            self.chosen.push(id);
        }
    }
    /// Opens something from a shelf where it can be worked on.
    pub fn show(&mut self, shelf: Shelf, name: &str) {
        if shelf == Shelf::Scenes {
            if self.scene != name {
                self.scene = name.into();
                self.chosen.clear();
                self.look_at_start();
            }
            self.space = Space::Scene;
        } else {
            self.open.insert(shelf, name.into());
            self.space = Space::Bench(shelf);
        }
    }
    fn opened(&self, shelf: Shelf) -> Option<String> {
        let name = self.open.get(&shelf)?;
        self.project.names(shelf).contains(name).then(|| name.clone())
    }
    /// Those chosen that stand in none of the others.
    fn roots(&self) -> Vec<Id> {
        let Some(s) = self.sheet() else { return Vec::new() };
        self.chosen.iter().copied().filter(|c| s.node(*c).is_some() && !self.chosen.iter().any(|o| o != c && s.within(*c, *o))).collect()
    }
    fn remove_chosen(&mut self) {
        let top = self.sheet().and_then(Scene::top).map_or(0, |t| t.id);
        let edits: Vec<Edit> = self.roots().into_iter().filter(|r| *r != top).map(|id| Edit::Cut { scene: self.scene.clone(), id }).collect();
        if !edits.is_empty() {
            self.chosen.clear();
            self.edit(edits);
        }
    }
    fn copy(&mut self) {
        let Some(s) = self.sheet() else { return };
        self.clipboard = self.roots().iter().flat_map(|r| s.branch(*r)).filter_map(|id| s.node(id).cloned()).collect();
    }
    /// Puts copies of what was copied under a node.
    fn paste(&mut self, under: Id) {
        let nodes = self.clipboard.clone();
        self.plant(nodes, under);
    }
    /// Copies stand where the originals do, beside them.
    fn double(&mut self) {
        let Some(s) = self.sheet() else { return };
        let top = s.top().map_or(0, |t| t.id);
        let mut new = Vec::new();
        for r in self.roots().into_iter().filter(|r| *r != top) {
            let under = s.node(r).map_or(top, |n| n.parent);
            let nodes: Vec<Node> = s.branch(r).iter().filter_map(|id| s.node(*id).cloned()).collect();
            new.push((nodes, under));
        }
        self.plant_all(new);
    }
    /// New nodes under one of the open scene, with new numbers. The first of each branch is chosen.
    fn plant(&mut self, nodes: Vec<Node>, under: Id) {
        self.plant_all(vec![(nodes, under)]);
    }
    /// The same under several, all in one step.
    fn plant_all(&mut self, all: Vec<(Vec<Node>, Id)>) {
        let Some(s) = self.sheet() else { return };
        let mut s = s.clone();
        for edits in &self.queue {
            for e in edits {
                if let Edit::Node { scene, node, .. } = e && *scene == self.scene && s.node(node.id).is_none() {
                    s.nodes.push((**node).clone());
                }
            }
        }
        let mut edits = Vec::new();
        let mut roots = Vec::new();
        for (nodes, under) in all {
            let mut numbers = BTreeMap::new();
            for n in nodes {
                let was = n.id;
                let parent = numbers.get(&n.parent).copied().unwrap_or(under);
                let id = s.free();
                let node = Node { id, parent, name: s.free_name(parent, &n.name), ..n };
                if parent == under {
                    roots.push(id);
                }
                numbers.insert(was, id);
                s.nodes.push(node.clone());
                edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(node), before: None });
            }
        }
        if !edits.is_empty() {
            self.chosen = roots;
            self.edit(edits);
        }
    }

    fn undo(&mut self, again: bool) {
        let Some(edits) = (if again { self.history.redo() } else { self.history.undo() }) else {
            self.hear.push(Hear::Click(3));
            return;
        };
        let back = Arc::make_mut(&mut self.project).change_all(&edits);
        if again { self.history.redid(back) } else { self.history.undid(back) }
        self.changed(&edits);
        self.hear.push(Hear::Click(2));
    }
    /// The project has just been changed like this.
    fn changed(&mut self, edits: &[Edit]) {
        self.unsaved = Some(0.0);
        if let Some(s) = &mut self.session {
            s.engine.renew(self.project.clone(), edits);
            s.project = self.project.clone();
        }
        if let Some(s) = self.project.scenes.get(&self.scene) {
            self.chosen.retain(|c| s.node(*c).is_some());
        } else {
            self.scene = self.project.scenes.keys().next().cloned().unwrap_or_default();
            self.chosen.clear();
        }
    }
    /// Makes what was asked for. `more`: a slider is still held, so it is all one step.
    fn settle(&mut self, more: bool) {
        for edits in std::mem::take(&mut self.queue) {
            let back = Arc::make_mut(&mut self.project).change_all(&edits);
            if back.is_empty() {
                continue;
            }
            if self.stroke { self.history.join(back, more) } else { self.history.keep(back, more) }
            self.changed(&edits);
        }
        if !more {
            self.history.close();
            self.stroke = false;
        }
    }

    // ---- Playing ----

    /// Plays in the view: from the start, or the scene that is open.
    fn play(&mut self, this_scene: bool) {
        self.settle(false);
        self.save();
        let scene = if this_scene { self.scene.clone() } else { self.project.about.levels.first().unwrap_or(&self.project.about.start).clone() };
        self.log.clear();
        self.stop();
        let mut s = Session::watched(self.project.clone(), &scene, self.clock.to_bits() as u64, player::load(&self.project), &self.bug.stops, self.bug.at_errors());
        s.seat(0, "YOU", player::COLORS[0]);
        self.session = Some(s);
        // Who writes a script stays with it: the game is beside it then.
        if self.space != Space::Bench(Shelf::Scripts) {
            self.space = Space::Scene;
        }
        (self.halted, self.held) = (false, true);
        self.bug.begin();
        self.ears.end();
        self.hear.push(Hear::Click(1));
    }
    fn stop(&mut self) {
        if self.session.take().is_some() {
            self.held = false;
            self.bug.begin();
            self.drawer.fresh();
            self.hear.push(Hear::Click(2));
        }
    }
    /// Plays it as whoever gets it will: with its menus, and with friends.
    fn play_whole(&mut self) {
        self.settle(false);
        if !self.save() {
            return;
        }
        self.stop();
        self.leave = Some(oz_shell::Leave::To(player::place_of(player::Ticket { project: self.project.clone(), desk: self.folder.clone(), join: None })));
    }
    /// The view stands before where players start.
    fn look_at_start(&mut self) {
        let start = self.sheet().and_then(|s| s.nodes.iter().find(|n| n.kind == oz_lathe::kinds::Kind::Start).map(|n| s.spot(n.id).at));
        let flat = self.sheet().is_some_and(|s| s.nodes.iter().any(|n| n.kind == oz_lathe::kinds::Kind::Sky && n.on("flat")));
        self.orbit = Orbit { at: start.unwrap_or(Vec3::Y), far: if start.is_some() { 16.0 } else { 5.0 }, ..Orbit::default() };
        if flat {
            (self.orbit.yaw, self.orbit.pitch, self.orbit.flat) = (0.0, 0.0, true);
        }
    }
    /// The open scene as something to be drawn and pointed at.
    fn staged(&mut self) {
        let same = self.stage.as_ref().is_some_and(|(p, s, _)| Arc::ptr_eq(p, &self.project) && *s == self.scene);
        if same || !self.project.scenes.contains_key(&self.scene) {
            return;
        }
        if self.stage.as_ref().is_none_or(|s| s.1 != self.scene) {
            self.drawer.fresh();
        }
        let mut stage = Stage::new(self.project.clone(), 1);
        stage.open(&self.scene);
        // (Or nothing would be found under the hand.)
        stage.solidify();
        stage.cues.clear();
        self.stage = Some((self.project.clone(), self.scene.clone(), stage));
    }
    /// Who in the stage is that node of the open scene?
    fn live(&self, id: Id) -> Option<&oz_lathe::stage::Live> {
        let (_, scene, stage) = self.stage.as_ref()?;
        stage.lives.values().find(|l| l.from.1 == id && *l.from.0 == **scene)
    }
    fn lens(&self) -> Lens {
        Lens::new(self.pane, &self.orbit.sight())
    }
}

/// The desk's own page of the arcade: it only has a name here.
const DESK: Game = Game {
    title: "LATHE", id: player::ID, tagline: "Make a game", port: player::PORT, version: player::VERSION, most: 8, accent: Vec3::new(1.0, 0.25, 0.03), deeds: &[], options: &[], songs: player::THEME, sounds: player::CLICKS, hums: &[], clicks: [0, 1, 2, 3],
    colors: player::COLORS, setup: |_| Vec::new(), own: |_| Vec::new(), brief: |_| Vec::new(), page: |_, _| oz_arcade::ui::View::new("", Vec3::ONE), extras: &[], act: |_, _, _| {}, pack: |_| Vec::new(), unpack: |_, _| {},
};

static OPEN: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Where to go for the desk with that project open, for [`oz_shell::Leave::To`].
pub fn place(project: Option<PathBuf>) -> oz_shell::Place {
    *OPEN.lock().unwrap_or_else(|e| e.into_inner()) = project;
    oz_shell::Place { id: player::ID, title: "LATHE", accent: [1.0, 0.25, 0.03], run }
}

/// The desk.
pub fn run() {
    app::run(&DESK, |app| {
        app.add_plugins(EguiPlugin::default());
        app.world_mut().resource_mut::<EguiGlobalSettings>().auto_create_primary_context = false;
        app.world_mut().resource_mut::<Shell>().desk = true;
        app.world_mut().resource_mut::<Shell>().close();
        let mut desk = Desk::new();
        if let Some(folder) = OPEN.lock().unwrap_or_else(|e| e.into_inner()).take().filter(|f| !f.as_os_str().is_empty()) {
            // (Empty: a demo was played from the first page, and that is where one comes back to.)
            desk.load(folder);
        }
        app.insert_non_send(desk)
            .init_resource::<Workshop>()
            .add_systems(Startup, hang)
            .add_systems(PreUpdate, pad::steer.after(EguiPreUpdateSet::ProcessInput).before(EguiPreUpdateSet::BeginPass))
            .add_systems(Update, tend.in_set(GameSet))
            .add_systems(EguiPrimaryContextPass, face)
            .add_systems(Last, keep);
        let mut words = oz_arcade::script::Words::default();
        words.0.extend(home::WORDS);
        app.insert_resource(words);
    });
}

/// The window is closed: what was changed a moment ago is kept too.
fn keep(mut desk: NonSendMut<Desk>, mut ends: MessageReader<AppExit>) {
    if ends.read().next().is_some() {
        desk.settle(false);
        if desk.unsaved.is_some() {
            desk.save();
        }
    }
}

/// The sheet the desk is drawn on, over the picture and its words.
fn hang(mut commands: Commands) {
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        Camera {
            order: 40,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write { blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), clear_color: ClearColorConfig::None },
            ..default()
        },
        RenderLayers::layer(31),
        Msaa::Off,
    ));
}

#[derive(SystemParam)]
struct Kit<'w, 's> {
    easel: ResMut<'w, Easel>,
    sparks: ResMut<'w, Sparks>,
    hud: ResMut<'w, Hud>,
    speaker: ResMut<'w, Speaker>,
    shakes: ResMut<'w, Shakes>,
    settings: ResMut<'w, Settings>,
    menu: Res<'w, Menu>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    wheel: Res<'w, bevy::input::mouse::AccumulatedMouseScroll>,
    typed: MessageReader<'w, 's, bevy::input::keyboard::KeyboardInput>,
    motion: Res<'w, bevy::input::mouse::AccumulatedMouseMotion>,
    pads: Query<'w, 's, &'static Gamepad>,
    windows: Query<'w, 's, &'static Window>,
    shell: ResMut<'w, Shell>,
    leave: MessageWriter<'w, oz_shell::Leave>,
}

/// What the hands do in the game that runs in the view. (The arcade's own table of buttons is
/// that of a finished game; here they may change at any moment.)
fn hands(project: &Project, kit: &Kit, dt: f32) -> Input {
    let pads: Vec<&Gamepad> = kit.pads.iter().collect();
    let play = Play::of(Hands { keys: Some((&kit.keys, &kit.mouse)), pads: &pads }, &kit.settings, &Play::default(), dt);
    let mut out = Input { step: play.step, look: play.look, ..default() };
    let turn = 0.0022 * kit.settings.get("mouse_speed");
    out.look += Vec2::new(kit.motion.delta.x, -kit.motion.delta.y * if kit.settings.on("mouse_flip") { -1.0 } else { 1.0 }) * turn;
    for (i, a) in project.about.actions.iter().take(MOST_ACTIONS).enumerate() {
        let button = button_named(&a.pad);
        let binds: Vec<Bind> = a.keys.iter().filter_map(|k| Bind::parse(k)).collect();
        let down = binds.iter().any(|b| b.pressed(&kit.keys, &kit.mouse)) || button.is_some_and(|b| pads.iter().any(|p| p.pressed(b)));
        let hit = binds.iter().any(|b| b.just_pressed(&kit.keys, &kit.mouse)) || button.is_some_and(|b| pads.iter().any(|p| p.just_pressed(b)));
        out.held |= (down as u16) << i;
        out.hit |= (hit as u16) << i;
    }
    out
}

/// The picture: the scene, a model, or the game that runs.
fn tend(mut desk: NonSendMut<Desk>, mut work: ResMut<Workshop>, mut kit: Kit, time: Res<Time>) {
    let d = &mut *desk;
    let dt = time.delta_secs().min(0.1);
    d.clock += dt;
    work.follow(&d.project, player::SHELF, &mut kit.speaker);
    work.deliver(&mut kit.speaker);
    if let Some(leave) = d.leave.take() {
        kit.leave.write(leave);
    }
    for hear in std::mem::take(&mut d.hear) {
        match hear {
            Hear::Click(n) => kit.speaker.play_as(n, 0.5, 1.0),
        }
    }
    // The picture is only where the view is.
    let whole = |v: f32, w: f32| (v / w.max(1.0)).clamp(0.0, 1.0);
    let lays = d.screen.on && d.space == Space::Scene && d.session.is_none();
    // (The screen is laid out in the form it will have.)
    let p = if lays && d.pane.is_positive() { screen::canvas(d.pane) } else { d.pane };
    let seen = p.is_positive() && d.folder.is_some() && (matches!(d.space, Space::Scene | Space::Bench(Shelf::Models)) || d.session.is_some() && d.space == Space::Bench(Shelf::Scripts));
    let frame = Rect { min: Vec2::new(whole(p.min.x, d.window.x), whole(p.min.y, d.window.y)), max: Vec2::new(whole(p.max.x, d.window.x), whole(p.max.y, d.window.y)) };
    kit.easel.frame = seen.then_some(frame);
    kit.hud.frame = seen.then_some(frame);
    kit.shell.desk = !d.held;
    kit.speaker.drive = 0.6;
    kit.speaker.song = crate::session::NO_SONG;
    match d.loud.1.take() {
        Some(v) => {
            kit.settings.set("volume", v);
            d.loud.2 = true;
        }
        None if d.loud.2 && !kit.mouse.pressed(MouseButton::Left) => {
            kit.settings.save();
            d.loud.2 = false;
        }
        None => {}
    }
    d.loud.0 = kit.settings.get("volume");
    d.ears.tend(&d.project, &mut kit.speaker);
    d.orbit.ease(dt);
    let wide = WIDE - kit.settings.get("fov");
    if d.space == Space::Bench(Shelf::Models) && d.folder.is_some() {
        d.model_scene(dt, &mut kit.easel);
        kit.easel.wider = wide;
        return;
    }
    if let Some(s) = &mut d.session {
        // (What is pressed in a menu is not pressed in the game.)
        let input = if d.held && !d.halted && !s.choosing { hands(&d.project, &kit, dt) } else { Input::default() };
        s.paused = d.halted;
        let began = std::time::Instant::now();
        s.advance(dt, &[input], None);
        let stepped = began.elapsed();
        s.show(dt, player::SHELF, &mut kit.easel, &mut kit.sparks, &mut kit.hud, &mut kit.speaker, &mut kit.shakes, &kit.settings, &kit.menu);
        d.cost.note(time.delta_secs(), stepped, began.elapsed() - stepped);
        kit.shell.free = s.pointing;
        let scale = kit.windows.single().map_or(1.0, |w| (w.width() / 1280.0).min(w.height() / 720.0).max(0.4));
        let mouse = kit.windows.single().ok().and_then(Window::cursor_position).map(|c| c / scale);
        let typed: Vec<_> = kit.typed.read().cloned().collect();
        let idle = Menu::default();
        let plays = d.held && !d.halted;
        let touch = if !plays { Touch::default() } else { Touch { mouse, moved: kit.motion.delta != Vec2::ZERO, clicked: kit.mouse.just_pressed(MouseButton::Left), down: kit.mouse.pressed(MouseButton::Left), away: kit.mouse.just_pressed(MouseButton::Right), wheel: kit.wheel.delta.y, typed: &typed } };
        match s.choose(if plays { &kit.menu } else { &idle }, touch, dt, &mut kit.hud, None) {
            Came::Nothing => {}
            Came::Moved => kit.speaker.play_as(0, 0.7, 1.0),
            Came::Taken => kit.speaker.play_as(1, 0.7, 1.0),
        }
        let new = std::mem::take(&mut s.log);
        if new.iter().any(|l| l.wrong) && s.engine.halted().is_none() {
            d.output = true;
        }
        d.log.extend(new);
        let extra = d.log.len().saturating_sub(400);
        d.log.drain(..extra);
        if let Some(kept) = s.kept.take() {
            player::keep(&d.project, &kept);
        }
        if s.over.as_ref().is_some_and(|o| o.2 > 3.0) {
            d.stop();
        }
        d.notice(dt);
        return;
    }
    kit.shell.free = false;
    if d.folder.is_none() || d.space != Space::Scene {
        // Something to look at behind the first page: one of the demos, slowly from all around.
        if d.folder.is_none() {
            d.home_scene(dt, &mut kit.easel, &mut kit.sparks);
        }
        return;
    }
    d.staged();
    let chosen = d.chosen_there();
    let sight = d.orbit.sight();
    if let Some((_, _, stage)) = &mut d.stage {
        // (What moves by itself shows that it does.)
        for l in stage.lives.values_mut() {
            l.clock += dt;
        }
        d.drawer.draw(stage, &sight, How { k: 1.0, dt }, &mut kit.easel, &mut kit.sparks);
        // (A flat view stands far off, and is not to look through all that haze.)
        if d.orbit.flat && let Some(a) = &mut kit.easel.air {
            const CLEAR: f32 = 20_000.0;
            (a.fog_far, a.shadow_far) = (CLEAR, a.shadow_far + d.orbit.far + 60.0);
        }
        if lays {
            widgets::show(stage, widgets::Eyes::Maker(&chosen), None, &mut kit.hud, &screen::no_keys, |_| false);
            for id in &chosen {
                if let Some(n) = stage.lives.get(id).map(|l| &l.node).filter(|n| n.kind == oz_lathe::kinds::Kind::Choices) {
                    let items: Vec<String> = n.text("items").split('|').map(|s| s.trim().to_string()).collect();
                    crate::board::choices(stage, *id, &items, 0, None, &mut kit.hud);
                }
            }
        }
        kit.easel.wider = wide;
    }
}

/// The desk itself.
fn face(mut contexts: EguiContexts, mut desk: NonSendMut<Desk>, menu: Res<Menu>, time: Res<Time>, _here: NonSendMarker) {
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let ctx = ctx.clone();
    let d = &mut *desk;
    if !d.dressed {
        d.dressed = true;
        theme::dress(&ctx);
        // (Letters are there from the next frame on.)
        return;
    }
    d.window = ctx.viewport_rect().size();
    // (Whoever shows the picture says where.)
    d.pane = egui::Rect::NOTHING;
    let mut ui = egui::Ui::new(ctx.clone(), "desk".into(), egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
    let ui = &mut ui;
    if d.folder.is_none() {
        d.home_page(ui);
    } else {
        d.shortcuts(&ctx);
        egui::Panel::top("bar").frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::symmetric(8, 7))).show(ui, |ui| d.bar(ui));
        egui::Panel::left("rail").exact_size(68.0).resizable(false).frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin { left: 4, right: 4, top: 4, bottom: 6 })).show(ui, |ui| d.rail(ui));
        d.foot(ui, &menu);
        if d.space != Space::Help && d.space != Space::Game {
            egui::Panel::left("left").default_size(236.0).size_range(170.0..=420.0).show(ui, |ui| d.left(ui));
        }
        // Fields belong to the thing they are about: what is typed into one, and what can be taken
        // back of it, never gets into another.
        let about = (d.folder.clone(), d.scene.clone(), d.chosen.last().copied(), if let Space::Bench(s) = d.space { d.opened(s) } else { None });
        ui.push_id(about, |ui| match d.space {
            Space::Scene => {
                egui::Panel::right("right").default_size(296.0).size_range(230.0..=520.0).show(ui, |ui| d.inspector(ui));
                d.view(ui);
            }
            Space::Bench(Shelf::Scripts) => d.code_space(ui),
            Space::Bench(Shelf::Models) => d.model_space(ui),
            Space::Bench(Shelf::Sprites) => d.sprite_space(ui),
            Space::Bench(Shelf::Sounds) => d.sound_space(ui),
            Space::Bench(Shelf::Songs) => d.song_space(ui),
            Space::Bench(_) => d.tiles_space(ui),
            Space::Game => d.game_space(ui),
            Space::Help => d.help_space(ui),
        });
    }
    d.seek_box(&ctx);
    d.ship_box(&ctx);
    d.boxed = d.tree.boxed() || d.seek.is_some() || egui::Popup::is_any_open(&ctx);
    d.adder(&ctx);
    d.namer(&ctx);
    let dt = time.delta_secs();
    if let Some((words, wrong, left)) = &mut d.note {
        *left -= dt;
        let c = if *wrong { BAD } else { GO };
        egui::Area::new("note".into()).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0]).order(egui::Order::Tooltip).interactable(false).show(&ctx, |ui| {
            egui::Frame::new().fill(theme::BASE).stroke(egui::Stroke::new(1.5, c)).corner_radius(6).inner_margin(egui::Margin::symmetric(16, 9)).show(ui, |ui| ui.label(RichText::new(words.as_str()).font(theme::heavy(13.0)).color(c)));
        });
        if *left < 0.0 {
            d.note = None;
        }
    }
    d.pad.draw(&ctx, &menu);
    let more = ctx.input(|i| i.pointer.any_down()) || ctx.text_edit_focused();
    d.settle(more);
    if !more {
        d.remember();
    }
    if let Some(since) = &mut d.unsaved {
        *since += dt;
        if *since > CALM && !ctx.input(|i| i.pointer.any_down()) {
            d.save();
        }
    }
}

impl Desk {
    fn shortcuts(&mut self, ctx: &egui::Context) {
        self.debug_keys(ctx);
        let hit = |m: M, k: K| ctx.input_mut(|i| i.consume_key(m, k));
        if hit(M::NONE, K::F5) {
            self.play(false);
        }
        if hit(M::NONE, K::F6) {
            self.play(true);
        }
        if hit(M::NONE, K::F8) {
            self.stop();
        }
        if hit(M::NONE, K::F7) && self.session.is_some() {
            self.halted = !self.halted;
        }
        // (Who writes a script asks what the word at the cursor means.)
        let writes = self.space == Space::Bench(Shelf::Scripts) && ctx.text_edit_focused();
        if !writes && hit(M::NONE, K::F1) {
            self.space = Space::Help;
        }
        // Out of the game that runs, and back into it with a click.
        if self.held {
            if hit(M::NONE, K::Escape) && !self.session.as_ref().is_some_and(|s| s.claims) {
                self.held = false;
            }
            return;
        }
        // (From a page one was led to by a word, back to the word.)
        if self.space == Space::Help && self.opened(Shelf::Scripts).is_some() && hit(M::ALT, K::ArrowLeft) {
            self.space = Space::Bench(Shelf::Scripts);
        }
        if hit(M::COMMAND, K::S) {
            self.save_now();
        }
        // (In a script Ctrl+P goes to its own places; Ctrl+K is the same everywhere.)
        if hit(M::COMMAND, K::K) || self.space != Space::Bench(Shelf::Scripts) && hit(M::COMMAND, K::P) {
            self.seek();
        }
        if ctx.text_edit_focused() {
            return;
        }
        if hit(M::COMMAND | M::SHIFT, K::Z) || hit(M::COMMAND, K::Y) {
            self.undo(true);
        } else if hit(M::COMMAND, K::Z) {
            self.undo(false);
        }
        for (i, space) in SPACES.iter().enumerate() {
            if let Some(k) = K::from_name(&format!("{}", i + 1)) && hit(M::ALT, k) {
                self.space = space.0;
            }
        }
        if self.space == Space::Scene {
            if hit(M::NONE, K::Delete) || hit(M::NONE, K::Backspace) {
                self.remove_chosen();
            }
            if hit(M::COMMAND, K::D) {
                self.double();
            }
            // (Copying arrives as an event of its own.)
            let (copy, cut, paste) = ctx.input(|i| (i.events.contains(&egui::Event::Copy), i.events.contains(&egui::Event::Cut), i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))));
            if copy || cut {
                self.copy();
            }
            if cut {
                self.remove_chosen();
            }
            if paste {
                let under = self.node().map(|n| if n.parent == 0 { n.id } else { n.parent }).or(self.sheet().and_then(Scene::top).map(|t| t.id)).unwrap_or(0);
                self.paste(under);
            }
            self.arrange_keys(ctx);
            if hit(M::COMMAND, K::A) || hit(M::SHIFT, K::A) {
                self.tree.adding = Some(String::new());
            }
        }
    }

    /// The workspaces, one under the other at the left edge.
    fn rail(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 3.0;
        let mut show = |ui: &mut egui::Ui, i: usize, (space, name, about): &(Space, &str, &str)| {
            let icon = match space {
                Space::Scene => Icon::Shelf(Shelf::Scenes),
                Space::Bench(s) => Icon::Shelf(*s),
                Space::Game => Icon::Game,
                Space::Help => Icon::Help,
            };
            if parts::rail(ui, self.space == *space, icon, name).tip(format!("{about} (Alt+{})", i + 1)).clicked() {
                self.space = *space;
                self.hear.push(Hear::Click(0));
            }
        };
        // (Help stands apart, at the foot.)
        let (help, others) = SPACES.split_last().expect("there are workspaces");
        others.iter().enumerate().for_each(|(i, s)| show(ui, i, s));
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| show(ui, others.len(), help));
    }

    fn bar(&mut self, ui: &mut egui::Ui) {
        /// How wide the field is that opens the box which finds everything.
        const FIND: f32 = 190.0;
        ui.horizontal(|ui| {
            let r = theme::press(ui, None, "LATHE", Press::Quiet);
            let r = {
                let g = ui.painter().layout_no_wrap("LATHE".into(), theme::heavy(16.0), HOT);
                ui.painter().rect_filled(r.rect, theme::ROUND, if r.hovered() { theme::OVER } else { theme::BASE });
                ui.painter().galley(r.rect.center() - g.size() * 0.5, g, HOT);
                r.tip("Save, versions, and making a program of the game")
            };
            egui::Popup::menu(&r).gap(4.0).show(|ui| { ui.set_max_width(parts::MENU); self.file_menu(ui) });
            parts::rule(ui);
            ui.label(RichText::new(self.project.about.title.clone()).font(theme::heavy(14.0)).color(theme::INK));
            let saved = self.unsaved.is_none();
            ui.label(RichText::new(if saved { "Saved" } else { "Saving..." }).size(12.0).color(if saved { theme::FAINT } else { DIM }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if self.session.is_some() {
                    if theme::press(ui, Icon::Stop, "Stop", Press::Bad).tip("Ends the game (F8)").clicked() {
                        self.stop();
                    }
                    if self.halt().is_some() {
                        if theme::press(ui, Icon::Play, "Go on", Press::Go).tip("Runs on from the line it stands on (F5)").clicked() {
                            self.go_on(oz_lathe::debug::Go::On);
                        }
                    } else {
                        let (icon, word) = if self.halted { (Icon::Play, "Go on") } else { (Icon::Halt, "Halt") };
                        if theme::press(ui, icon, word, Press::Plain).tip("Stops time, to look around in the tree (F7)").clicked() {
                            self.halted = !self.halted;
                        }
                    }
                } else {
                    let play = theme::press(ui, Icon::Play, "Play", Press::Go);
                    if play.tip("Plays it here in the view. Everything can be changed while it runs. (F5)").clicked() {
                        self.play(false);
                    }
                    if theme::press(ui, Icon::Shelf(Shelf::Scenes), "This scene", Press::Plain).tip("Plays the scene that is open (F6)").clicked() {
                        self.play(true);
                    }
                    if theme::press(ui, Icon::Whole, "Whole game", Press::Plain).tip("As those who get it will play it: with menus, settings and friends").clicked() {
                        self.play_whole();
                    }
                }
                parts::rule(ui);
                let (back, again) = self.history.depth();
                if ui.add_enabled_ui(again > 0, |ui| theme::press(ui, Icon::Redo, "", Press::Quiet)).inner.tip("Does it again (Ctrl+Y)").clicked() {
                    self.undo(true);
                }
                if ui.add_enabled_ui(back > 0, |ui| theme::press(ui, Icon::Undo, "", Press::Quiet)).inner.tip("Takes the last change back (Ctrl+Z)").clicked() {
                    self.undo(false);
                }
                let room = ui.available_width();
                if room > 60.0 {
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(FIND.min(room), parts::TALL), egui::Sense::click());
                    ui.painter().rect(rect, theme::ROUND, theme::WELL, egui::Stroke::new(1.0, if r.hovered() { theme::EDGE_OVER } else { theme::EDGE }), egui::StrokeKind::Inside);
                    icons::draw(ui.painter(), Icon::Find, rect.left_center() + egui::vec2(15.0, 0.0), 13.0, DIM);
                    if rect.width() > 150.0 {
                        ui.painter().text(rect.left_center() + egui::vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, "Find anything", egui::FontId::proportional(13.0), DIM);
                        ui.painter().text(rect.right_center() - egui::vec2(9.0, 0.0), egui::Align2::RIGHT_CENTER, "Ctrl K", egui::FontId::proportional(11.5), theme::FAINT);
                    }
                    if r.tip("Scenes, nodes, functions, what to do, words of the manual (Ctrl+K)").clicked() {
                        self.seek();
                    }
                }
            });
        });
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(190.0);
        ui.label(theme::dim(self.project.about.title.clone()));
        if parts::act(ui, "Save (Ctrl+S)").tip("It is also saved by itself a moment after every change").clicked() {
            self.save_now();
        }
        self.versions_menu(ui);
        if parts::act(ui, "Make a program of it").tip("One file that anybody can start, for Windows, Linux or this computer").clicked() {
            self.ship();
        }
        if parts::act(ui, "Open another game").clicked() {
            self.settle(false);
            if self.save() {
                self.stop();
                self.folder = None;
                self.home = Default::default();
            }
        }
        parts::rule(ui);
        if parts::act(ui, theme::nice(oz_shell::quit_label())).clicked() {
            self.settle(false);
            if self.save() {
                self.leave = Some(oz_shell::Leave::Home);
            }
        }
    }

    /// The tree, and the shelves under it.
    fn left(&mut self, ui: &mut egui::Ui) {
        if self.space == Space::Scene {
            let half = ui.available_height() * 0.5;
            egui::Panel::bottom("shelves").resizable(true).default_size(half).size_range(90.0..=ui.available_height() - 120.0).frame(egui::Frame::new().inner_margin(egui::Margin { top: 4, ..Default::default() })).show(ui, |ui| self.shelves(ui));
            self.tree(ui);
        } else {
            self.shelves(ui);
        }
    }
}

/// The workspaces, as they stand in the bar.
const SPACES: &[(Space, &str, &str)] = &[
    (Space::Scene, "Scene", "Put the world together"),
    (Space::Bench(Shelf::Scripts), "Script", "Say what happens"),
    (Space::Bench(Shelf::Models), "Model", "Build things and make them move"),
    (Space::Bench(Shelf::Sprites), "Sprite", "Draw with pixels"),
    (Space::Bench(Shelf::Tiles), "Tiles", "What grids are laid with"),
    (Space::Bench(Shelf::Sounds), "Sound", "Make noises"),
    (Space::Bench(Shelf::Songs), "Song", "Write music"),
    (Space::Game, "Game", "Its name, buttons, levels and players"),
    (Space::Help, "Help", "Everything there is, explained (F1)"),
];
fn empty(ui: &mut egui::Ui, icon: Icon, title: &str) {
    parts::nothing(ui, icon, title, "Choose one on the left, or make a new one there.");
}
