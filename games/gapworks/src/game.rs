//! The whole game as plain data plus one list of things a player can do (`Act`). Buttons,
//! keys, sticks and tests all go through `Game::act`; the screen is drawn from what is here.

use crate::{
    bench::{Bench, Note, Tool},
    net::{Match, Online, Phase, Say},
    play::{Play, Trace, may_start},
    save::{self, Kind as RowKind, Settings, Story},
    tutor,
};
use bevy::prelude::Resource;
use bevy::math::Vec3;
use oz_brick::{
    build::{Build, Finish, PartId, Source},
    catalog::def,
    control::{CHANNELS, Channel, Ctl, Mode as ChannelMode, Pad},
    levels,
    part::{Family, Material},
    sim::Event,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    Title,
    Slots,
    Story,
    Levels,
    Bench,
    Drive,
    Pause,
    Results,
    Garage,
    Settings,
    Controller,
    Handbook,
    Online,
    Room,
    Confirm,
    Typing,
    NewParts,
    Credits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Story,
    Creative,
    Online,
}

/// What the typed text is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    BuildName,
    SaveAs,
    PlayerName,
    ChannelName(u8),
    JoinCode,
    FindPart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slide {
    Row(usize),
    Gain(usize),
    Tune(PartId),
    Snap(u8),
    Slack(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dev {
    Panel,
    Unlock,
    WinLevel,
    Pause,
    Step,
    Hop,
    Skip,
    Autopilot,
    LoadWinner(u8),
    Stars,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    None,
    Go(Screen),
    Back,
    Quit,
    Ask(&'static str, Box<Act>),
    Yes,
    // Story
    Slot(usize),
    EraseSlot(usize),
    Creative,
    Level(usize),
    Begin,
    // Bench
    Tool(Tool),
    Drawer(Family),
    Part(u16),
    Colour([u8; 3]),
    Brush,
    Material(Option<Material>),
    Finish(Finish),
    Picture(u8),
    Turn(usize, i32),
    Mirror,
    Undo,
    Redo,
    Copy,
    Paste,
    Duplicate,
    Lift,
    Delete,
    SelectAll,
    SelectJoined,
    Select(PartId),
    Centre,
    Clear,
    Colours,
    Focus,
    Help,
    // Wiring
    Channel(u8),
    Reverse(usize),
    Unwire(usize),
    Listen(u8, bool),
    Assign(Ctl),
    ChannelMode(u8),
    ChannelClear(u8),
    ChannelSwap(u8),
    // Runs
    Test,
    Retry,
    ToBench,
    Next,
    Camera,
    Watch,
    TakeWinner,
    Starter,
    // Garage
    Save,
    Load(usize),
    Erase(usize),
    Share(usize),
    Import,
    // Settings
    Tab(usize),
    Flip(usize),
    Cycle(usize, i32),
    Slide(Slide, f32),
    Nudge(Slide, i32),
    BindKey(Ctl),
    Defaults,
    // Typing
    Type(Field),
    Letter(char),
    Rub,
    Shift,
    Enter,
    PasteText,
    // Handbook and lessons
    Page(usize),
    Example(usize),
    SkipLesson,
    Lesson,
    // Together
    Host,
    Join,
    Rule(u8, i32),
    StartMatch,
    Ready,
    Cheer(u8),
    Leave,
    CopyCode,
    Dev(Dev),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snd {
    Hover,
    Press,
    Back,
    Refuse,
    Place,
    Remove,
    Turn,
    Paint,
    Wire,
    Hit(f32),
    Splash,
    Button,
    Hook,
    Rocket,
    Kick,
    Win,
    Fall,
    Star(u8),
    Unlock,
    Count,
    Go,
}

pub struct Result {
    pub stars: u8,
    pub time: f32,
    pub parts: usize,
    pub better: bool,
    pub shown: f32,
    pub watched: bool,
}

#[derive(Resource)]
pub struct Game {
    pub screens: Vec<Screen>,
    pub mode: Mode,
    pub settings: Settings,
    pub stories: Vec<Option<Story>>,
    pub current: Option<usize>,
    pub creative: Bench,
    pub bench: Bench,
    pub garage: Vec<Build>,
    pub level: usize,
    pub play: Option<Play>,
    /// The machine driving about behind the title.
    pub demo: Option<Play>,
    pub result: Option<Result>,
    pub best: HashMap<usize, Trace>,
    pub tries: u32,
    pub online: Option<Online>,
    pub ask: Option<(&'static str, Act)>,
    pub field: Field,
    pub text: String,
    pub capitals: bool,
    pub tab: usize,
    pub page: usize,
    pub listen: Option<(u8, bool)>,
    /// Wait until everything is let go before listening.
    pub armed: bool,
    pub bind: Option<Ctl>,
    pub lesson: Option<usize>,
    pub looked: f32,
    pub find: String,
    pub toasts: Vec<(String, f32)>,
    pub sounds: Vec<(Snd, Option<Vec3>)>,
    pub fresh: Vec<u16>,
    /// The scene, HUD and menus are redrawn when this changes.
    pub version: u64,
    pub plays: u64,
    pub quit: bool,
    pub dev: bool,
    pub dev_panel: bool,
    pub shake: f32,
    pub focus: bool,
    pub camera: u8,
    pub pad: Pad,
    pub palette: bool,
    pub clock: f32,
    saved: u64,
    since_save: f32,
    slide: Option<Slide>,
    since_slide: f32,
    online_level: usize,
    pub countdown: i32,
    clip: String,
}

impl Game {
    pub fn new(settings: Settings) -> Self {
        let camera = settings.camera;
        Self {
            screens: vec![Screen::Title], mode: Mode::Story, settings, stories: (0..save::SLOTS).map(save::load_story).collect(), current: None,
            creative: Bench::default(), bench: Bench::default(), garage: save::load_garage(), level: 1, play: None, demo: None, result: None, best: HashMap::new(), tries: 0, online: None,
            ask: None, field: Field::BuildName, text: String::new(), capitals: true, tab: 0, page: 0, listen: None, armed: false, bind: None, lesson: None, looked: 0.0, find: String::new(), toasts: Vec::new(), sounds: Vec::new(),
            fresh: Vec::new(), version: 1, plays: 0, quit: false, dev: false, dev_panel: false, shake: 0.0, focus: false, camera, pad: Pad::default(), palette: false, clock: 0.0, saved: 0, since_save: 0.0, slide: None, since_slide: 1.0,
            online_level: 0, countdown: 0, clip: String::new(),
        }
    }

    pub fn screen(&self) -> Screen {
        *self.screens.last().unwrap_or(&Screen::Title)
    }

    /// The pointer builds, rather than walking menus.
    pub fn building(&self) -> bool {
        self.screen() == Screen::Bench
    }

    pub fn driving(&self) -> bool {
        self.screen() == Screen::Drive
    }

    pub fn slot(&self) -> Option<&Story> {
        self.stories.get(self.current?)?.as_ref()
    }

    fn slot_mut(&mut self) -> Option<&mut Story> {
        self.stories.get_mut(self.current?)?.as_mut()
    }

    pub fn say(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.toasts.retain(|t| t.0 != text);
        self.toasts.push((text, 4.0));
        if self.toasts.len() > 4 { self.toasts.remove(0); }
        self.version += 1;
    }

    pub fn sound(&mut self, s: Snd) {
        self.sounds.push((s, None));
    }

    fn go(&mut self, s: Screen) {
        if self.screen() != s {
            self.screens.push(s);
        }
        (self.listen, self.bind) = (None, None);
        self.version += 1;
    }

    /// Straight to a screen, with nothing but the title behind it.
    fn jump(&mut self, path: &[Screen]) {
        self.screens = std::iter::once(Screen::Title).chain(path.iter().copied()).collect();
        (self.listen, self.bind) = (None, None);
        self.version += 1;
    }

    fn back(&mut self) {
        if self.listen.take().is_some() || self.bind.take().is_some() {
            self.version += 1;
            return;
        }
        match self.screen() {
            Screen::Title => return self.act(Act::Ask("Leave the game?", Box::new(Act::Quit))),
            Screen::Bench => {
                if self.palette || self.bench.cancel() || !self.bench.selected.is_empty() {
                    self.palette = false;
                    self.bench.selected.clear();
                    self.version += 1;
                    return;
                }
                return self.go(Screen::Pause);
            }
            Screen::Drive => return self.go(Screen::Pause),
            Screen::Results => return self.act(Act::ToBench),
            Screen::Room => return self.act(Act::Ask("Leave the room?", Box::new(Act::Leave))),
            Screen::Settings => save::save_settings(&self.settings),
            Screen::Confirm => self.ask = None,
            Screen::NewParts => self.fresh.clear(),
            _ => {}
        }
        self.screens.pop();
        self.version += 1;
    }

    pub fn save(&mut self) {
        if self.mode == Mode::Story {
            let build = self.bench.build.clone();
            if let Some(i) = self.current && let Some(s) = self.stories[i].as_mut() {
                s.bench = Some(build);
                save::save_story(i, s);
            }
        }
        self.saved = self.bench.version;
        self.since_save = 0.0;
    }

    /// Parts with `unlock` up to this are in the drawers.
    fn owned(&self) -> u8 {
        match self.mode {
            Mode::Creative => u8::MAX,
            Mode::Story => self.slot().map_or(0, Story::cleared),
            Mode::Online => self.online.as_ref().map_or(0, |o| crate::net::parts_level(&o.room).saturating_sub(1)),
        }
    }

    fn open_bench(&mut self, build: Build) {
        self.play = None;
        self.result = None;
        self.bench.open(build);
        self.bench.owned = self.owned();
        self.saved = self.bench.version;
    }

    fn note(&mut self, n: Note) {
        match n {
            Note::Placed => { self.sound(Snd::Place); if let Some(s) = self.slot_mut() { s.placed += 1 } }
            Note::Removed => self.sound(Snd::Remove),
            Note::Clicked => self.sound(if self.bench.tool == Tool::Wire { Snd::Wire } else { Snd::Press }),
            Note::Painted => self.sound(Snd::Paint),
            Note::Refused(why) => { self.sound(Snd::Refuse); self.say(why) }
        }
        self.version += 1;
    }

    pub fn click(&mut self, add: bool, sample: bool) {
        let n = self.bench.click(add, sample);
        self.note(n);
    }

    // ------------------------------------------------------------------------ doing

    pub fn act(&mut self, act: Act) {
        self.version += 1;
        match act {
            Act::None => {}
            // The controller lives in the wiring panel.
            Act::Go(Screen::Controller) => { self.sound(Snd::Press); if self.screens.contains(&Screen::Bench) { while self.screen() != Screen::Bench { self.screens.pop(); } } self.bench.use_tool(Tool::Wire) }
            Act::Go(s) => { self.sound(Snd::Press); self.go(s) }
            Act::Back => { self.sound(Snd::Back); self.back() }
            Act::Quit => { self.save(); save::save_settings(&self.settings); self.online = None; self.quit = true }
            Act::Ask(text, yes) => { self.ask = Some((text, *yes)); self.go(Screen::Confirm) }
            Act::Yes => {
                self.screens.pop();
                if let Some((_, yes)) = self.ask.take() { self.act(yes) }
            }
            Act::Slot(i) => {
                self.sound(Snd::Press);
                self.current = Some(i);
                self.mode = Mode::Story;
                let new = self.stories[i].is_none();
                let story = self.stories[i].get_or_insert_with(Story::default).clone();
                self.level = (story.cleared() as usize + 1).min(levels::all().len());
                self.open_bench(story.bench.clone().unwrap_or_else(|| Bench::default().build));
                self.lesson = (new || story.cleared() == 0 && !story.lessons.contains(&"first".to_string())).then_some(0);
                self.looked = 0.0;
                self.jump(if self.lesson.is_some() { &[Screen::Story, Screen::Bench] } else { &[Screen::Story] });
                self.save();
            }
            Act::EraseSlot(i) => { save::erase_story(i); self.stories[i] = None; self.sound(Snd::Remove) }
            Act::Creative => {
                self.sound(Snd::Press);
                self.mode = Mode::Creative;
                self.current = None;
                self.lesson = None;
                self.level = 0;
                let last = std::mem::take(&mut self.creative.build);
                self.open_bench(if last.parts.is_empty() { Bench::default().build } else { last });
                self.jump(&[Screen::Bench]);
            }
            Act::Level(n) => {
                if self.mode == Mode::Story && !self.slot().is_some_and(|s| s.open(n)) && !self.dev {
                    self.sound(Snd::Refuse);
                    return self.say("Finish the level before it first");
                }
                self.sound(Snd::Press);
                self.level = n;
                self.tries = 0;
            }
            Act::Begin => {
                self.sound(Snd::Press);
                self.play = None;
                if self.mode == Mode::Creative { self.jump(&[Screen::Bench]) } else { self.jump(&[Screen::Story, Screen::Bench]) }
            }
            // ---------------------------------------------------------------- bench
            Act::Tool(t) => { self.sound(Snd::Press); self.bench.use_tool(t); self.palette = matches!(t, Tool::Paint | Tool::Sticker); }
            Act::Drawer(f) => { self.sound(Snd::Press); self.bench.drawer = f; self.find.clear(); if self.bench.tool != Tool::Build { self.bench.use_tool(Tool::Build) } self.palette = false }
            Act::Part(k) => {
                if !self.bench.owns(def(k)) {
                    self.sound(Snd::Refuse);
                    return self.say(format!("Finish level {} to get this", def(k).unlock));
                }
                self.sound(Snd::Press);
                self.bench.pick(k);
                self.bench.drawer = def(k).family;
            }
            Act::Colour(c) => {
                self.sound(Snd::Paint);
                (self.bench.colour, self.bench.brush) = (c, true);
                if self.bench.tool == Tool::Select { self.bench.edit(|p| p.colour = c) }
            }
            Act::Brush => { self.bench.brush = !self.bench.brush; self.sound(Snd::Press) }
            Act::Material(m) => {
                self.sound(Snd::Press);
                self.bench.material = m;
                if self.bench.tool == Tool::Select && let Some(m) = m { self.bench.edit(|p| if p.def().material_choice() { p.material = m }) }
            }
            Act::Finish(f) => {
                self.sound(Snd::Press);
                (self.bench.finish, self.bench.brush) = (f, true);
                if self.bench.tool == Tool::Select { self.bench.edit(|p| p.finish = f) }
            }
            Act::Picture(p) => { self.sound(Snd::Press); self.bench.picture = p; if self.bench.tool != Tool::Sticker { self.bench.use_tool(Tool::Sticker) } }
            Act::Turn(a, q) => { self.sound(Snd::Turn); self.bench.turn(a, q) }
            Act::Mirror => { self.sound(Snd::Press); self.bench.mirror = !self.bench.mirror; let h = self.bench.hover; self.bench.point(h) }
            Act::Undo => if self.bench.undo() { self.sound(Snd::Back) } else { self.sound(Snd::Refuse) },
            Act::Redo => if self.bench.redo() { self.sound(Snd::Press) } else { self.sound(Snd::Refuse) },
            Act::Copy => { let n = self.bench.copy(); if n == Note::Clicked { self.say("Copied") } self.note(n) }
            Act::Paste => { let n = self.bench.paste(); self.note(n) }
            Act::Duplicate => { let n = self.bench.duplicate(); self.note(n) }
            Act::Lift => { let n = self.bench.lift(); self.note(n) }
            Act::Delete => { let n = self.bench.delete(); self.note(n) }
            Act::SelectAll => { self.sound(Snd::Press); self.bench.select_all() }
            Act::SelectJoined => { self.sound(Snd::Press); self.bench.select_joined() }
            Act::Select(id) => { self.sound(Snd::Press); self.bench.use_tool(Tool::Select); self.bench.selected = vec![id]; self.focus = true }
            Act::Centre => { self.sound(Snd::Place); self.bench.change(|_| {}); self.bench.centre() }
            Act::Clear => { self.sound(Snd::Remove); self.bench.clear() }
            Act::Colours => { self.sound(Snd::Press); self.palette = !self.palette }
            Act::Focus => self.focus = true,
            Act::Help => { self.sound(Snd::Press); self.page = 0; self.go(Screen::Handbook) }
            // ---------------------------------------------------------------- wiring
            Act::Channel(c) => { self.sound(Snd::Press); self.bench.first = None; self.bench.channel = c; if self.building() && self.bench.tool != Tool::Wire { self.bench.use_tool(Tool::Wire) } }
            Act::Reverse(i) => { self.sound(Snd::Wire); self.bench.change(|b| if let Some(w) = b.wires.get_mut(i) { w.gain = -w.gain }) }
            Act::Unwire(i) => { self.sound(Snd::Remove); self.bench.change(|b| if i < b.wires.len() { b.wires.remove(i); }) }
            Act::Listen(c, plus) => { self.sound(Snd::Press); self.bench.channel = c; self.listen = if self.listen == Some((c, plus)) { None } else { Some((c, plus)) }; self.armed = false }
            Act::Assign(ctl) => self.assign(ctl),
            Act::ChannelMode(c) => { self.sound(Snd::Press); self.bench.change(|b| if let Some(c) = b.channels.get_mut(c as usize) { let i = ChannelMode::ALL.iter().position(|m| *m == c.mode).unwrap_or(0); c.mode = ChannelMode::ALL[(i + 1) % 3] }) }
            Act::ChannelClear(c) => { self.sound(Snd::Remove); self.bench.change(|b| if let Some(c) = b.channels.get_mut(c as usize) { c.plus.clear(); c.minus.clear() }) }
            Act::ChannelSwap(c) => { self.sound(Snd::Press); self.bench.change(|b| if let Some(c) = b.channels.get_mut(c as usize) { std::mem::swap(&mut c.plus, &mut c.minus) }) }
            // ---------------------------------------------------------------- runs
            Act::Test => self.test(false),
            Act::Retry => {
                if self.play.as_ref().is_some_and(Play::is_remote) || self.mode == Mode::Online && !self.testing() { return }
                let watched = self.play.as_ref().and_then(|p| p.pilot.clone());
                let build = self.play.as_ref().map(|p| p.builds[p.me].clone());
                self.sound(Snd::Back);
                if let Some(b) = build { self.start(b, watched) }
            }
            Act::ToBench => {
                self.sound(Snd::Back);
                self.play = None;
                self.result = None;
                if self.mode == Mode::Online { self.jump(&[Screen::Room, Screen::Bench]) } else if self.mode == Mode::Story { self.jump(&[Screen::Story, Screen::Bench]) } else { self.jump(&[Screen::Bench]) }
                self.show_new();
            }
            Act::Next => {
                self.play = None;
                self.result = None;
                self.tries = 0;
                self.level = (self.level + 1).min(levels::all().len());
                self.sound(Snd::Press);
                if self.mode == Mode::Story { self.jump(&[Screen::Story]) } else { self.jump(&[Screen::Bench]) }
                self.show_new();
            }
            Act::Camera => { self.camera = (self.camera + 1) % save::CAMERAS.len() as u8; self.sound(Snd::Press); self.say(format!("Camera: {}", save::CAMERAS[self.camera as usize])) }
            Act::Watch => {
                let winners: Vec<_> = oz_brick::proven::all().into_iter().filter(|w| w.0 as usize == self.level).collect();
                if winners.is_empty() { return self.say("Nobody has a trick for this one") }
                let (n, d, s) = winners[self.tries as usize % winners.len()].clone();
                self.tries += 1;
                self.sound(Snd::Press);
                self.start(d.build(n), Some((d, s)));
            }
            Act::TakeWinner => {
                let Some(p) = &self.play else { return };
                let b = p.builds[p.me].clone();
                self.act(Act::ToBench);
                self.bench.load(b);
                self.bench.centre();
            }
            Act::Starter => {
                self.sound(Snd::Place);
                self.bench.load(tutor::starter());
                self.bench.centre();
                self.say("Here is a rolling frame. The wiring is up to you.");
            }
            // ---------------------------------------------------------------- garage
            Act::Save => {
                let b = self.bench.build.clone();
                if b.parts.is_empty() { return self.say("There is nothing on the mat to save") }
                save::save_build(&b);
                self.garage.retain(|g| g.name != b.name);
                self.say(format!("Saved \"{}\" in your garage", b.name));
                self.garage.push(b);
                self.garage.sort_by_key(|b| b.name.to_lowercase());
                self.sound(Snd::Place);
            }
            Act::Load(i) => {
                let Some(b) = self.garage.get(i).cloned() else { return };
                if let Some(p) = b.parts.iter().find(|p| !self.bench.owns(p.def())) {
                    self.sound(Snd::Refuse);
                    return self.say(format!("It uses a part you do not have here yet: {}", p.def().name));
                }
                self.sound(Snd::Place);
                self.bench.load(b);
                self.act(Act::ToBench);
            }
            Act::Erase(i) => if i < self.garage.len() { let b = self.garage.remove(i); save::erase_build(&b.name); self.sound(Snd::Remove) },
            Act::Share(i) => {
                let Some(b) = self.garage.get(i) else { return };
                let ok = oz_client::clipboard::copy(&save::share(b));
                self.say(if ok { "Copied. Paste it to a friend." } else { "No clipboard here" });
            }
            Act::Import => match oz_client::clipboard::paste().as_deref().and_then(save::unshare) {
                Some(b) => { save::save_build(&b); self.say(format!("\"{}\" is in your garage", b.name)); self.garage.retain(|g| g.name != b.name); self.garage.push(b); self.sound(Snd::Place) }
                None => { self.sound(Snd::Refuse); self.say("No shared machine on the clipboard") }
            },
            // ---------------------------------------------------------------- settings
            Act::Tab(t) => { self.sound(Snd::Press); self.tab = t; self.bind = None }
            Act::Flip(i) => { self.sound(Snd::Press); if let Some(RowKind::Toggle(at)) = save::rows().get(i).map(|r| &r.kind) { let v = at(&mut self.settings); *v = !*v } self.apply() }
            Act::Cycle(i, by) => { self.sound(Snd::Press); if let Some(RowKind::Pick(at, names)) = save::rows().get(i).map(|r| &r.kind) { let v = at(&mut self.settings); *v = (*v as i32 + by).rem_euclid(names.len() as i32) as u8 } self.apply() }
            Act::Slide(s, f) => self.slide(s, f),
            Act::Nudge(s, by) => { let f = self.fraction(s); let step = self.step(s); self.sound(Snd::Hover); self.slide(s, (f + step * by as f32).clamp(0.0, 1.0)) }
            Act::BindKey(c) => { self.sound(Snd::Press); self.bind = Some(c); self.armed = false }
            Act::Defaults => { let name = self.settings.name.clone(); self.settings = Settings { name, ..Settings::default() }; self.sound(Snd::Press); self.apply() }
            // ---------------------------------------------------------------- typing
            Act::Type(f) => {
                self.field = f;
                self.text = match f {
                    Field::BuildName | Field::SaveAs => self.bench.build.name.clone(),
                    Field::PlayerName => self.settings.name.clone(),
                    Field::ChannelName(c) => self.bench.build.channels[c as usize].name.clone(),
                    Field::JoinCode => String::new(),
                    Field::FindPart => self.find.clone(),
                };
                self.capitals = self.text.is_empty();
                self.sound(Snd::Press);
                self.go(Screen::Typing);
            }
            Act::Letter(c) => if self.text.chars().count() < 60 { self.text.push(if self.capitals { c.to_ascii_uppercase() } else { c }); self.capitals = false; self.sound(Snd::Hover) },
            Act::Rub => { self.text.pop(); self.sound(Snd::Back) }
            Act::Shift => self.capitals = !self.capitals,
            Act::PasteText => if let Some(t) = oz_client::clipboard::paste() { self.text.push_str(t.trim()); self.text.truncate(2000) },
            Act::Enter => self.enter(),
            // ---------------------------------------------------------------- lessons
            Act::Page(p) => { self.sound(Snd::Press); self.page = p }
            Act::Example(p) => {
                let Some(make) = tutor::pages().get(p).and_then(|p| p.example) else { return };
                self.sound(Snd::Place);
                if self.mode == Mode::Creative || self.current.is_none() {
                    if self.mode != Mode::Creative { self.act(Act::Creative) }
                    self.bench.load(make());
                    self.bench.centre();
                    self.jump(&[Screen::Bench]);
                    self.say("Press Test to try it, or take it apart. Undo brings yours back.");
                } else {
                    // In the story it is for looking at: a drive in the yard with everything allowed.
                    self.level = self.level.max(1);
                    self.start_on(0, make(), None);
                }
            }
            Act::SkipLesson => { self.lesson = None; if let Some(s) = self.slot_mut() { s.lessons.push("first".into()) } self.sound(Snd::Press) }
            Act::Lesson => { self.sound(Snd::Press); self.lesson = Some(0); self.looked = 0.0; self.level = 1; self.play = None; self.jump(&[Screen::Story, Screen::Bench]) }
            // ---------------------------------------------------------------- together
            Act::Host => match Online::host(&self.settings) {
                Ok(o) => { self.enter_room(o) }
                Err(e) => self.say(e),
            },
            Act::Join => self.act(Act::Type(Field::JoinCode)),
            Act::Leave => { self.online = None; self.play = None; self.mode = Mode::Creative; self.sound(Snd::Back); self.jump(&[Screen::Online]) }
            Act::Rule(which, by) => { self.sound(Snd::Press); self.rule(which, by) }
            Act::StartMatch => { self.sound(Snd::Press); if let Some(p) = self.online.as_mut().and_then(Online::party) { p.start() } }
            Act::Ready => self.ready(),
            Act::Cheer(c) => if let Some(o) = &mut self.online { o.say(Say::Cheer(c)) },
            Act::CopyCode => if let Some(code) = self.online.as_ref().and_then(Online::code) { let ok = oz_client::clipboard::copy(&code); self.say(if ok { "Code copied" } else { "No clipboard here" }) },
            Act::Dev(d) => self.develop(d),
        }
    }

    fn enter_room(&mut self, o: Online) {
        self.save();
        self.sound(Snd::Press);
        self.mode = Mode::Online;
        self.current = None;
        self.lesson = None;
        self.play = None;
        self.online_level = 0;
        self.online = Some(o);
        self.jump(&[Screen::Online, Screen::Room]);
    }

    fn apply(&mut self) {
        self.settings.tidy();
        self.camera = self.settings.camera;
        (self.bench.auto_turn, self.bench.keep_part) = (self.settings.auto_turn, self.settings.keep_part);
    }

    fn enter(&mut self) {
        let text = std::mem::take(&mut self.text);
        self.screens.pop();
        self.sound(Snd::Press);
        let clean = text.trim().to_string();
        match self.field {
            Field::JoinCode => if !clean.is_empty() {
                match Online::join(&clean) {
                    Ok(o) => self.enter_room(o),
                    Err(e) => self.say(e),
                }
            },
            Field::FindPart => { self.find = clean.to_lowercase(); if self.bench.tool != Tool::Build { self.bench.use_tool(Tool::Build) } }
            _ if clean.is_empty() => {}
            Field::BuildName => self.bench.change(|b| b.name = clean.chars().take(24).collect()),
            Field::SaveAs => { self.bench.change(|b| b.name = clean.chars().take(24).collect()); self.act(Act::Save) }
            Field::PlayerName => { self.settings.name = clean; self.settings.tidy(); save::save_settings(&self.settings) }
            Field::ChannelName(c) => self.bench.change(|b| b.channels[c as usize].name = clean.chars().take(16).collect()),
        }
    }

    pub fn assign(&mut self, ctl: Ctl) {
        let Some((c, plus)) = self.listen.take() else { return };
        self.sound(Snd::Wire);
        self.bench.change(|b| {
            let ch: &mut Channel = &mut b.channels[c as usize];
            // One control does one direction of a channel; pressing it again takes it off.
            let (list, other) = if plus { (&mut ch.plus, &mut ch.minus) } else { (&mut ch.minus, &mut ch.plus) };
            other.retain(|x| *x != ctl);
            if list.contains(&ctl) { list.retain(|x| *x != ctl) } else { list.push(ctl) }
        });
        // Sticks have two ends: fill in the other if it is still empty.
        let ch = &self.bench.build.channels[c as usize];
        if let Some(o) = ctl.opposite() {
            let (mine, other) = if plus { (&ch.plus, &ch.minus) } else { (&ch.minus, &ch.plus) };
            if mine.contains(&ctl) && other.is_empty() && matches!(ctl, Ctl::LUp | Ctl::LDown | Ctl::LLeft | Ctl::LRight | Ctl::RUp | Ctl::RDown | Ctl::RLeft | Ctl::RRight) {
                self.bench.slide(false, |b| if plus { b.channels[c as usize].minus.push(o) } else { b.channels[c as usize].plus.push(o) });
                self.say(format!("{} does the opposite", o.name()));
            }
        }
        self.version += 1;
    }

    /// Where a slider stands, 0 to 1.
    pub fn fraction(&self, s: Slide) -> f32 {
        match s {
            Slide::Row(i) => { let mut copy = self.settings.clone(); match &save::rows()[i].kind { RowKind::Slide(at, lo, hi, ..) => (*at(&mut copy) - lo) / (hi - lo), _ => 0.0 } }
            Slide::Gain(i) => self.bench.build.wires.get(i).map_or(0.0, |w| w.gain.abs()),
            Slide::Snap(c) => self.bench.build.channels[c as usize].snap,
            Slide::Slack(i) => self.bench.build.ropes.get(i).map_or(0.0, |r| r.slack / 12.0),
            Slide::Tune(id) => self.bench.build.get(id).and_then(|p| p.def().device?.tuning().map(|(_, lo, hi, _)| (p.tune - lo) / (hi - lo))).unwrap_or(0.0),
        }
    }

    fn step(&self, s: Slide) -> f32 {
        match s {
            Slide::Row(i) => match save::rows()[i].kind { RowKind::Slide(_, lo, hi, step, _) => step / (hi - lo), _ => 0.1 },
            _ => 0.05,
        }
    }

    fn slide(&mut self, s: Slide, f: f32) {
        let fresh = self.slide != Some(s) || self.since_slide > 0.6;
        (self.slide, self.since_slide) = (Some(s), 0.0);
        let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
        match s {
            Slide::Row(i) => { if let RowKind::Slide(at, lo, hi, step, _) = &save::rows()[i].kind { *at(&mut self.settings) = lo + ((f * (hi - lo)) / step).round() * step } self.apply() }
            Slide::Gain(i) => self.bench.slide(fresh, |b| if let Some(w) = b.wires.get_mut(i) { w.gain = w.gain.signum() * (f * 20.0).round().max(1.0) / 20.0 }),
            Slide::Snap(c) => self.bench.slide(fresh, |b| b.channels[c as usize].snap = (f * 20.0).round() / 20.0),
            Slide::Slack(i) => self.bench.slide(fresh, |b| if let Some(r) = b.ropes.get_mut(i) { r.slack = (f * 24.0).round() * 0.5 }),
            Slide::Tune(id) => self.bench.slide(fresh, |b| if let Some(p) = b.get_mut(id) && let Some((_, lo, hi, _)) = p.def().device.and_then(|d| d.tuning()) { p.tune = lo + (hi - lo) * (f * 40.0).round() / 40.0 }),
        }
    }

    // ------------------------------------------------------------------------ runs

    /// An online player trying their machine out before handing it in.
    pub fn testing(&self) -> bool {
        self.online.as_ref().is_some_and(|o| o.room.phase == Phase::Build)
    }

    fn test(&mut self, watch: bool) {
        let _ = watch;
        self.bench.cancel();
        let b = self.bench.build.clone();
        if let Err(why) = may_start(&b, self.level) {
            self.sound(Snd::Refuse);
            return self.say(why);
        }
        self.save();
        self.sound(Snd::Go);
        self.start(b, None);
        if self.settings.tips && self.tries >= 3 && self.mode == Mode::Story && self.tries % 3 == 0 {
            self.say(format!("Tip: {}", levels::number(self.level).tip));
        }
    }

    fn start(&mut self, b: Build, pilot: Option<(oz_brick::designs::Design, oz_brick::designs::Style)>) {
        self.start_on(self.level, b, pilot);
    }

    fn start_on(&mut self, level: usize, b: Build, pilot: Option<(oz_brick::designs::Design, oz_brick::designs::Style)>) {
        self.plays += 1;
        let mut p = Play::new(self.plays, level, vec![(b, 0.0)], 0, false);
        if pilot.is_none() {
            self.tries += 1;
        }
        p.pilot = pilot;
        self.play = Some(p);
        self.result = None;
        let base: &[Screen] = match self.mode { Mode::Story => &[Screen::Story, Screen::Bench, Screen::Drive], Mode::Creative => &[Screen::Bench, Screen::Drive], Mode::Online => &[Screen::Room, Screen::Bench, Screen::Drive] };
        self.jump(base);
    }

    fn show_new(&mut self) {
        if !self.fresh.is_empty() { self.go(Screen::NewParts); self.sound(Snd::Unlock) }
    }

    fn finish(&mut self) {
        let Some(p) = &self.play else { return };
        let Some(time) = p.now.finished[p.me] else { return };
        let level = levels::number(p.level);
        let parts = p.builds[p.me].parts.len();
        let watched = p.pilot.is_some();
        let stars = level.stars(time, parts);
        let number = p.level;
        if !watched && self.best.get(&number).is_none_or(|b| time < b.time) {
            self.best.insert(number, p.trace(time));
        }
        let mut better = false;
        if !watched && self.mode == Mode::Story && number > 0 {
            let before = self.slot().map_or(0, Story::cleared);
            let tries = std::mem::take(&mut self.tries);
            if let Some(s) = self.slot_mut() {
                better = s.finish(number, stars, time, parts as u32);
                s.levels[number - 1].tries += tries;
                let now = s.cleared();
                self.fresh = oz_brick::catalog::all().iter().enumerate().filter(|(_, d)| d.unlock > before && d.unlock <= now).map(|(i, _)| i as u16).collect();
                self.bench.owned = now;
            }
            if self.lesson.is_some() && number == 1 { self.act(Act::SkipLesson) }
            self.save();
        }
        self.sound(Snd::Win);
        self.result = Some(Result { stars, time, parts, better, shown: 0.0, watched });
    }

    /// Once a frame.
    pub fn tick(&mut self, dt: f32, pad: Pad) {
        self.clock += dt;
        self.since_slide += dt;
        self.pad = pad;
        self.shake = (self.shake - dt * 2.5).max(0.0);
        let shown = self.toasts.len();
        self.toasts.iter_mut().for_each(|t| t.1 -= dt);
        self.toasts.retain(|t| t.1 > 0.0);
        if self.toasts.len() != shown { self.version += 1 }
        self.tick_online(dt, pad);
        // Autosave shortly after the last change.
        if self.bench.version != self.saved {
            self.since_save += dt;
            if self.since_save > 3.0 { self.save() }
        }
        if let Some(s) = self.slot_mut() { s.seconds += dt }
        self.tick_lesson();
        self.tick_demo(dt);

        let live = matches!(self.screen(), Screen::Drive | Screen::Results) || self.mode == Mode::Online;
        let slow = crate::play::speed_of(&self.settings);
        if let Some(p) = self.play.as_mut().filter(|_| live) {
            if p.is_remote() { p.glide(dt) } else {
                let moved = p.now.speed.get(p.me).copied().unwrap_or(0.0) * dt;
                p.advance(dt * slow, pad);
                if let Some(s) = self.current.and_then(|i| self.stories[i].as_mut()) { s.driven += moved }
            }
        }
        self.hear();
        let Some(p) = &self.play else { return };
        if self.driving() && !p.is_remote() && p.me < p.builds.len() {
            let (over, fell, done) = (p.over, p.now.fell[p.me], p.now.finished[p.me].is_some());
            if done && self.result.is_none() { self.finish() }
            if done && over > 1.1 { self.go(Screen::Results) }
            if fell && over > 0.0 && over <= dt * 1.5 {
                self.sound(Snd::Fall);
                if let Some(s) = self.slot_mut() { s.falls += 1 }
                self.version += 1;
            }
            // Long enough to see it land and what it knocks over.
            if fell && over > 4.0 && self.settings.auto_reset { self.act(Act::Retry) }
        }
        if let Some(r) = &mut self.result && self.screens.last() == Some(&Screen::Results) {
            let before = (r.shown * 2.5) as u8;
            r.shown += dt;
            let now = (r.shown * 2.5) as u8;
            if now != before && now <= r.stars { let s = Snd::Star(now); self.sounds.push((s, None)); self.version += 1 }
        }
    }

    fn hear(&mut self) {
        let Some(p) = &mut self.play else { return };
        let me = p.focus(p.me.min(p.builds.len().saturating_sub(1)));
        for e in std::mem::take(&mut p.events) {
            let (s, at) = match e {
                Event::Hit { at, force, .. } if force > 1.5 => {
                    if at.distance(me) < 14.0 && force > 25.0 { self.shake = (self.shake + (force * 0.004).min(0.5)).min(1.0) }
                    (Snd::Hit(force), at)
                }
                Event::Splash { at } => (Snd::Splash, at),
                Event::Button { .. } => (Snd::Button, me),
                Event::Grapple { at, .. } => (Snd::Hook, at),
                Event::Rocket { at } => (Snd::Rocket, at),
                Event::Kick { at } => (Snd::Kick, at),
                _ => continue,
            };
            if self.sounds.len() < 24 { self.sounds.push((s, Some(at))) }
        }
    }

    /// The title screen shows a machine the prover knows can win, on a level the player has seen.
    fn tick_demo(&mut self, dt: f32) {
        if !matches!(self.screen(), Screen::Title | Screen::Slots | Screen::Online | Screen::Credits) && !(self.screen() == Screen::Settings && self.play.is_none() && self.screens.get(1) == Some(&Screen::Settings)) {
            return;
        }
        if self.demo.as_ref().is_none_or(|d| d.over > 2.0 || d.now.time > 30.0) {
            let all = oz_brick::proven::all();
            let shows = [0usize, 9, 16, 31, 46, 61, 77, 92, 12, 107];
            let (n, d, s) = all[shows[self.plays as usize % shows.len()] % all.len()].clone();
            self.plays += 1;
            let mut b = d.build(n);
            dress(&mut b, self.plays);
            let mut p = Play::new(self.plays, n as usize, vec![(b, 0.0)], 0, false);
            p.pilot = Some((d, s));
            self.demo = Some(p);
        }
        if let Some(d) = &mut self.demo { d.advance(dt, Pad::default()); d.events.clear() }
    }

    fn tick_lesson(&mut self) {
        let Some(step) = self.lesson else { return };
        if self.mode != Mode::Story { return }
        let steps = tutor::first_machine();
        if steps.get(step).is_some_and(|s| (s.done)(self)) {
            self.lesson = Some(step + 1).filter(|s| *s < steps.len());
            self.sound(Snd::Star(1));
            self.version += 1;
        }
    }

    // ------------------------------------------------------------------------ together

    fn rule(&mut self, which: u8, by: i32) {
        let Some(p) = self.online.as_mut().and_then(Online::party) else { return };
        let step = |v: u16, by: i32, size: i32, lo: i32, hi: i32| (v as i32 + by * size).clamp(lo, hi) as u16;
        p.set_rules(|r| match which {
            0 => { let i = Match::ALL.iter().position(|m| *m == r.kind).unwrap_or(0) as i32; r.kind = Match::ALL[(i + by).rem_euclid(3) as usize] }
            1 => r.level = (r.level as i32 + by).rem_euclid(levels::all().len() as i32 + 1) as u8,
            2 => r.rounds = step(r.rounds as u16, by, 1, 1, 20) as u8,
            3 => r.build_time = step(r.build_time, by, 30, 30, 1200),
            4 => r.drive_time = step(r.drive_time, by, 10, 20, 300),
            5 => r.all_parts = !r.all_parts,
            _ => r.bump = !r.bump,
        });
    }

    fn ready(&mut self) {
        let Some(o) = &self.online else { return };
        let build = o.room.phase == Phase::Build;
        if build && let Err(why) = may_start(&self.bench.build, self.level) {
            self.sound(Snd::Refuse);
            return self.say(why);
        }
        self.sound(Snd::Press);
        let b = build.then(|| self.bench.build.clone());
        if let Some(o) = &mut self.online { o.say(Say::Ready(b)) }
    }

    fn tick_online(&mut self, dt: f32, pad: Pad) {
        let Some(mut o) = self.online.take() else { return };
        let before = (o.room.phase, o.room.round);
        let old = o.room.clone();
        let mine = o.mine().is_some_and(|p| p.ready);
        let draft = (!mine && may_start(&self.bench.build, self.level).is_ok()).then_some(&self.bench.build);
        o.update(dt, pad, draft, &self.settings);
        if o.room != old { self.version += 1 }
        if let Some(t) = o.trouble.take() {
            self.play = None;
            self.mode = Mode::Creative;
            self.jump(&[Screen::Online]);
            return self.say(t);
        }
        let phase = o.room.phase;
        self.level = if phase == Phase::Lobby { self.level } else { o.room.level as usize };
        let me = o.mine().and_then(|p| p.machine).map_or(usize::MAX, |m| m as usize);
        if let Some(machines) = o.machines.take() {
            self.plays += 1;
            self.play = Some(Play::remote(self.plays, o.room.level as usize, machines, me));
        }
        if let Some(p) = &mut self.play && p.is_remote() {
            p.me = me;
            for f in o.frames.drain(..) { p.receive(&f) }
        }
        o.frames.clear();
        let round = (phase, o.room.round);
        let left = o.room.left;
        let drive = o.room.rules.drive_time as f32;
        self.online = Some(o);
        if round != before {
            match phase {
                Phase::Lobby | Phase::Final => { self.play = None; self.jump(&[Screen::Online, Screen::Room]) }
                Phase::Build => {
                    self.play = None;
                    let keep = self.bench.build.clone();
                    let owned = self.owned();
                    self.open_bench(if keep.parts.iter().all(|p| p.def().unlock <= owned) { keep } else { Bench::default().build });
                    self.jump(&[Screen::Room, Screen::Bench]);
                    self.say(format!("Round {}: {}", round.1, levels::number(self.level).name));
                    self.sound(Snd::Go);
                }
                Phase::Drive => self.jump(&[Screen::Room, Screen::Drive]),
                Phase::Score => { self.jump(&[Screen::Room]); self.sound(Snd::Win) }
            }
        }
        if phase == Phase::Drive {
            let c = (left - drive).ceil().max(0.0) as i32;
            if c != self.countdown {
                self.sound(if c == 0 { Snd::Go } else { Snd::Count });
                self.countdown = c;
                self.version += 1;
            }
        }
    }

    // ------------------------------------------------------------------------ dev

    fn develop(&mut self, d: Dev) {
        if d != Dev::Panel && !self.dev { return }
        self.sound(Snd::Press);
        match d {
            Dev::Panel => { self.dev = true; self.dev_panel = !self.dev_panel; }
            Dev::Unlock => self.bench.owned = u8::MAX,
            Dev::WinLevel => {
                let n = self.level;
                if n > 0 && let Some(s) = self.slot_mut() { s.finish(n, 1, 99.0, 99); self.bench.owned = self.owned(); self.say(format!("Level {n} marked as finished")); }
            }
            Dev::Stars => if let Some(s) = self.slot_mut() { for n in 1..=levels::all().len() { s.finish(n, 3, 5.0, 10); } self.bench.owned = u8::MAX },
            Dev::Pause => if let Some(p) = &mut self.play { p.paused = !p.paused },
            Dev::Step => if let Some(p) = &mut self.play { p.paused = true; p.nudge += 1 },
            Dev::Hop => if let Some(s) = self.play.as_mut().and_then(|p| p.sim.as_mut()) && !s.machines.is_empty() { s.nudge(0, Vec3::Y * 12.0) },
            Dev::Skip => if let Some(s) = self.play.as_mut().and_then(|p| p.sim.as_mut()) && !s.machines.is_empty() { s.teleport(0, Vec3::new(8.0, 1.0, 0.0)) },
            Dev::Autopilot => if let Some(p) = &mut self.play && let Some(w) = oz_brick::proven::all().into_iter().find(|w| w.0 as usize == p.level.max(1)) { p.pilot = if p.pilot.is_some() { None } else { Some((w.1, w.2)) } },
            Dev::LoadWinner(i) => {
                let all: Vec<_> = oz_brick::proven::all().into_iter().filter(|w| w.0 as usize == self.level.max(1)).collect();
                if let Some((n, d, _)) = all.get(i as usize) {
                    self.bench.owned = u8::MAX;
                    self.bench.load(d.build(*n));
                    self.bench.centre();
                    self.say(d.name());
                }
            }
        }
    }

    pub fn clip(&self) -> &str {
        &self.clip
    }

    /// Channels that listen to the right stick: then it does not turn the camera.
    pub fn right_stick_taken(&self) -> bool {
        let Some(b) = self.play.as_ref().and_then(|p| p.builds.get(p.me)) else { return false };
        let used: Vec<u8> = b.wires.iter().filter_map(|w| match w.from { Source::Channel(c) => Some(c), Source::Part(_) => None }).collect();
        (0..CHANNELS as u8).filter(|c| used.contains(c)).any(|c| b.channels[c as usize].plus.iter().chain(&b.channels[c as usize].minus).any(|c| matches!(c, Ctl::RUp | Ctl::RDown | Ctl::RLeft | Ctl::RRight)))
    }
}

/// Colours for show machines, so the title screen is not all grey.
pub fn dress(b: &mut Build, seed: u64) {
    const COATS: [[[u8; 3]; 2]; 5] = [[[0xe2, 0x3b, 0x2e], [0xf5, 0xc5, 0x2a]], [[0x1f, 0x7a, 0xc8], [0xf2, 0xf0, 0xe8]], [[0x2f, 0x9e, 0x58], [0xf5, 0xc5, 0x2a]], [[0xf0, 0x7c, 0x1e], [0x2b, 0x2f, 0x36]], [[0x7b, 0x4f, 0xc4], [0x3f, 0xc7, 0xc0]]];
    let coat = COATS[seed as usize % COATS.len()];
    let mut n = 0;
    for p in &mut b.parts {
        match p.def().family {
            Family::Beams | Family::Plates => { p.colour = coat[n % 2]; n += 1 }
            Family::Motors => p.colour = coat[1],
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_brick::catalog::kind;

    fn game() -> Game {
        Game::new(Settings::default())
    }

    fn wait(g: &mut Game, seconds: f32, pad: Pad) {
        for _ in 0..(seconds * 60.0) as usize { g.tick(1.0 / 60.0, pad) }
    }

    #[test]
    fn a_new_story_from_title_to_the_second_level() {
        let mut g = game();
        g.act(Act::Slot(0));
        assert!(g.lesson == Some(0) && g.building());
        g.act(Act::Test);
        assert!(!g.driving(), "an empty mat cannot be driven");
        // Take the starter and do the wiring by hand, as the lesson asks.
        g.act(Act::Starter);
        g.act(Act::Test);
        g.act(Act::ToBench);
        let motors: Vec<_> = g.bench.build.parts.iter().filter(|p| p.kind == kind("motor")).map(|p| (p.id, p.orient().apply(bevy::math::IVec3::X).z)).collect();
        g.act(Act::Tool(Tool::Wire));
        g.act(Act::Channel(0));
        for (id, _) in &motors { g.bench.build.toggle_wire(Source::Channel(0), *id); }
        for i in 0..2 { if motors[i].1 > 0 { g.act(Act::Reverse(i)) } }
        g.act(Act::Go(Screen::Controller));
        g.act(Act::Listen(0, true));
        g.act(Act::Assign(Ctl::LUp));
        assert_eq!(g.bench.build.channels[0].minus, vec![Ctl::LDown], "the other end of the stick is filled in");
        g.act(Act::Back);
        g.act(Act::Test);
        assert!(g.driving());
        wait(&mut g, 8.0, Pad::default().with(Ctl::LUp, 1.0));
        assert_eq!(g.screen(), Screen::Results, "the starter crosses the first gap");
        assert!(g.result.as_ref().unwrap().stars >= 1 && g.lesson.is_none());
        assert!(g.slot().unwrap().open(2) && !g.fresh.is_empty());
        g.act(Act::Next);
        assert_eq!((g.level, g.screen()), (2, Screen::NewParts));
        g.act(Act::Back);
        assert_eq!(g.screen(), Screen::Story);
        g.act(Act::Level(9));
        assert_eq!(g.level, 2, "locked levels stay locked");
    }

    #[test]
    fn falling_puts_you_back_on_the_mat() {
        let mut g = game();
        g.act(Act::Creative);
        g.act(Act::Level(25));
        g.act(Act::Starter);
        g.bench.change(|b| { tests_wire(b) });
        g.act(Act::Test);
        let first = g.play.as_ref().unwrap().id;
        wait(&mut g, 12.0, Pad::default().with(Ctl::LUp, 1.0));
        assert!(g.driving() && g.play.as_ref().unwrap().id > first, "it fell and started again");
        g.act(Act::Back);
        assert_eq!(g.screen(), Screen::Pause);
        g.act(Act::ToBench);
        assert!(g.building() && g.play.is_none());
    }

    fn tests_wire(b: &mut Build) {
        let motors: Vec<_> = b.parts.iter().filter(|p| p.kind == kind("motor")).map(|p| (p.id, p.orient().apply(bevy::math::IVec3::X).z)).collect();
        for (id, z) in motors { b.wire(0, id, -z as f32) }
        b.channels[0].plus = vec![Ctl::LUp];
    }

    #[test]
    fn watching_a_winner_wins_but_gives_no_stars() {
        let mut g = game();
        g.act(Act::Slot(1));
        g.act(Act::Watch);
        wait(&mut g, 20.0, Pad::default());
        assert!(g.result.as_ref().is_some_and(|r| r.watched));
        assert_eq!(g.slot().unwrap().stars(), 0);
    }

    #[test]
    fn settings_move_with_buttons_alone() {
        let mut g = game();
        for (i, r) in save::rows().iter().enumerate() {
            match r.kind {
                RowKind::Toggle(_) => { g.act(Act::Flip(i)); g.act(Act::Flip(i)) }
                RowKind::Pick(..) => { g.act(Act::Cycle(i, 1)); g.act(Act::Cycle(i, -1)) }
                RowKind::Slide(..) => {
                    let f = g.fraction(Slide::Row(i));
                    g.act(Act::Nudge(Slide::Row(i), if f < 0.5 { 1 } else { -1 }));
                    assert_ne!(g.fraction(Slide::Row(i)), f, "{} does not move", r.name);
                }
            }
        }
    }

    #[test]
    fn a_slide_is_one_undo_step() {
        let mut g = game();
        g.act(Act::Creative);
        g.bench.load(tutor::starter());
        g.bench.change(tests_wire);
        for i in 0..10 { g.act(Act::Slide(Slide::Gain(0), i as f32 / 10.0)) }
        assert!(g.bench.build.wires[0].gain.abs() > 0.8);
        g.act(Act::Undo);
        assert_eq!(g.bench.build.wires[0].gain.abs(), 1.0);
        assert_eq!(g.bench.build.wires.len(), 2);
    }

    #[test]
    fn the_title_demo_plays_by_itself() {
        let mut g = game();
        wait(&mut g, 3.0, Pad::default());
        assert!(g.demo.is_some());
    }
}
