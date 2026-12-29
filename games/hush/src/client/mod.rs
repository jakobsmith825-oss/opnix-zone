//! What is seen, heard and pressed. The rules run at their own even pace, sixty steps to
//! the second, whatever the screen does; everything here only watches them and draws.

mod actors;
mod beings;
mod canvas;
mod dev;
mod eye;
mod fair;
mod flesh;
mod heads;
mod lod;
mod icons;
mod manner;
mod models;
mod options;
mod puppet;
mod relics;
mod scene;
mod screen;
mod steel;
mod village;
mod weather;
#[cfg(feature = "audio")]
mod sound;

use crate::sim::{
    Fx, Game, Input, Snd,
    game::STEP,
    map::Floor,
    menu::{Front, FrontDoes, FrontPage, MenuInput},
    save::{SLOTS, Save},
    town,
};
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    window::{CursorGrabMode, PresentMode, PrimaryWindow, WindowMode},
};
use options::{Do, Options, Panel, Said, Set};
use oz_client::{art::ArtPlugin, retro::RetroPlugin, surfaces::SurfacesPlugin};
use oz_input::hands::{Bind, Devices, Direction, GatherInput, InputPlugin, Rumble, shape};

/// The evening, or the title before it.
#[derive(Resource)]
pub struct Play {
    pub game: Option<Game>,
    pub front: Front,
    pub panel: Panel,
    slot: usize,
    /// The town, for the title to go round.
    behind: Floor,
    owed: f32,
    /// Steps taken this frame, and how far the next one is along.
    pub steps: u32,
    pub between: f32,
    pub fx: Vec<Fx>,
    /// What happened between frames, for the next one.
    later: Vec<Fx>,
    pub look: (f32, f32),
    ask: Input,
    pub black: f32,
    quit: bool,
    /// For pictures: nothing moves by itself.
    pub still: bool,
}

impl Play {
    pub fn floor(&self) -> Option<&Floor> {
        Some(self.game.as_ref().map_or(&self.behind, |g| &g.floor))
    }

    fn new() -> Self {
        let dir = options::home();
        let slots = std::array::from_fn(|i| Save::read(&dir, i));
        Self {
            game: None, front: Front::new(slots), panel: Panel::default(), slot: 0, behind: town::build(&Save::new("", 0, 0, 1)), owed: 0.0, steps: 0, between: 0.0, fx: Vec::new(), later: Vec::new(),
            look: (0.0, 0.0), ask: Input::default(), black: 1.0, quit: false, still: false,
        }
    }

    fn begin(&mut self, slot: usize, save: Save) {
        self.slot = slot;
        let mut game = Game::new(save);
        self.later = std::mem::take(&mut game.fx);
        self.look = (game.body.yaw, 0.0);
        self.game = Some(game);
        self.black = 1.0;
        self.keep();
    }

    fn keep(&mut self) {
        if let Some(game) = &mut self.game {
            game.keep_body();
            if let Err(error) = game.save.write(&options::home(), self.slot) {
                warn!("Could not save: {error}");
                self.later.push(Fx::Note("THE BOOK COULD NOT BE WRITTEN. NOTHING IS SAVED.".into()));
            }
        }
    }
}

pub fn run() {
    let o = Options::load();
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "HUSH".into(), resolution: dev::window().into(), present_mode: if o.on(Set::Vsync) { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync },
                    mode: if o.on(Set::Full) { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed }, ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    );
    app.add_plugins((ArtPlugin, SurfacesPlugin, RetroPlugin, InputPlugin));
    #[cfg(feature = "audio")]
    app.add_plugins(sound::SoundPlugin);
    app.insert_resource(ClearColor(Color::BLACK)).insert_resource(o).insert_resource(Play::new());
    app.init_resource::<lod::Worth>().init_resource::<lod::Works>().init_resource::<scene::Stage>().init_resource::<eye::Eye>().init_resource::<actors::Cast>().init_resource::<actors::Shines>().init_resource::<actors::Bits>().init_resource::<screen::Sheet>();
    app.add_systems(Startup, (eye::set_up, screen::set_up, scene::set_up, weather::set_up, actors::set_up).chain());
    app.add_systems(PreUpdate, dev::drive.after(GatherInput));
    if std::env::var_os("HUSH_SHOT").is_some() {
        // Pictures are the same however slow the machine that takes them.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_micros(33_333)));
    }
    app.add_systems(Update, (
        scene::coarsen, eye::look, step, eye::stepped, scene::build, (scene::move_things, actors::act, eye::take_up, eye::resize), eye::see, actors::bits, scene::shine, weather::blow, screen::draw, (lod::weigh, lod::make, lod::choose).chain(), (window, leave, dev::shoot, dev::bench),
    ).chain());
    app.run();
}

