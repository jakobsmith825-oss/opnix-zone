//! The menus: what is on every page, and what happens when something on one is chosen. Also
//! looks after the studio's file: it saves itself.

use crate::{
    booth::Booth,
    clipboard,
    hands::Me,
    panel,
    people::{HATS, Style},
    save::{self, Settings},
    session::{GAME, RIGHTS, Session, Standing},
    sound::{Fx, Sound},
    stage::Quality,
    starts,
    studio::{Id, FLOORS, OUTSIDE, Op, Room, Studio, WALLS, WINDOWS},
    things::{COLORS, GLOWS, Shelf, What, find, items},
    ui::{Block, Card, Does, Fill, Page, Says, Slides},
};
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    ui::RelativeCursorPosition,
    window::{PrimaryWindow, WindowMode},
};
use oz_net::lan::Finder;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Studio,
    Friends,
    Room,
    You,
    Takes,
    Settings,
    Help,
}

const TABS: [(Tab, &str); 7] = [(Tab::Studio, "STUDIOS"), (Tab::Friends, "FRIENDS"), (Tab::Room, "THE ROOM"), (Tab::You, "YOU"), (Tab::Takes, "RECORDINGS"), (Tab::Settings, "SETTINGS"), (Tab::Help, "HOW TO PLAY")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Search,
    Name,
    Code,
    Studio,
    Chat,
    /// A board somebody writes on.
    Board,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dial {
    Volume,
    Mouse,
    Fov,
    Size,
    Width,
    Height,
    Depth,
    Light,
    Strip,
    Panels,
    Tempo,
}

impl Dial {
    fn of_room(self) -> bool {
        matches!(self, Dial::Width | Dial::Height | Dial::Depth | Dial::Light | Dial::Strip | Dial::Panels)
    }
    fn range(self) -> (f32, f32) {
        match self {
            Dial::Mouse => (0.1, 3.0),
            Dial::Fov => (45.0, 100.0),
            Dial::Size => (0.6, 1.6),
            Dial::Width => (Room::LEAST[0], Room::MOST[0]),
            Dial::Height => (Room::LEAST[1], Room::MOST[1]),
            Dial::Depth => (Room::LEAST[2], Room::MOST[2]),
            Dial::Tempo => (40.0, 220.0),
            _ => (0.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Wall,
    WallColor,
    Floor,
    Window(u8),
    Outside,
    Strip,
    Body,
    Light,
    Hat,
    Quality,
    Buffer,
    Rights,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Close,
    Go(Tab),
    Shelf(Option<Shelf>),
    Take(&'static str),
    Type(Field),
    New(usize),
    Open(String),
    Bin(String),
    Copy,
    Host,
    Shut,
    CopyCode,
    CopyInvite,
    PasteReply,
    CopyReply,
    Join(String),
    PasteJoin,
    Kick(u8),
    /// Go and stand next to somebody.
    Visit(u8),
    Pick(Pick, u8),
    Flip(u8),
    Record,
    Listen(String),
    Hush,
    Wipe,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Screen {
    #[default]
    None,
    Main,
    Shop,
    Chat,
    Board(Id),
}

#[derive(Resource, Default)]
pub struct Menu {
    screen: Screen,
    tab: Option<Tab>,
    shelf: Option<Shelf>,
    pub typing: Option<Field>,
    text: String,
    wrote: Option<String>,
    pub page: Option<Page>,
    pub drawn: Option<Page>,
    /// A key has already done something this frame.
    pub ate: bool,
    /// Asked once before throwing something away.
    sure: Option<String>,
    recent: Vec<&'static str>,
    /// The room as the sliders have it, until they are let go.
    room: Option<Room>,
    finder: Option<Mutex<Finder>>,
    searched: f32,
    slug: Option<String>,
    saved: u32,
    since: f32,
    tapes: Option<std::thread::JoinHandle<()>>,
    was_guest: bool,
    listening: Option<String>,
    /// The screen is left bare for this many frames: a photo.
    pub hidden: u8,
    takes: Vec<(String, String, f32)>,
}

impl Menu {
    pub fn busy(&self) -> bool {
        self.screen != Screen::None
    }
    pub fn chatting(&self) -> Option<&str> {
        (self.screen == Screen::Chat).then_some(&self.text)
    }
    pub fn open_main(&mut self) {
        self.screen = Screen::Main;
        self.tab.get_or_insert(Tab::Studio);
        (self.typing, self.sure) = (None, None);
    }
    pub fn open_at(&mut self, tab: Tab) {
        self.tab = Some(tab);
        self.open_main();
    }
    pub fn open_help(&mut self) {
        self.open_at(Tab::Help);
    }
    pub fn open_shop(&mut self) {
        self.screen = Screen::Shop;
        self.text.clear();
        self.typing = Some(Field::Search);
    }
    pub fn open_chat(&mut self) {
        self.screen = Screen::Chat;
        self.text.clear();
        self.typing = Some(Field::Chat);
    }
    pub fn open_board(&mut self, id: Id, words: &str) {
        self.screen = Screen::Board(id);
        self.text = words.into();
        self.typing = Some(Field::Board);
    }
    fn close(&mut self) {
        self.screen = Screen::None;
        self.typing = None;
        self.room = None;
        self.ate = true;
    }

    // ---- The file ----------------------------------------------------------------------------

    /// Moves into a studio of one's own.
    pub fn move_in(&mut self, slug: Option<String>, studio: Studio, session: &mut Session, sound: &mut Sound, settings: &mut Settings) {
        let slug = slug.unwrap_or_else(|| save::new_slug(&studio.name));
        session.shut("THE HOST WENT TO ANOTHER STUDIO");
        session.enter(studio, 0, sound);
        for t in save::open_tapes(&slug) {
            if let Some(r) = sound.reel(t.id) {
                save::wind(&r, &t);
            }
        }
        settings.last_studio.clone_from(&slug);
        settings.save();
        self.slug = Some(slug);
        self.saved = session.edits;
    }

    pub fn keep(&mut self, session: &Session, sound: &Sound, wait: bool) {
        let Some(slug) = self.slug.clone().filter(|_| !session.is_guest()) else { return };
        save::store(&slug, &Studio { playing: false, ..session.studio.clone() });
        self.saved = session.edits;
        if self.tapes.as_ref().is_none_or(|t| t.is_finished()) || wait {
            let reels = session.studio.things.keys().filter_map(|id| Some((*id, sound.reel(*id)?))).collect();
            self.tapes = save::store_tapes(&slug, reels);
        }
        if let Some(t) = self.tapes.take_if(|_| wait) {
            let _ = t.join();
        }
    }
}

fn button(label: impl Into<String>, value: impl Into<String>, act: Act) -> Block {
    Block::Button { label: label.into(), value: value.into(), act, lit: false }
}
fn head(t: &str) -> Block {
    Block::Head(t.into())
}
fn say(t: impl Into<String>) -> Block {
    Block::Words(t.into())
}

fn choice(label: &str, all: &[&str], now: u8, pick: Pick) -> Block {
    Block::Choice { label: label.into(), all: all.iter().enumerate().map(|(n, t)| (t.to_string(), Act::Pick(pick, n as u8))).collect(), now: now as usize }
}
fn swatches(label: &str, all: &[(&str, u32)], now: u8, pick: Pick) -> Block {
    Block::Swatches { label: label.into(), colors: all.iter().map(|c| c.1).collect(), now: now as usize, acts: (0..all.len()).map(|n| Act::Pick(pick, n as u8)).collect() }
}
fn slider(label: &str, what: Dial) -> Block {
    Block::Slider { label: label.into(), what }
}

/// What a shelf's cards are edged with.
fn shelf_color(s: Shelf) -> u32 {
    match s {
        Shelf::Module(g) => {
            let v = panel::accent(g);
            let k = |x: f32| (x.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u32;
            k(v.x) << 16 | k(v.y) << 8 | k(v.z)
        }
        Shelf::Racks => 0xb98a57,
        Shelf::Desks => 0xa8764a,
        Shelf::Seats => 0x3fa39b,
        Shelf::Lights => 0xffb066,
        Shelf::Plants => 0x6fae4f,
        Shelf::Walls => 0x8f7fc9,
        Shelf::Fun => 0xff7ab0,
    }
}

const HELP: [(&str, &str); 8] = [
    ("GETTING ABOUT", "W A S D WALK. SHIFT RUNS, SPACE JUMPS, C CROUCHES. TAB FREES THE POINTER, WHICH IS HANDY AT A RACK: THEN DRAG WITH THE RIGHT BUTTON TO LOOK ROUND. HOLD THE RIGHT BUTTON TO ZOOM IN."),
    ("KNOBS AND SWITCHES", "DRAG A KNOB UP OR DOWN, OR ROLL THE WHEEL OVER IT. SHIFT IS FINER. THE MIDDLE BUTTON PUTS IT BACK THE WAY IT CAME."),
    ("CABLES", "DRAG FROM ONE JACK TO ANOTHER, OR CLICK BOTH. PULL A CABLE OUT AT ITS INPUT. AN OUTPUT CAN FEED AS MANY INPUTS AS YOU LIKE: HOLD SHIFT TO KEEP PULLING. L THINS OUT THE CABLES SO YOU CAN READ THE PANELS. SOUND HAS TO REACH A SPEAKER OR A HEADPHONE BOX BEFORE YOU HEAR IT."),
    ("PLAYING", "CLICK KEYS AND PADS, OR PRESS F AT AN INSTRUMENT AND PLAY WITH YOUR COMPUTER'S KEYBOARD: Z TO M IS ONE OCTAVE, Q TO U THE NEXT. A MIDI KEYBOARD JUST WORKS. P STARTS AND STOPS THE CLOCK, [ AND ] CHANGE THE TEMPO."),
    ("BUILDING", "B OPENS THE CATALOGUE. CLICK A THING AND PUT IT DOWN. G MOVES WHAT YOU LOOK AT, N MAKES ONE MORE, V CHANGES ITS COLOUR, X TAKES IT AWAY. CTRL + Z TAKES ANYTHING BACK."),
    ("RECORDING", "R RECORDS WHAT GOES THROUGH THE MASTER MACHINE TO A FILE, FOR EVERYBODY IN THE STUDIO. TAPE MACHINES AND LOOPERS KEEP THEIR TAPE WITH THE STUDIO."),
    ("LISTENING", "EVERY SPEAKER STANDS SOMEWHERE AND SOUNDS LIKE IT. H PUTS ON HEADPHONES: THEN YOU HEAR ONLY WHAT IS PLUGGED INTO THEIR BOX."),
    ("TOGETHER", "T TALKS, 1 TO 8 WAVE, DANCE AND CLAP, E SITS DOWN OR USES A THING, F5 SHOWS YOURSELF, F2 TAKES A PHOTO. EVERYBODY CAN PLAY AND PATCH THE SAME RACK AT ONCE."),
];

impl Menu {
    fn build(&self, session: &Session, settings: &Settings, sound: &Sound) -> Option<Page> {
        match self.screen {
            Screen::None | Screen::Chat => None,
            Screen::Shop => Some(self.shop()),
            Screen::Board(_) => Some(Page {
                title: "WRITE".into(),
                sub: "EVERYBODY SEES IT WHILE YOU TYPE.".into(),
                blocks: vec![Block::Field { label: "WORDS".into(), text: self.text.replace('\n', " / "), field: Field::Board, open: true }, say("ENTER BEGINS A NEW LINE. A LINE THAT BEGINS WITH * IS RED, ONE WITH - IS BLUE."), Block::Row(vec![("DONE".into(), Act::Close, true), ("WIPE IT CLEAN".into(), Act::Wipe, false)])],
                foot: "ESC: DONE".into(),
                ..default()
            }),
            Screen::Main => Some(self.main(session, settings, sound)),
        }
    }

    fn shop(&self) -> Page {
        let search = self.text.trim().to_ascii_uppercase();
        let mut tabs = vec![("ALL".to_string(), Act::Shelf(None), self.shelf.is_none() && search.is_empty())];
        tabs.extend(Shelf::all().into_iter().map(|s| (s.name().to_string(), Act::Shelf(Some(s)), self.shelf == Some(s) && search.is_empty())));
        let card = |key: &'static str| find(key).map(|i| Card { key, name: i.name.into(), tint: shelf_color(i.shelf), act: Act::Take(key) });
        let mut blocks = vec![Block::Field { label: "FIND".into(), text: self.text.clone(), field: Field::Search, open: true }];
        if search.is_empty() {
            if self.shelf.is_none() && !self.recent.is_empty() {
                blocks.push(head("LATELY"));
                blocks.push(Block::Cards(self.recent.iter().filter_map(|k| card(k)).collect()));
            }
            for s in Shelf::all().into_iter().filter(|s| self.shelf.is_none_or(|o| o == *s)) {
                if self.shelf.is_none() {
                    blocks.push(head(s.name()));
                }
                blocks.push(Block::Cards(items().iter().filter(|i| i.shelf == s).filter_map(|i| card(i.key)).collect()));
            }
        } else {
            let found = self.found();
            blocks.push(if found.is_empty() { say("NOTHING LIKE THAT") } else { Block::Cards(found.into_iter().filter_map(card).collect()) });
        }
        Page { title: "CATALOGUE".into(), sub: "TYPE TO FIND, CLICK TO TAKE. MODULES GO INTO A RACK, THE REST ANYWHERE.".into(), tabs, blocks, foot: "ENTER: THE FIRST ONE   ESC: NEVER MIND   HOLD SHIFT WHILE PLACING TO PUT DOWN SEVERAL".into(), wide: true }
    }

    fn found(&self) -> Vec<&'static str> {
        let search = self.text.trim().to_ascii_uppercase();
        let all = |i: &crate::things::Item| {
            let help = i.module().map(|m| oz_rack::modules::all()[m].help.to_ascii_uppercase()).unwrap_or_default();
            let words = format!("{} {} {help}", i.name, i.shelf.name());
            search.split_whitespace().all(|w| words.contains(w))
        };
        let mut out: Vec<_> = items().iter().filter(|i| all(i)).collect();
        // Those called that before those that only mention it.
        out.sort_by_key(|i| (!i.name.starts_with(&search), !i.name.contains(&search)));
        out.into_iter().map(|i| i.key).collect()
    }

    fn main(&self, session: &Session, settings: &Settings, sound: &Sound) -> Page {
        let tab = self.tab.unwrap_or(Tab::Studio);
        let mut tabs: Vec<_> = TABS.iter().map(|(t, name)| (name.to_string(), Act::Go(*t), *t == tab)).collect();
        tabs.insert(0, ("BACK TO THE MUSIC".into(), Act::Close, false));
        tabs.push(("QUIT".into(), Act::Quit, false));
        let guest = session.is_guest();
        let field = |label: &str, text: &str, field: Field| Block::Field { label: label.into(), text: if self.typing == Some(field) { self.text.clone() } else { text.into() }, field, open: self.typing == Some(field) };
        let mut sub = String::new();
        let blocks = match tab {
            Tab::Studio => {
                sub = "YOUR STUDIO SAVES ITSELF, TAPES AND ALL.".into();
                let mut out = Vec::new();
                if guest {
                    out.push(say(format!("YOU ARE VISITING {}.", session.studio.name)));
                    out.push(button("TAKE A COPY HOME", "ROOM, RACKS, CABLES, TAPES", Act::Copy));
                    out.push(button("LEAVE", "BACK TO YOUR OWN", Act::Shut));
                } else {
                    out.push(field("THIS ONE", &session.studio.name, Field::Studio));
                }
                out.push(slider("TEMPO", Dial::Tempo));
                out.push(head("START A NEW ONE"));
                out.push(Block::Row(starts::ALL.iter().enumerate().map(|(n, s)| (s.0.to_string(), Act::New(n), false)).collect()));
                let mine = save::list();
                if !mine.is_empty() {
                    out.push(head("YOUR STUDIOS"));
                }
                for (slug, name) in mine.into_iter().take(40) {
                    let here = self.slug.as_ref() == Some(&slug) && !guest;
                    if here {
                        out.push(Block::Button { label: name, value: "YOU ARE HERE".into(), act: Act::Close, lit: true });
                    } else {
                        out.push(button(name, "OPEN", Act::Open(slug.clone())));
                        out.push(Block::Row(vec![(if self.sure.as_ref() == Some(&slug) { "REALLY THROW IT AWAY?".into() } else { "THROW AWAY".into() }, Act::Bin(slug), false)]));
                    }
                }
                out
            }
            Tab::Friends => {
                let mut out = Vec::new();
                match &session.standing {
                    Standing::Hosting => {
                        sub = "YOUR DOOR IS OPEN. GIVE FRIENDS THE CODE.".into();
                        out.push(Block::Button { label: session.code.clone().unwrap_or_else(|| "NO CODE: THIS COMPUTER ONLY".into()), value: "COPY THE CODE".into(), act: Act::CopyCode, lit: true });
                        out.push(choice("GUESTS MAY", &RIGHTS, session.rights, Pick::Rights));
                        out.push(head("IN THE STUDIO"));
                        for p in &session.people {
                            if p.who == session.me {
                                out.push(say(format!("{}  (YOU)", p.name)));
                            } else {
                                out.push(Block::Row(vec![(format!("{}   {} MS", p.name, p.ping), Act::Visit(p.who), false), ("GO THERE".into(), Act::Visit(p.who), false), ("ASK TO LEAVE".into(), Act::Kick(p.who), false)]));
                            }
                        }
                        out.push(head("THE CODE DOES NOT WORK?"));
                        out.push(say("SEND THEM A LONG INVITE INSTEAD. IF THEIR GAME SHOWS A REPLY, HAVE THEM SEND IT TO YOU AND PASTE IT HERE."));
                        out.push(Block::Row(vec![(if session.invite.is_some() { "COPY LONG INVITE".into() } else { "LONG INVITE: ONE MOMENT".into() }, Act::CopyInvite, false), ("PASTE THEIR REPLY".into(), Act::PasteReply, false)]));
                        out.push(head(""));
                        out.push(button("CLOSE THE DOOR", "EVERYBODY GOES HOME", Act::Shut));
                    }
                    Standing::Visiting => {
                        sub = format!("YOU ARE IN {}. YOU MAY: {}.", session.studio.name, RIGHTS[session.rights as usize % 3]);
                        session.people.iter().for_each(|p| out.push(say(format!("{}{}   {} MS", p.name, if p.who == session.me { "  (YOU)" } else if p.who == 0 { "  (HOST)" } else { "" }, p.ping))));
                        out.push(button("LEAVE", "BACK TO YOUR OWN", Act::Shut));
                    }
                    other => {
                        match other {
                            Standing::Joining(what) => {
                                sub = format!("{what} ...");
                                if session.reply.is_some() {
                                    out.push(button("SEND THIS REPLY TO THE HOST", "COPY", Act::CopyReply));
                                }
                                out.push(button("NEVER MIND", "", Act::Shut));
                            }
                            Standing::Over(why) => sub = why.clone(),
                            _ => sub = "MAKE MUSIC TOGETHER: UP TO EIGHT, IN ONE ROOM, AT THE SAME RACK.".into(),
                        }
                        out.push(head("AT YOUR PLACE"));
                        out.push(button("OPEN YOUR DOOR", "OTHERS CAN COME IN", Act::Host));
                        out.push(head("AT SOMEBODY ELSE'S"));
                        out.push(field("THEIR CODE", &settings.last_code, Field::Code));
                        out.push(Block::Row(vec![("GO".into(), Act::Join(if self.typing == Some(Field::Code) { self.text.clone() } else { settings.last_code.clone() }), true), ("PASTE AND GO".into(), Act::PasteJoin, false)]));
                        out.push(head("ON THIS NETWORK"));
                        let found = self.finder.as_ref().and_then(|f| f.lock().ok().map(|f| f.found.clone())).unwrap_or_default();
                        if found.is_empty() {
                            out.push(say("NOBODY'S DOOR IS OPEN HERE RIGHT NOW."));
                        }
                        for f in found {
                            out.push(button(f.name.clone(), format!("{} INSIDE   GO IN", f.players), Act::Join(f.address.to_string())));
                        }
                    }
                }
                out
            }
            Tab::Room => {
                let r = self.room.as_ref().unwrap_or(&session.studio.room);
                if !session.may(2) {
                    vec![say("THE HOST KEEPS THE ROOM THE WAY IT IS.")]
                } else {
                    vec![
                        head("SIZE"), slider("WIDTH", Dial::Width), slider("DEPTH", Dial::Depth), slider("HEIGHT", Dial::Height),
                        head("LIGHT"), slider("CEILING LAMPS", Dial::Light), slider("LIGHT STRIP", Dial::Strip), swatches("STRIP COLOUR", &GLOWS, r.strip, Pick::Strip), slider("PANEL LIGHTS", Dial::Panels),
                        head("OUTSIDE"), choice("VIEW", &OUTSIDE, r.outside, Pick::Outside),
                        choice("NORTH WALL", &WINDOWS, r.windows[0], Pick::Window(0)), choice("EAST WALL", &WINDOWS, r.windows[1], Pick::Window(1)), choice("SOUTH WALL", &WINDOWS, r.windows[2], Pick::Window(2)), choice("WEST WALL", &WINDOWS, r.windows[3], Pick::Window(3)),
                        head("WALLS AND FLOOR"), choice("WALLS", &WALLS, r.wall, Pick::Wall), swatches("PAINT", &COLORS, r.wall_color, Pick::WallColor), choice("FLOOR", &FLOORS, r.floor, Pick::Floor),
                    ]
                }
            }
            Tab::You => {
                let s = settings.style;
                vec![field("NAME", &settings.name, Field::Name), swatches("BODY", &COLORS, s.body, Pick::Body), swatches("FACE", &GLOWS, s.light, Pick::Light), choice("HAT", &HATS, s.hat, Pick::Hat), Block::Gap, say("F5 SHOWS YOURSELF. 1 TO 8 WAVE, DANCE, NOD, BANG YOUR HEAD, CLAP, PUT YOUR HANDS UP, SHRUG AND SPIN, IN TIME WITH THE MUSIC.")]
            }
            Tab::Takes => {
                sub = "24 BIT WAV FILES, READY FOR ANY MUSIC PROGRAM.".into();
                let on = sound.recording.is_some();
                let mut out = vec![Block::Button { label: if on { "STOP RECORDING" } else { "RECORD" }.into(), value: "R".into(), act: Act::Record, lit: on }];
                out.push(Block::Row(vec![(format!("KEEP TAKES OTHERS START: {}", if settings.keep_takes { "YES" } else { "NO" }), Act::Flip(2), settings.keep_takes)]));
                if let Some(dir) = save::recordings() {
                    out.push(say(format!("THEY ARE IN {}", dir.display())));
                }
                if self.listening.is_some() {
                    out.push(button("STOP LISTENING", "", Act::Hush));
                }
                out.push(head("YOUR TAKES"));
                if self.takes.is_empty() {
                    out.push(say("NONE YET."));
                }
                for (path, name, secs) in self.takes.iter().take(60) {
                    out.push(Block::Button { label: name.clone(), value: format!("{}:{:02}   LISTEN", *secs as u32 / 60, *secs as u32 % 60), act: Act::Listen(path.clone()), lit: self.listening.as_ref() == Some(path) });
                }
                out
            }
            Tab::Settings => vec![
                head("SOUND"), slider("VOLUME", Dial::Volume), choice("ANSWERS IN", &["3 MS", "6 MS", "12 MS", "24 MS"], settings.buffer, Pick::Buffer), say(format!("{} AT {} HZ. LONGER IS SAFER IF IT CRACKLES. CHANGES WHEN THE GAME NEXT STARTS.", sound.card, sound.sr)),
                head("PICTURE"), choice("QUALITY", &["LIGHT", "GOOD", "EVERYTHING"], settings.quality, Pick::Quality), slider("HOW WIDE YOU SEE", Dial::Fov), slider("SIZE OF LETTERS", Dial::Size),
                Block::Row(vec![("FULL SCREEN".into(), Act::Flip(0), settings.fullscreen), ("HINTS".into(), Act::Flip(3), settings.hints)]),
                head("MOUSE"), slider("SPEED", Dial::Mouse), Block::Row(vec![("UPSIDE DOWN".into(), Act::Flip(1), settings.upside_down)]),
            ],
            Tab::Help => HELP.iter().flat_map(|(t, w)| [head(t), say(*w)]).collect(),
        };
        Page { title: TABS.iter().find(|t| t.0 == tab).map_or("", |t| t.1).into(), sub, tabs, blocks, foot: String::new(), wide: false }
    }
}

fn dial(what: Dial, room: &Room, session: &Session, settings: &Settings) -> (f32, String) {
    let v = match what {
        Dial::Volume => settings.volume,
        Dial::Mouse => settings.mouse,
        Dial::Fov => settings.fov,
        Dial::Size => settings.ui,
        Dial::Width => room.size[0],
        Dial::Height => room.size[1],
        Dial::Depth => room.size[2],
        Dial::Light => room.light,
        Dial::Strip => room.strip_light,
        Dial::Panels => room.panel_light,
        Dial::Tempo => session.studio.bpm,
    };
    let (lo, hi) = what.range();
    let text = match what {
        Dial::Width | Dial::Height | Dial::Depth => format!("{v:.1} M"),
        Dial::Fov => format!("{v:.0}"),
        Dial::Tempo => format!("{v:.0} BPM"),
        Dial::Mouse | Dial::Size => format!("X {v:.2}"),
        _ => format!("{:.0} %", v * 100.0),
    };
    ((v - lo) / (hi - lo), text)
}

/// Keys, clicks, sliders and typing.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn run(
    time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, mut typed: EventReader<KeyboardInput>, mut menu: ResMut<Menu>, mut session: ResMut<Session>, mut sound: ResMut<Sound>, mut settings: ResMut<Settings>,
    mut me: ResMut<Me>, mut booth: ResMut<Booth>, mut quality: ResMut<Quality>, mut exit: EventWriter<AppExit>, mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut ui: ParamSet<(Query<(&Interaction, &Does), Changed<Interaction>>, Query<(&Interaction, &Slides, &RelativeCursorPosition)>, Query<(&Fill, &mut Node)>, Query<(&Says, &mut Text)>)>,
) {
    let menu = &mut *menu;
    let (session, sound) = (&mut *session, &mut *sound);
    menu.ate = false;
    let now = time.elapsed_secs();
    let mut acts: Vec<Act> = ui.p0().iter().filter(|(i, _)| **i == Interaction::Pressed).map(|(_, d)| d.0.clone()).collect();

    // Typing.
    let fresh: Vec<_> = typed.read().filter(|e| e.state.is_pressed()).cloned().collect();
    if let Some(field) = menu.typing {
        let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::SuperLeft);
        for e in fresh {
            match &e.logical_key {
                Key::Character(c) if ctrl && c.eq_ignore_ascii_case("v") => menu.text.extend(clipboard::paste().unwrap_or_default().chars().filter(|c| !c.is_control())),
                Key::Character(c) if !ctrl => menu.text.extend(c.chars().filter(|c| c.is_ascii_graphic())),
                Key::Space => menu.text.push(' '),
                Key::Backspace => drop(if ctrl { menu.text.clear(); None } else { menu.text.pop() }),
                Key::Enter => {
                    match field {
                        Field::Search => acts.extend(menu.found().first().filter(|_| !menu.text.trim().is_empty()).map(|k| Act::Take(k))),
                        Field::Chat => {
                            session.say(&menu.text.clone());
                            menu.close();
                        }
                        Field::Board => menu.text.push('\n'),
                        Field::Code => acts.push(Act::Join(menu.text.clone())),
                        _ => {}
                    }
                    if !matches!(field, Field::Search | Field::Board) {
                        menu.commit(session, sound, &mut settings);
                    }
                }
                _ => {}
            }
        }
        let most = match field { Field::Name => 14, Field::Studio => 24, Field::Chat => 120, Field::Search => 30, Field::Code => 900, Field::Board => crate::studio::MOST_WORDS };
        menu.text.truncate(menu.text.char_indices().nth(most).map_or(menu.text.len(), |c| c.0));
        if let Screen::Board(id) = menu.screen && menu.wrote.as_ref() != Some(&menu.text) {
            menu.wrote = Some(menu.text.clone());
            session.act(Op::Write { id, words: menu.text.to_ascii_uppercase() }, sound);
        }
    }
    if keys.just_pressed(KeyCode::Escape) && menu.busy() {
        if menu.typing.is_some_and(|f| !matches!(f, Field::Search | Field::Chat | Field::Board)) { menu.typing = None } else { acts.push(Act::Close) }
        menu.ate = true;
    }
    if keys.just_pressed(KeyCode::KeyR) && !menu.busy() && me.play.is_none() && me.arcade.is_none() && matches!(me.grip, crate::hands::Grip::None) {
        acts.push(Act::Record);
    }
    if keys.just_pressed(KeyCode::F11) {
        acts.push(Act::Flip(0));
    }

    for act in acts {
        if !matches!(act, Act::Type(_)) && menu.typing.is_some_and(|f| !matches!(f, Field::Search | Field::Chat | Field::Board)) {
            menu.commit(session, sound, &mut settings);
        }
        sound.fx(Fx::Tick, None, 0.3);
        menu.act(act, session, sound, &mut settings, &mut me, &mut exit);
    }

    // Sliders.
    let mut room = menu.room.clone().unwrap_or_else(|| session.studio.room.clone());
    let mut pulled = None;
    for (i, s, at) in &ui.p1() {
        if *i == Interaction::Pressed && let Some(p) = at.normalized {
            pulled = Some((s.0, p.x.clamp(0.0, 1.0)));
        }
    }
    if let Some((what, k)) = pulled {
        let (lo, hi) = what.range();
        let v = lo + (hi - lo) * k;
        match what {
            Dial::Volume => settings.volume = v,
            Dial::Mouse => settings.mouse = v,
            Dial::Fov => settings.fov = v.round(),
            Dial::Size => {}
            Dial::Width => room.size[0] = (v * 5.0).round() / 5.0,
            Dial::Height => room.size[1] = (v * 10.0).round() / 10.0,
            Dial::Depth => room.size[2] = (v * 5.0).round() / 5.0,
            Dial::Light => room.light = v,
            Dial::Strip => room.strip_light = v,
            Dial::Panels => room.panel_light = v,
            Dial::Tempo => {
                let bpm = v.round();
                if bpm != session.studio.bpm {
                    let playing = session.studio.playing;
                    session.act(Op::Play { playing, bpm }, sound);
                }
            }
        }
        if what == Dial::Size {
            // (Letters under the pointer must not run away from it: when it is let go.)
            menu.searched = -v;
        }
        if what.of_room() {
            menu.room = Some(room.clone());
        }
    }
    if mouse.just_released(MouseButton::Left) {
        if menu.searched < 0.0 {
            settings.ui = -menu.searched;
            menu.searched = 0.0;
        }
        if let Some(r) = menu.room.take().filter(|r| *r != session.studio.room) {
            session.act_kept(vec![Op::Room(r)], sound);
        }
        if menu.busy() && settings.is_changed() {
            settings.save();
        }
    }
    let shown = |what: Dial| if what == Dial::Size && menu.searched < 0.0 { let v = -menu.searched; ((v - 0.6) / 1.0, format!("X {v:.2}")) } else { dial(what, &room, session, &settings) };
    for (f, mut node) in &mut ui.p2() {
        let want = Val::Percent(shown(f.0).0.clamp(0.0, 1.0) * 100.0);
        if node.width != want {
            node.width = want;
        }
    }
    for (s, mut text) in &mut ui.p3() {
        let want = shown(s.0).1;
        if text.0 != want {
            text.0 = want;
        }
    }

    // Doors on this network.
    if menu.screen == Screen::Main && menu.tab == Some(Tab::Friends) && !session.is_guest() && session.standing != Standing::Hosting {
        if menu.searched <= now && !matches!(menu.finder.as_ref().map(|f| f.lock().is_ok_and(|mut f| f.poll())), Some(true)) {
            if menu.finder.is_none() || now - menu.searched > 4.0 {
                menu.finder = Finder::start_for(GAME).ok().map(Mutex::new);
                menu.searched = now;
            }
        }
    }

    // Whatever happened to the others.
    if session.moved_in {
        session.moved_in = false;
        me.let_go(session, sound);
        let yaw = me.yaw;
        *me = Me::default();
        me.yaw = yaw;
        let [w, _, d] = session.studio.room.size;
        me.at = Vec3::new(1.4f32.min(w * 0.3) - session.me as f32 * 0.4, 0.0, (d * 0.22).min(2.0));
        if session.is_guest() {
            menu.was_guest = true;
            menu.close();
            session.notes.push(format!("WELCOME TO {}", session.studio.name));
        }
    }
    if menu.was_guest && !session.is_guest() {
        // Home again.
        menu.was_guest = false;
        let why = session.standing.clone();
        let slug = menu.slug.clone();
        let studio = slug.as_ref().and_then(|s| save::open(s)).unwrap_or_else(starts::night);
        menu.move_in(slug, studio, session, sound, &mut settings);
        if let Standing::Over(why) = why {
            session.notes.push(why.clone());
            session.standing = Standing::Over(why);
        }
        menu.open_at(Tab::Friends);
    }
    if let Some(s) = &menu.listening && !sound.shooting() {
        let _ = s;
        menu.listening = None;
    }

    // The studio looks after itself.
    menu.since += time.delta_secs();
    if menu.since > 20.0 {
        menu.since = 0.0;
        if menu.saved != session.edits || session.studio.things.values().any(|t| ["fourtrack", "looper"].contains(&t.key.as_str())) {
            menu.keep(session, sound, false);
        }
    }
    sound.volume(settings.volume);
    sound.keep_takes = settings.keep_takes;
    let q = Quality(settings.quality);
    if *quality != q {
        *quality = q;
    }
    if let Ok(mut w) = windows.single_mut() {
        let mode = if settings.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
        if w.mode != mode {
            w.mode = mode;
        }
    }
    if menu.screen == Screen::Shop {
        let first = menu.drawn.as_ref().is_none_or(|p| p.title != "CATALOGUE");
        let page = menu.shop();
        if first || menu.page.as_ref() != Some(&page) {
            let cards: Vec<&'static str> = page.blocks.iter().filter_map(|b| if let Block::Cards(c) = b { Some(c.iter().map(|c| c.key)) } else { None }).flatten().take(48).collect();
            booth.want(cards.into_iter());
        }
        menu.page = Some(page);
    } else if matches!(menu.screen, Screen::Main | Screen::Board(_)) || menu.page.is_some() {
        // (Lists come from the disk: not every frame.)
        if menu.drawn.is_none() != menu.page.is_none() || (now * 6.0) as u32 != ((now - time.delta_secs()) * 6.0) as u32 || !ui.p0().is_empty() || menu.screen == Screen::None || menu.typing.is_some() || menu.page.is_none() {
            menu.page = menu.build(session, &settings, sound);
        }
    }
}

impl Menu {
    /// What was typed is meant.
    fn commit(&mut self, session: &mut Session, sound: &mut Sound, settings: &mut Settings) {
        match self.typing.take() {
            Some(Field::Name) => {
                settings.name = save::tidy(&self.text);
                session.dress(&settings.name, settings.style);
                settings.save();
            }
            Some(Field::Studio) if !self.text.trim().is_empty() => {
                session.act(Op::Name(self.text.trim().to_ascii_uppercase()), sound);
            }
            Some(Field::Code) => settings.last_code = self.text.trim().to_string(),
            _ => {}
        }
    }

    fn act(&mut self, act: Act, session: &mut Session, sound: &mut Sound, settings: &mut Settings, me: &mut Me, exit: &mut EventWriter<AppExit>) {
        let asked = self.sure.take();
        match act {
            Act::Close => self.close(),
            Act::Wipe => self.text.clear(),
            Act::Go(tab) => {
                self.tab = Some(tab);
                self.typing = None;
                if tab == Tab::Takes {
                    self.takes = save::takes();
                }
            }
            Act::Shelf(s) => {
                self.shelf = s;
                self.text.clear();
            }
            Act::Take(key) => {
                self.recent.retain(|k| *k != key);
                self.recent.insert(0, key);
                self.recent.truncate(6);
                self.close();
                if !session.may(2) {
                    session.notes.push("THE HOST ALLOWS PLAYING HERE, NOT BUILDING".into());
                    return;
                }
                me.let_go(session, sound);
                me.seat = None;
                me.carry_new(key);
                if find(key).is_some_and(|i| matches!(i.what, What::Module(_))) && !session.studio.things.values().any(|t| find(&t.key).is_some_and(|i| matches!(i.what, What::Rack { .. }))) {
                    session.notes.push("MODULES NEED A RACK. TAKE ONE FROM THE FIRST SHELF".into());
                }
            }
            Act::Type(f) => {
                self.typing = Some(f);
                self.text = match f { Field::Name => settings.name.clone(), Field::Studio => session.studio.name.clone(), _ => String::new() };
            }
            Act::New(n) => {
                self.keep(session, sound, true);
                if let Some(s) = starts::ALL.get(n) {
                    self.move_in(None, (s.1)(), session, sound, settings);
                    self.keep(session, sound, false);
                }
                self.close();
            }
            Act::Open(slug) => {
                self.keep(session, sound, true);
                match save::open(&slug) {
                    Some(s) => {
                        self.move_in(Some(slug), s, session, sound, settings);
                        self.close();
                    }
                    None => session.notes.push("THAT ONE WILL NOT OPEN".into()),
                }
            }
            Act::Bin(slug) => {
                if asked.as_ref() == Some(&slug) { save::bin(&slug) } else { self.sure = Some(slug) }
            }
            Act::Copy => {
                let mut s = session.studio.clone();
                s.apply(&Op::Name(format!("{} COPY", s.name.chars().take(19).collect::<String>())));
                let slug = save::new_slug(&s.name);
                let reels = s.things.keys().filter_map(|id| Some((*id, sound.reel(*id)?))).collect();
                save::store(&slug, &s);
                save::store_tapes(&slug, reels);
                session.notes.push("IT IS WITH YOUR STUDIOS NOW".into());
            }
            Act::Host => {
                session.host(&settings.code, false);
                if let Some(code) = &session.code {
                    settings.code.clone_from(code);
                    settings.save();
                }
            }
            Act::Shut => session.shut("THE HOST CLOSED THE STUDIO"),
            Act::CopyCode => copied(session.code.clone(), session),
            Act::CopyInvite => copied(session.invite.clone(), session),
            Act::CopyReply => copied(session.reply.clone(), session),
            Act::PasteReply => {
                let ok = clipboard::paste().is_some_and(|t| session.accept_reply(&t));
                session.notes.push(if ok { "THANKS, THEY CAN COME IN NOW" } else { "THAT IS NOT A REPLY" }.into());
            }
            Act::PasteJoin => match clipboard::paste() {
                Some(t) => self.go(t, session, sound, settings),
                None => session.notes.push("NOTHING TO PASTE".into()),
            },
            Act::Join(t) => self.go(t, session, sound, settings),
            Act::Kick(who) => session.kick(who),
            Act::Visit(who) => {
                if let Some((_, p)) = session.poses.iter().find(|p| p.0 == who) {
                    let to = Vec3::from(p.at) + Quat::from_rotation_y(-p.yaw) * Vec3::new(0.55, 0.0, -0.9);
                    let [w, _, d] = session.studio.room.size;
                    me.seat = None;
                    me.at = Vec3::new(to.x.clamp(-w * 0.5 + 0.3, w * 0.5 - 0.3), 0.0, to.z.clamp(-d * 0.5 + 0.3, d * 0.5 - 0.3));
                    me.yaw = p.yaw + std::f32::consts::PI;
                    self.close();
                }
            }
            Act::Pick(what, n) => self.pick(what, n, session, sound, settings),
            Act::Flip(n) => {
                let v = match n { 0 => &mut settings.fullscreen, 1 => &mut settings.upside_down, 2 => &mut settings.keep_takes, _ => &mut settings.hints };
                *v = !*v;
                settings.save();
            }
            Act::Record => {
                let master = session.studio.things.iter().find(|(_, t)| t.key == "master").map(|(id, t)| (*id, t.clone()));
                let rec = |t: &crate::studio::Thing| find(&t.key)?.module().and_then(|m| crate::reach::counts()[m].params.iter().position(|p| p.name == "REC"));
                match master.and_then(|(id, t)| Some((id, rec(&t)?, t))) {
                    Some((id, n, t)) => {
                        let on = t.params[n] < 0.5;
                        session.act(Op::Param { id, index: n as u16, value: on as u8 as f32 }, sound);
                        session.notes.push(if on { "RECORDING WHAT GOES THROUGH THE MASTER" } else { "THE TAKE IS WITH YOUR RECORDINGS" }.into());
                    }
                    None => session.notes.push("RECORDING NEEDS A MASTER MACHINE: B, THEN MASTER".into()),
                }
                self.takes = save::takes();
            }
            Act::Listen(path) => {
                sound.hush();
                self.listening = None;
                if let Some(s) = save::hear_take(&path, sound.sr) {
                    sound.play_take(s);
                    self.listening = Some(path);
                }
            }
            Act::Hush => {
                sound.hush();
                self.listening = None;
            }
            Act::Quit => {
                self.keep(session, sound, true);
                session.shut("THE HOST WENT HOME");
                settings.save();
                exit.write(AppExit::Success);
            }
        }
    }

    fn go(&mut self, target: String, session: &mut Session, sound: &mut Sound, settings: &mut Settings) {
        let target = target.trim().to_string();
        if target.is_empty() {
            return;
        }
        self.keep(session, sound, false);
        self.typing = None;
        if target.len() < 24 {
            settings.last_code.clone_from(&target);
            settings.save();
        }
        session.join(&target);
    }

    fn pick(&mut self, what: Pick, n: u8, session: &mut Session, sound: &mut Sound, settings: &mut Settings) {
        let mut room = session.studio.room.clone();
        let mut style: Style = settings.style;
        match what {
            Pick::Wall => room.wall = n,
            Pick::WallColor => room.wall_color = n,
            Pick::Floor => room.floor = n,
            Pick::Window(w) => room.windows[w as usize % 4] = n,
            Pick::Outside => room.outside = n,
            Pick::Strip => room.strip = n,
            Pick::Body => style.body = n,
            Pick::Light => style.light = n,
            Pick::Hat => style.hat = n,
            Pick::Quality => settings.quality = n,
            Pick::Buffer => settings.buffer = n,
            Pick::Rights => session.allow(n),
        }
        if room != session.studio.room {
            session.act_kept(vec![Op::Room(room)], sound);
        }
        if style != settings.style {
            settings.style = style.fixed();
            session.dress(&settings.name, settings.style);
        }
        settings.save();
    }
}

fn copied(text: Option<String>, session: &mut Session) {
    let ok = text.is_some_and(|t| clipboard::copy(&t));
    session.notes.push(if ok { "COPIED" } else { "NOT YET: ONE MOMENT" }.into());
}

/// The window was closed: everything is kept.
pub fn goodbye(mut closed: EventReader<bevy::window::WindowCloseRequested>, mut menu: ResMut<Menu>, mut session: ResMut<Session>, sound: Res<Sound>) {
    if closed.read().next().is_some() {
        menu.keep(&session, &sound, true);
        session.shut("THE HOST WENT HOME");
    }
}