/// What the buttons say to a page.
fn to_page(d: &Devices, o: &Options, sheet: &screen::Sheet, cursor: Option<Vec2>, moved: bool, tab: usize) -> MenuInput {
    let key = |k| d.hit(Bind::Key(k));
    let pad = |b| d.hit(Bind::Pad(b));
    let mut m = MenuInput::default();
    m.step = d.nav.step.or_else(|| {
        // Letters walk through pages too, for those whose hand is already there.
        [(KeyCode::KeyW, Direction::Up), (KeyCode::KeyS, Direction::Down), (KeyCode::KeyA, Direction::Left), (KeyCode::KeyD, Direction::Right)].into_iter().find(|(k, _)| key(*k)).map(|(_, w)| w)
    }).map(|w| match w {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    });
    if m.step.is_none() && d.scroll != 0.0 {
        m.step = Some((0, if d.scroll > 0.0 { -1 } else { 1 }));
    }
    m.accept = key(KeyCode::Enter) || key(KeyCode::Space) || key(KeyCode::KeyE) && tab == 0 || pad(GamepadButton::South);
    m.back = key(KeyCode::Escape) || key(KeyCode::Backspace) || pad(GamepadButton::East);
    m.alt = key(KeyCode::KeyX) || pad(GamepadButton::West);
    m.tab = i32::from(key(KeyCode::KeyE) && tab > 0 || pad(GamepadButton::RightTrigger)) - i32::from(key(KeyCode::KeyQ) || pad(GamepadButton::LeftTrigger));
    m.close = o.binds.hit(d, Do::Pack) || o.binds.hit(d, Do::Map) || pad(GamepadButton::Start);
    if let Some(at) = cursor {
        let p = (at / sheet.size.max(1) as f32).as_ivec2();
        let inside = |r: &[i32; 4]| p.x >= r[0] && p.y >= r[1] && p.x < r[0] + r[2] && p.y < r[1] + r[3];
        let on = sheet.spots.iter().find(|(r, _)| inside(r)).map(|(_, i)| *i);
        let pressed = d.hit(Bind::Mouse(MouseButton::Left));
        if moved || pressed {
            m.point = on;
        }
        m.click = pressed && (on.is_some() || sheet.spots.is_empty());
        if pressed && let Some((_, i)) = sheet.tabs.iter().find(|(r, _)| inside(r)) {
            m.tab = *i as i32 + 1 - tab as i32;
        }
    }
    m
}

/// What the buttons say to the delver.
fn to_body(d: &Devices, o: &Options) -> Input {
    let b = &o.binds;
    let hit = |a| b.hit(d, a);
    let held = |a| b.down(d, a);
    let axis = |plus, minus| f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)));
    let keys = Vec2::new(axis(Do::East, Do::West), axis(Do::North, Do::South)).clamp_length_max(1.0);
    let stick = shape(d.left, o.part(Set::Dead));
    let wheel = d.scroll as i32;
    Input {
        walk: if stick.length() > keys.length() { stick } else { keys }, sprint: held(Do::Sprint), light: hit(Do::Light), light_held: held(Do::Light), heavy: hit(Do::Heavy),
        block: held(Do::Block), dodge: hit(Do::Dodge), act: hit(Do::Act), cast: hit(Do::Cast), item: hit(Do::Item), swap: hit(Do::Swap), lamp: hit(Do::Lamp), lock: hit(Do::Lock),
        lock_step: 0, spell_step: i32::from(hit(Do::SpellNext)) - i32::from(hit(Do::SpellBack)) + wheel, item_step: i32::from(hit(Do::ItemNext)), pack: hit(Do::Pack), journal: hit(Do::Map),
        pause: hit(Do::Pause), ..Input::default()
    }
}

/// Presses wait for the next step; what is held is as it is now.
fn add_up(old: &Input, new: Input) -> Input {
    Input {
        light: old.light || new.light, heavy: old.heavy || new.heavy, dodge: old.dodge || new.dodge, act: old.act || new.act, cast: old.cast || new.cast, item: old.item || new.item,
        swap: old.swap || new.swap, lamp: old.lamp || new.lamp, lock: old.lock || new.lock, lock_step: if new.lock_step != 0 { new.lock_step } else { old.lock_step },
        spell_step: old.spell_step + new.spell_step, item_step: old.item_step + new.item_step, pack: old.pack || new.pack, journal: old.journal || new.journal, pause: old.pause || new.pause,
        menu: MenuInput {
            step: new.menu.step.or(old.menu.step), accept: old.menu.accept || new.menu.accept, back: old.menu.back || new.menu.back, tab: if new.menu.tab != 0 { new.menu.tab } else { old.menu.tab },
            alt: old.menu.alt || new.menu.alt, point: new.menu.point.or(old.menu.point), click: old.menu.click || new.menu.click, close: old.menu.close || new.menu.close,
        },
        ..new
    }
}

#[derive(Default)]
struct Flick {
    /// Pressed once, where once is enough.
    run: bool,
    block: bool,
    away: bool,
    mouse: f32,
    page: bool,
}

#[allow(clippy::too_many_arguments)]
fn step(time: Res<Time>, d: Res<Devices>, mut o: ResMut<Options>, sheet: Res<screen::Sheet>, windows: Query<&Window, With<PrimaryWindow>>, mut typed: EventReader<KeyboardInput>, mut play: ResMut<Play>, mut rumble: ResMut<Rumble>, mut flick: Local<Flick>) {
    let play = &mut *play;
    let dt = time.delta_secs().min(0.1);
    rumble.level = o.part(Set::Rumble);
    play.fx = std::mem::take(&mut play.later);
    play.steps = 0;
    play.black = (play.black - dt * 1.6).max(0.0);
    let cursor = windows.single().ok().and_then(|w| w.physical_cursor_position()).filter(|_| !d.is_pad());
    let moved = d.mouse.length() > 0.5;
    let text: Vec<Key> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();

    if play.panel.open {
        let m = to_page(&d, &o, &sheet, cursor, moved, play.panel.tab + 1);
        let waited = play.panel.is_waiting();
        let said = Said { step: m.step, accept: m.accept || m.click, back: m.back || m.close, tab: m.tab, point: m.point };
        let o = &mut *o;
        if play.panel.step(said, o, &d) {
            o.save();
            play.fx.push(Fx::Sound(Snd::Move, None));
        } else if m.step.is_some() {
            play.fx.push(Fx::Sound(Snd::Move, None));
        } else if (m.accept || m.back) && !waited {
            play.fx.push(Fx::Sound(if m.back { Snd::Back } else { Snd::Accept }, None));
        }
        if play.game.is_some() {
            play.steps = 1;
        }
        return;
    }

    let Some(game) = &mut play.game else {
        let mut words = String::new();
        let mut erase = false;
        for k in text {
            match k {
                Key::Character(c) => words.push_str(&c),
                Key::Space => words.push(' '),
                Key::Backspace => erase = true,
                _ => {}
            }
        }
        let mut m = to_page(&d, &o, &sheet, cursor, moved, 0);
        if play.front.page == FrontPage::Name {
            // Letters are letters here.
            m.back = d.hit(Bind::Key(KeyCode::Escape)) || d.hit(Bind::Pad(GamepadButton::East));
            m.accept = d.hit(Bind::Key(KeyCode::Enter)) || d.hit(Bind::Pad(GamepadButton::South));
            m.step = d.nav.step.map(|w| match w { Direction::Up => (0, -1), Direction::Down => (0, 1), _ => (0, 0) }).filter(|s| *s != (0, 0));
        }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |t| t.as_nanos() as u64);
        let (does, sound) = play.front.step(&m, &words, erase, seed);
        if let Some(sound) = sound {
            play.fx.push(Fx::Sound(sound, None));
        }
        match does {
            Some(FrontDoes::Play(slot, save)) => play.begin(slot, *save),
            Some(FrontDoes::Erase(slot)) => {
                // A forgotten delver is put aside, not burned: the last one can be had back by hand.
                let path = Save::path(&options::home(), slot);
                if let Err(error) = std::fs::rename(&path, path.with_extension("forgotten")) {
                    warn!("Could not forget a delver: {error}");
                }
            }
            Some(FrontDoes::Settings) => play.panel.show(),
            Some(FrontDoes::Quit) => play.quit = true,
            None => {}
        }
        return;
    };

    let mut new = to_body(&d, &o);
    if o.on(Set::RunHolds) {
        flick.run = (flick.run != o.binds.hit(&d, Do::Sprint)) && new.walk.length() > 0.3;
        new.sprint = flick.run;
    }
    if o.on(Set::BlockHolds) {
        flick.block = (flick.block != o.binds.hit(&d, Do::Block)) && !new.light && !new.heavy && !new.dodge;
        new.block = flick.block;
    }
    game.rules = crate::sim::game::Rules { harm: [0.45, 0.72, 1.0, 1.4][o.n(Set::Hard) as usize], window: o.part(Set::Window), fright: o.n(Set::Fright) as u8 };
    if game.body.lock.is_some() {
        // A flick of the stick, or a sweep of the mouse, looks to the next one.
        let x = d.right.x;
        flick.mouse = (flick.mouse + d.mouse.x) * (-8.0 * dt).exp();
        if x.abs() > 0.6 && !flick.away {
            (new.lock_step, flick.away) = (x.signum() as i32, true);
        } else if flick.mouse.abs() > 260.0 {
            (new.lock_step, flick.mouse) = (flick.mouse.signum() as i32, 0.0);
        }
        if x.abs() < 0.3 {
            flick.away = false;
        }
    } else {
        flick.mouse = 0.0;
    }
    let tab = game.view().filter(|v| !v.tabs.is_empty()).map_or(0, |v| v.tab + 1);
    new.menu = to_page(&d, &o, &sheet, cursor, moved, tab);
    let mut ask = add_up(&play.ask, new);
    (ask.yaw, ask.pitch) = play.look;
    play.owed += if play.still { 0.0 } else { dt };
    // A slow machine is played slowly, not in leaps.
    play.owed = play.owed.min(STEP * 6.0);
    while play.owed >= STEP {
        play.owed -= STEP;
        let paused = game.paused();
        if paused != flick.page {
            // The button that opened or shut a page is not also a blow.
            flick.page = paused;
            ask = Input { walk: ask.walk, yaw: ask.yaw, pitch: ask.pitch, block: ask.block, sprint: ask.sprint, ..Input::default() };
        }
        game.step(&ask);
        play.steps += 1;
        play.fx.append(&mut game.fx);
        // Said once; what is held goes on.
        ask = Input { walk: ask.walk, yaw: ask.yaw, pitch: ask.pitch, block: ask.block, sprint: ask.sprint, light_held: ask.light_held, ..Input::default() };
        if play.fx.contains(&Fx::Enter) {
            play.black = 1.0;
            play.owed = 0.0;
        }
    }
    play.ask = ask;
    play.between = play.owed / STEP;
    if game.settings {
        game.settings = false;
        play.panel.show();
    }
    let (left, saved) = (game.leave, play.fx.contains(&Fx::Saved) || play.fx.contains(&Fx::Enter));
    for fx in &play.fx {
        if let Fx::Rumble(heavy, light, secs) = fx {
            rumble.kick(*heavy, *light, *secs);
        }
    }
    if saved || left {
        play.keep();
    }
    if left {
        play.game = None;
        let dir = options::home();
        play.front = Front::new(std::array::from_fn::<_, SLOTS, _>(|i| Save::read(&dir, i)));
        play.later = vec![Fx::Enter];
        play.black = 1.0;
    }
}

/// The mouse belongs to the eyes in play, and to the page when there is one.
fn window(play: Res<Play>, o: Res<Options>, d: Res<Devices>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut w) = windows.single_mut() else { return };
    let playing = play.game.as_ref().is_some_and(|g| !g.paused()) && !play.panel.open && w.focused;
    let grab = if playing { if cfg!(target_os = "linux") || cfg!(target_os = "macos") { CursorGrabMode::Locked } else { CursorGrabMode::Confined } } else { CursorGrabMode::None };
    let shown = !playing && !d.is_pad();
    if w.cursor_options.grab_mode != grab {
        w.cursor_options.grab_mode = grab;
    }
    if w.cursor_options.visible != shown {
        w.cursor_options.visible = shown;
    }
    if playing && grab == CursorGrabMode::Confined {
        let middle = Vec2::new(w.width(), w.height()) / 2.0;
        w.set_cursor_position(Some(middle));
    }
    if o.is_changed() {
        let mode = if o.on(Set::Full) { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
        if w.mode != mode {
            w.mode = mode;
        }
        let present = if o.on(Set::Vsync) { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
        if w.present_mode != present {
            w.present_mode = present;
        }
    }
}

fn leave(mut play: ResMut<Play>, mut closing: EventReader<bevy::window::WindowCloseRequested>, mut exit: EventWriter<AppExit>) {
    if closing.read().next().is_some() {
        play.keep();
    }
    if play.quit {
        exit.write(AppExit::Success);
    }
}
