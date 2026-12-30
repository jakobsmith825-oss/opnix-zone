//! Where scripts are written: colors, what fits while typing, what a word means when one points
//! at it, what is wrong before it runs, and finding one's way in many scripts. What is done to the
//! words themselves is in [`super::text`]; what a game that stands still shows is in
//! [`super::debug`].

use super::parts::{self, Tip};
use super::{Desk, Space, debug::{STOP, TELL}, help, icons::{self, Icon}, text::{self, Mark, Piece, Sort, Unknown}, theme::{self, Press}};
use bevy_egui::egui::{self, Align2, Color32, Event, Key as K, Modifiers as M, Rect, RichText, Shape, Stroke, TextBuffer, pos2, text::{CCursor, CCursorRange, LayoutJob, TextFormat}, text_edit::TextEditState, vec2};
use oz_lathe::{
    book::{self, What},
    doc::Shelf,
    edit::Edit,
    script::{Facts, Said, check, facts, globals},
};
use std::{collections::BTreeSet, ops::Range, sync::Arc};
use text::{KEYWORDS, byte, letter, line_of, start_of, word_at, word_before};
use theme::{BAD, DIM, GO, HOT, INK, SOFT};

/// How large letters are at first, how high a line is against that, and how small and large they
/// can be made, in points.
const SIZE: f32 = 14.0;
const HIGH: f32 = 19.0 / 14.0;
const SMALL: f32 = 9.0;
const LARGE: f32 = 28.0;
/// The room for the numbers of lines and for stops, in points.
const GUTTER: f32 = 58.0;
/// The most tabs.
const MOST_TABS: usize = 12;
/// What could be meant otherwise, but is not wrong for sure.
const DOUBT: Color32 = Color32::from_rgb(255, 206, 92);

/// The editor's state.
pub struct Code {
    /// The scripts that are open.
    pub tabs: Vec<String>,
    /// Scripts that were open, the last one last.
    closed: Vec<String>,
    /// What is known of the one in front.
    read: Option<Read>,
    /// A line to go to with the cursor, and one only to be seen.
    line: Option<usize>,
    see: Option<usize>,
    /// What fits, and which is lit.
    offers: Vec<Offer>,
    at: usize,
    /// It was sent away until something else is typed.
    away: bool,
    find: Find,
    seek: Option<Seek>,
    /// How large letters are.
    size: f32,
    /// Where one was before, and where one went back from.
    back: Vec<(String, usize)>,
    ahead: Vec<(String, usize)>,
    /// Asked for in a menu: done with the next picture.
    todo: Option<Deed>,
    /// Names known in this project; kept for as long as it stays the same.
    known: Option<(u64, Arc<BTreeSet<String>>)>,
    /// The word under the pointer, and for how long.
    over: Option<(Range<usize>, f32)>,
    /// Where the right button was pressed.
    asked: usize,
    /// The line of the cursor.
    asked_line: usize,
    /// Something was typed just now, and how long the text was and where the cursor stood before.
    typed: bool,
    last: (usize, usize),
    /// The cursor has been moved: it has to be in sight.
    follow: bool,
    /// The place the stop box belongs to.
    stop_at: egui::Pos2,
}

impl Default for Code {
    fn default() -> Self {
        Self {
            closed: Vec::new(), tabs: Vec::new(), read: None, line: None, see: None, offers: Vec::new(), at: 0, away: false, find: Find::default(), seek: None, size: SIZE, back: Vec::new(), ahead: Vec::new(), todo: None, known: None, over: None, asked: 0, asked_line: 1, follow: false, typed: false, last: (0, 0),
            stop_at: egui::Pos2::ZERO,
        }
    }
}

impl Code {
    /// Shows a line, counted from 1, and puts the cursor there.
    pub fn go(&mut self, line: usize) {
        self.line = Some(line);
    }
    /// Makes letters larger or smaller.
    pub fn zoom(&mut self, by: f32) {
        self.size = (self.size * by).clamp(SMALL, LARGE);
    }
    /// Shows a line and leaves the cursor where it is.
    pub fn show_line(&mut self, line: usize) {
        self.see = Some(line);
    }
}

/// A script that has been looked through.
struct Read {
    name: String,
    text: String,
    all: Vec<Piece>,
    facts: Facts,
    wrong: Option<Said>,
    unknown: Vec<Unknown>,
}

#[derive(Clone, PartialEq)]
struct Offer {
    word: String,
    line: String,
    about: String,
}

/// Looking for words, and putting others there.
#[derive(Default)]
struct Find {
    open: bool,
    words: String,
    with: String,
    /// Large and small letters are not the same.
    exact: bool,
    /// In all scripts.
    all: bool,
    focus: bool,
    now: usize,
}

/// The box one goes anywhere with.
#[derive(Default)]
struct Seek {
    words: String,
    at: usize,
}

/// What can be done to a script by key and by menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deed {
    In,
    Out,
    Remark,
    Up,
    Down,
    Double,
    Strike,
    Find,
    Swap,
    FindAll,
    Next,
    Last,
    Seek,
    Made,
    Back,
    Ahead,
    Stop,
    StopIf,
    Help,
    Bigger,
    Smaller,
    Usual,
    Tab,
    TabBack,
    Shut,
    Again,
    Line,
    NextStop,
    LastStop,
    NoStops,
    Large,
    Small,
    Title,
    Trim,
}

/// All of them: what they are called, their keys, and those as words. With SHIFT comes before
/// without, or it would never be seen.
const DEEDS: &[(Deed, &str, M, K, &str)] = &[
    (Deed::Seek, "Go to a function", M::COMMAND.plus(M::ALT), K::F, "Ctrl+Alt+F"),
    (Deed::Seek, "", M::COMMAND, K::P, ""),
    (Deed::Line, "Go to a line", M::COMMAND, K::L, "Ctrl+L"),
    (Deed::Made, "Go to where it is made", M::NONE, K::F12, "F12"),
    (Deed::Back, "Back to where I was", M::ALT, K::ArrowLeft, "Alt+Left"),
    (Deed::Ahead, "Ahead again", M::ALT, K::ArrowRight, "Alt+Right"),
    (Deed::FindAll, "Find in all scripts", M::COMMAND.plus(M::SHIFT), K::F, "Ctrl+Shift+F"),
    (Deed::Find, "Find", M::COMMAND, K::F, "Ctrl+F"),
    (Deed::FindAll, "", M::COMMAND.plus(M::SHIFT), K::R, ""),
    (Deed::Swap, "Find and change", M::COMMAND, K::R, "Ctrl+R"),
    (Deed::Swap, "", M::COMMAND, K::H, ""),
    (Deed::Last, "Find the one before", M::SHIFT, K::F3, "Shift+F3"),
    (Deed::Next, "Find the next", M::NONE, K::F3, "F3"),
    (Deed::Remark, "Remark, or not", M::COMMAND, K::K, "Ctrl+K"),
    (Deed::Remark, "", M::COMMAND, K::Slash, ""),
    (Deed::Out, "Further out", M::SHIFT, K::Tab, "Shift+Tab"),
    (Deed::In, "Further in", M::NONE, K::Tab, "Tab"),
    (Deed::Double, "Line once more", M::COMMAND.plus(M::ALT), K::ArrowDown, "Ctrl+Alt+Down"),
    (Deed::Double, "", M::COMMAND.plus(M::SHIFT), K::D, ""),
    (Deed::Double, "", M::COMMAND, K::D, ""),
    (Deed::Up, "Line up", M::ALT, K::ArrowUp, "Alt+Up"),
    (Deed::Down, "Line down", M::ALT, K::ArrowDown, "Alt+Down"),
    (Deed::Strike, "Line away", M::COMMAND.plus(M::SHIFT), K::K, "Ctrl+Shift+K"),
    (Deed::Trim, "Take spaces from the ends", M::COMMAND.plus(M::ALT), K::T, "Ctrl+Alt+T"),
    (Deed::Large, "LARGE letters", M::SHIFT, K::F4, "Shift+F4"),
    (Deed::Small, "small letters", M::SHIFT, K::F5, "Shift+F5"),
    (Deed::Title, "First letters large", M::SHIFT, K::F6, "Shift+F6"),
    (Deed::NoStops, "Take all stops away", M::COMMAND.plus(M::SHIFT), K::F9, "Ctrl+Shift+F9"),
    (Deed::StopIf, "Stop here only if...", M::SHIFT, K::F9, "Shift+F9"),
    (Deed::Stop, "Stop here", M::NONE, K::F9, "F9"),
    (Deed::NextStop, "Next stop", M::COMMAND, K::Period, "Ctrl+."),
    (Deed::LastStop, "Stop before", M::COMMAND, K::Comma, "Ctrl+,"),
    (Deed::Help, "What is this?", M::ALT, K::F1, "Alt+F1"),
    (Deed::Help, "", M::NONE, K::F1, ""),
    (Deed::Bigger, "Bigger letters", M::COMMAND, K::Plus, "Ctrl++"),
    (Deed::Bigger, "", M::COMMAND, K::Equals, ""),
    (Deed::Smaller, "Smaller letters", M::COMMAND, K::Minus, "Ctrl+-"),
    (Deed::Usual, "Letters as usual", M::COMMAND, K::Num0, "Ctrl+0"),
    (Deed::TabBack, "Script before", M::COMMAND.plus(M::SHIFT), K::Tab, "Ctrl+Shift+Tab"),
    (Deed::TabBack, "", M::COMMAND.plus(M::SHIFT), K::Comma, ""),
    (Deed::Tab, "Next script", M::COMMAND, K::Tab, "Ctrl+Tab"),
    (Deed::Tab, "", M::COMMAND.plus(M::SHIFT), K::Period, ""),
    (Deed::Shut, "Close the script", M::COMMAND, K::W, "Ctrl+W"),
    (Deed::Again, "Open the script closed last", M::COMMAND.plus(M::SHIFT), K::T, "Ctrl+Shift+T"),
];

/// Whether scripts have this key for themselves.
pub fn has(key: (M, K)) -> bool {
    let same = |m: M| (m.command || m.ctrl, m.shift, m.alt) == (key.0.command, key.0.shift, key.0.alt);
    DEEDS.iter().any(|d| d.3 == key.1 && same(d.2))
}
/// The keys of scripts and what they do, for the sheet of all keys.
pub fn told() -> impl Iterator<Item = (String, String)> {
    DEEDS.iter().filter(|d| !d.1.is_empty()).map(|d| (d.4.to_string(), d.1.to_string()))
}

/// The menu, in its order; None is a line between.
const MENU: &[Option<Deed>] = &[
    Some(Deed::Find), Some(Deed::Swap), Some(Deed::FindAll), Some(Deed::Next), None,
    Some(Deed::Seek), Some(Deed::Line), Some(Deed::Made), Some(Deed::Back), Some(Deed::Help), None,
    Some(Deed::Remark), Some(Deed::In), Some(Deed::Out), Some(Deed::Up), Some(Deed::Down), Some(Deed::Double), Some(Deed::Strike), Some(Deed::Trim), None,
    Some(Deed::Stop), Some(Deed::StopIf), Some(Deed::NoStops), None,
    Some(Deed::Bigger), Some(Deed::Smaller),
];

fn color_of(sort: Sort) -> Color32 {
    match sort {
        Sort::Note => Color32::from_rgb(118, 134, 120),
        Sort::About => Color32::from_rgb(140, 190, 150),
        Sort::Text => Color32::from_rgb(170, 220, 120),
        Sort::Number => Color32::from_rgb(255, 200, 110),
        Sort::Word => Color32::from_rgb(255, 122, 140),
        Sort::Own => HOT,
        Sort::Call => Color32::from_rgb(110, 196, 255),
        Sort::Name => INK,
        Sort::Sign => Color32::from_rgb(168, 178, 196),
    }
}

fn colored(text: &str, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let format = |color| TextFormat { font_id: theme::code(size), color, line_height: Some(high(size)), ..Default::default() };
    for (r, sort) in text::pieces(text) {
        job.append(&text[r], 0.0, format(color_of(sort)));
    }
    if text.is_empty() {
        job.append("", 0.0, format(INK));
    }
    job.wrap.max_width = f32::INFINITY;
    job
}
/// How high a line is with letters of that size.
fn high(size: f32) -> f32 {
    (size * HIGH).round()
}
/// How high it becomes on a screen with so many dots a point: rows end at whole dots, and what is
/// drawn beside them must end there too, or it is a line off after a page.
fn high_on(size: f32, dots: f32) -> f32 {
    (high(size) * dots).round() / dots
}

/// What a function is given, one by one, from the line that says it: `hop(high: number, by: Node)`.
fn arguments(line: &str) -> Option<(&str, Vec<&str>, &str)> {
    let from = line.find('(')?;
    let (mut deep, mut out, mut at) = (0, Vec::new(), from + 1);
    for (i, c) in line.char_indices().skip_while(|c| c.0 <= from) {
        match c {
            '(' | '{' | '[' | '<' => deep += 1,
            ')' if deep == 0 => {
                if i > at {
                    out.push(line[at..i].trim());
                }
                return Some((&line[..from], out, &line[i + 1..]));
            }
            // (`->` closes nothing.)
            '>' if line[..i].ends_with('-') => {}
            ')' | '}' | ']' | '>' => deep -= 1,
            ',' if deep == 0 => {
                out.push(line[at..i].trim());
                at = i + 1;
            }
            _ => {}
        }
    }
    None
}

/// Where one can go: how it is called, what it is, the script and the line.
fn places(all: &[(&String, Facts)], words: &str) -> Vec<(String, String, String, usize)> {
    const MOST: usize = 40;
    let low = words.trim().to_lowercase();
    let mut out = Vec::new();
    for (script, facts) in all {
        out.push((script.to_string(), "script".to_string(), script.to_string(), 1));
        out.extend(facts.functions.iter().chain(&facts.helpers).map(|(f, args, _, line)| (format!("{f}({args})"), format!("{script}:{line}"), script.to_string(), *line)));
    }
    let worth = |name: &str, home: &str| {
        let n = name.to_lowercase();
        if n.starts_with(&low) { Some(0) } else if n.contains(&low) { Some(1) } else if format!("{home} {n}").contains(&low) { Some(2) } else {
            // The letters in this order somewhere: `sthu` is `start_hurt`.
            let mut left = low.chars().peekable();
            n.chars().for_each(|c| { left.next_if_eq(&c); });
            left.peek().is_none().then_some(3)
        }
    };
    let mut out: Vec<_> = out.into_iter().filter_map(|p| Some((worth(&p.0, &p.2)?, p))).collect();
    out.sort_by_key(|a| (a.0, a.1.1 != "script"));
    out.into_iter().map(|p| p.1).take(MOST).collect()
}

impl Desk {
    /// Everything that could stand here.
    fn offers(&self, words_of: &str, word: &str) -> Vec<Offer> {
        let mut out: Vec<Offer> = Vec::new();
        let mut put = |word: &str, line: &str, about: &str| {
            if !out.iter().any(|o| o.word == word) {
                out.push(Offer { word: word.into(), line: line.into(), about: about.into() });
            }
        };
        let (home, start) = match word.rfind(['.', ':']) { Some(i) => (Some(&word[..i]), &word[i + 1..]), None => (None, word) };
        let low = start.to_lowercase();
        let fits = |n: &str| n.to_lowercase().starts_with(&low) && n != start;
        let all = book::entries();
        match home {
            Some(h) if book::libraries().contains(&h) => {
                for e in all.iter().filter(|e| e.home == h && matches!(e.what, What::Function | What::Luau) && fits(&e.name)) {
                    put(&e.name, &e.line, &e.about);
                }
            }
            Some(h) => {
                let method = word.contains(':');
                // Whose are we asking? `self` is known, `player` says it, the rest may be any node.
                let last = h.rsplit(['.', ':']).next().unwrap_or(h);
                let kinds: Vec<&str> = if last == "self" { self.runners(self.opened(Shelf::Scripts).as_deref().unwrap_or("")) } else { Vec::new() };
                let player = last.to_lowercase().contains("player") || last == "p";
                let mine = |home: &str| if player { home == "Player" } else { home == "Node" || home == "vector" || if kinds.is_empty() { home != "Player" } else { kinds.contains(&home) } };
                // (What is its own comes before what everybody has.)
                let mut found: Vec<_> = all.iter().filter(|e| fits(&e.name) && mine(&e.home) && if method { e.what == What::Function && e.line.contains(':') && !book::libraries().contains(&e.home.as_str()) } else { matches!(e.what, What::Property | What::Field) }).collect();
                found.sort_by_key(|e| (!kinds.contains(&e.home.as_str()), e.home == "vector"));
                if !method && !player {
                    for f in self.project.scripts.values().flat_map(|s| facts(s).exports).filter(|f| fits(&f.name)) {
                        put(&f.name, &format!("{}: {}", f.name, f.sort.word()), &f.about);
                    }
                }
                for e in found {
                    put(&e.name, &e.line, &e.about);
                }
                if method {
                    for f in self.project.scripts.values().flat_map(|s| facts(s).functions).filter(|f| fits(&f.0)) {
                        put(&f.0, &format!("{}:{}({})", last, f.0, f.1), &f.2);
                    }
                }
            }
            None if !start.is_empty() => {
                for w in KEYWORDS.iter().filter(|w| fits(w)) {
                    put(w, w, "");
                }
                for l in book::libraries().into_iter().filter(|l| fits(l)) {
                    put(l, &format!("{l}."), "");
                }
                for e in all.iter().filter(|e| e.home.is_empty() && matches!(e.what, What::Function | What::Luau) && fits(&e.name)) {
                    put(&e.name, &e.line, &e.about);
                }
                // Words of this script.
                let mut words: Vec<&str> = words_of.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.len() > 2 && fits(w) && !w.starts_with(|c: char| c.is_ascii_digit())).collect();
                words.sort();
                words.dedup();
                for w in words {
                    put(w, w, "");
                }
            }
            None => {}
        }
        out.truncate(60);
        out
    }
    /// The hooks and signals a script could have a function for.
    fn hooks(&self, script: &str, start: &str) -> Vec<Offer> {
        let kinds = self.runners(script);
        book::entries().iter().filter(|e| e.what == What::Hook || e.what == What::Signal && kinds.contains(&e.home.as_str())).filter(|e| e.name.starts_with(start) && e.name != start).map(|e| Offer { word: e.line.trim_start_matches("function ").to_string(), line: e.line.clone(), about: e.about.clone() }).collect()
    }
    /// The kinds of node that run this script.
    fn runners(&self, script: &str) -> Vec<&'static str> {
        let mut out: Vec<&str> = self.project.scenes.values().flat_map(|s| &s.nodes).filter(|n| n.script == script).map(|n| n.kind.facts().name).collect();
        out.sort();
        out.dedup();
        out
    }

    /// Opens a script at a line, and remembers where one was.
    pub(super) fn go_to(&mut self, script: &str, line: usize) {
        if let Some(here) = self.here() {
            self.code.back.push(here);
            self.code.ahead.clear();
        }
        self.show(Shelf::Scripts, script);
        self.code.go(line);
    }
    /// The script in front, and the line of its cursor.
    fn here(&self) -> Option<(String, usize)> {
        let r = self.code.read.as_ref()?;
        Some((r.name.clone(), self.code.asked_line.max(1)))
    }

    /// Names everybody knows in this project: the engine's, and what nodes are given by others.
    fn known(&mut self) -> Arc<BTreeSet<String>> {
        let mark = self.edition;
        if let Some((m, known)) = &self.code.known && *m == mark {
            return known.clone();
        }
        let mut all = globals().clone();
        all.extend(self.project.scripts.values().flat_map(|s| text::given(s)));
        all.extend(self.project.scenes.values().flat_map(|s| &s.nodes).flat_map(|n| n.vars.keys().cloned()));
        let all = Arc::new(all);
        self.code.known = Some((mark, all.clone()));
        all
    }

    /// Looks a script through, if it has changed.
    fn read(&mut self, name: &str, words: &str) {
        if self.code.read.as_ref().is_some_and(|r| r.name == name && r.text == words) {
            return;
        }
        let known = self.known();
        let all = text::pieces(words);
        let wrong = check(name, words);
        let unknown = if wrong.is_some() { Vec::new() } else { text::unknown(words, &all, &known) };
        self.code.read = Some(Read { name: name.into(), text: words.into(), facts: facts(words), all, wrong, unknown });
    }

    /// What a name is: its line, and what is said about it.
    fn about(&self, word: &str) -> Option<(String, String)> {
        let last = word.rsplit(['.', ':']).next().unwrap_or(word);
        let r = self.code.read.as_ref()?;
        let of = |f: &Facts, script: &str| {
            let own = |line: String, about: &str| (line, if script == r.name { about.to_string() } else { format!("{about}\nIn {script}.").trim().to_string() });
            f.functions.iter().chain(&f.helpers).find(|f| f.0 == last).map(|(n, args, about, _)| own(format!("{n}({args})"), about)).or_else(|| f.exports.iter().find(|e| e.name == last).map(|e| own(format!("{}: {}", e.name, e.sort.word()), &e.about)))
        };
        let dotted = word.len() > last.len();
        let library = || (!dotted && book::libraries().contains(&word)).then(|| {
            let all: Vec<&str> = book::entries().iter().filter(|e| e.home == word).map(|e| e.name.as_str()).collect();
            (word.to_string(), format!("Has {}.", all.join(", ")))
        });
        let engine = || book::find(word).into_iter().find(|e| broad(e, word)).map(|e| (e.line.clone(), e.about.clone())).or_else(library);
        let own = || of(&r.facts, &r.name);
        let others = || self.project.scripts.iter().filter(|s| *s.0 != r.name && s.1.contains(last)).find_map(|(n, s)| of(&facts(s), n));
        if dotted { engine().or_else(own).or_else(others) } else { own().or_else(engine) }
    }

    /// Goes to where a name is made: here, or in another script if it belongs to somebody.
    fn go_made(&mut self, word: &str) {
        let last = word.rsplit(['.', ':']).next().unwrap_or(word).to_string();
        let Some(r) = &self.code.read else { return };
        let (name, words) = (r.name.clone(), r.text.clone());
        let is_function = |s: &str| s.lines().position(|l| l.trim_start().strip_prefix("function ").is_some_and(|l| l.split('(').next().is_some_and(|n| n.trim() == last))).map(|l| l + 1);
        let other = || self.project.scripts.iter().filter(|s| *s.0 != name).find_map(|(n, s)| Some((n.clone(), is_function(s)?)));
        let found = if last.is_empty() || KEYWORDS.contains(&last.as_str()) {
            None
        } else if word.contains(':') && !word.starts_with("self:") {
            other().or_else(|| is_function(&words).map(|l| (name.clone(), l)))
        } else {
            text::made_at(&words, &last).filter(|_| self.project.scripts.contains_key(&name)).map(|l| (name.clone(), l)).or_else(other)
        };
        // A script or a scene in quotes can be opened too.
        match found {
            _ if !book::find(word).is_empty() && !words.contains(&format!("function {last}")) => {
                self.help.open(word);
                self.space = Space::Help;
            }
            Some((script, line)) => self.go_to(&script, line),
            None => self.say("That is made nowhere", true),
        }
    }

    pub(super) fn code_space(&mut self, ui: &mut egui::Ui) {
        let Some(name) = self.opened(Shelf::Scripts) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, super::icons::Icon::Shelf(Shelf::Scripts), "No script is open"));
            return;
        };
        self.code.tabs.retain(|t| self.project.scripts.contains_key(t));
        if !self.code.tabs.contains(&name) {
            self.code.tabs.push(name.clone());
            if self.code.tabs.len() > MOST_TABS {
                self.code.tabs.remove(0);
            }
        }
        let was = self.project.scripts.get(&name).cloned().unwrap_or_default();
        let mut text = was.clone();
        let id = egui::Id::new(("code", &name));
        self.read(&name, &text);
        self.tabs(ui, &name);
        self.code_bar(ui, &name);
        if self.code.find.open {
            self.find_bar(ui, id, &name, &mut text);
        }
        if self.session.is_some() {
            /// How wide the game and what is in it are beside the script, at first and at most.
            const BESIDE: (f32, f32) = (372.0, 900.0);
            egui::Panel::right("debugger").default_size(BESIDE.0).size_range(260.0..=BESIDE.1).frame(egui::Frame::NONE).show(ui, |ui| self.debug_panel(ui));
        }
        self.meaning(ui);
        if self.code.find.open && self.code.find.all {
            self.everywhere(ui);
        }
        self.keys(ui, id, &name, &mut text);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::WELL)).show(ui, |ui| self.sheet_of_code(ui, id, &name, &mut text));
        self.seeker(ui.ctx());
        let at = self.code.stop_at;
        self.stop_box(ui.ctx(), at);
        if text != was {
            self.carry_stops(&name, &was, &text);
            self.edit(vec![Edit::Thing { shelf: Shelf::Scripts, name, text: Some(text) }]);
        }
    }

    // ---- Around the text ----

    fn tabs(&mut self, ui: &mut egui::Ui, name: &str) {
        const TALL: f32 = 25.0;
        egui::Panel::top("tabs").exact_size(TALL).frame(egui::Frame::new().fill(theme::BASE)).show(ui, |ui| {
            egui::ScrollArea::horizontal().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    let halted = self.halt().and_then(|h| h.frames.first().map(|f| f.script.clone()));
                    for t in self.code.tabs.clone() {
                        let on = t == name;
                        let words = ui.painter().layout_no_wrap(t.clone(), theme::code(12.0), Color32::PLACEHOLDER);
                        let (rect, r) = ui.allocate_exact_size(vec2(words.size().x + 40.0, TALL), egui::Sense::click());
                        let r = r.tip("Middle click closes it. Ctrl+Tab goes to the next.");
                        if on || r.hovered() {
                            ui.painter().rect_filled(rect, 0.0, if on { theme::WELL } else { theme::PANEL });
                        }
                        if on {
                            ui.painter().hline(rect.x_range(), rect.top() + 1.0, Stroke::new(2.0, HOT));
                        }
                        ui.painter().galley(pos2(rect.left() + 13.0, rect.center().y - words.size().y * 0.5), words, if on { INK } else { DIM });
                        if halted.as_ref() == Some(&t) {
                            ui.painter().circle_filled(pos2(rect.left() + 7.0, rect.center().y), 2.5, HOT);
                        }
                        let cross = Rect::from_center_size(pos2(rect.right() - 12.0, rect.center().y), vec2(16.0, 16.0));
                        let over = r.hover_pos().is_some_and(|p| cross.contains(p));
                        if on || r.hovered() {
                            if over {
                                ui.painter().rect_filled(cross, 4.0, theme::OVER);
                            }
                            icons::draw(ui.painter(), Icon::Cross, cross.center(), 8.0, if over { INK } else { DIM });
                        }
                        if r.middle_clicked() || r.clicked() && over {
                            self.close_tab(&t);
                        } else if r.clicked() {
                            self.show(Shelf::Scripts, &t);
                        }
                    }
                });
            });
        });
    }
    fn close_tab(&mut self, name: &str) {
        let Some(i) = self.code.tabs.iter().position(|t| t == name) else { return };
        // (The last one stays: something has to be open.)
        if self.code.tabs.len() > 1 {
            let gone = self.code.tabs.remove(i);
            self.code.closed.push(gone);
            if self.opened(Shelf::Scripts).as_deref() == Some(name) {
                let next = self.code.tabs[i.min(self.code.tabs.len() - 1)].clone();
                self.show(Shelf::Scripts, &next);
            }
        }
    }

    fn code_bar(&mut self, ui: &mut egui::Ui, name: &str) {
        egui::Panel::top("codebar").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut functions = self.code.read.as_ref().map(|r| [r.facts.functions.clone(), r.facts.helpers.clone()].concat()).unwrap_or_default();
                functions.sort_by_key(|f| f.3);
                theme::menu(ui, Icon::Shelf(Shelf::Scripts), "Functions", |ui| {
                    if functions.is_empty() {
                        ui.label(theme::dim("There is none yet."));
                    }
                    for (f, args, about, line) in &functions {
                        if parts::act(ui, format!("{f}({args})")).tip(about).clicked() {
                            self.go_to(name, *line);
                        }
                    }
                });
                theme::menu(ui, Icon::Down, "Edit", |ui| {
                    ui.set_min_width(260.0);
                    for place in MENU {
                        let Some((deed, words, _, _, keys)) = place.and_then(|p| DEEDS.iter().find(|d| d.0 == p)) else {
                            parts::rule(ui);
                            continue;
                        };
                        if parts::act_key(ui, words, keys).clicked() {
                            self.code.todo = Some(*deed);
                            ui.close();
                        }
                    }
                });
                let many = self.bug.stops.values().map(Vec::len).sum::<usize>();
                theme::menu(ui, Icon::Halt, &if many > 0 { format!("Stops ({many})") } else { "Stops".into() }, |ui| self.stops_menu(ui));
                if theme::press(ui, Icon::Find, "Find", if self.code.find.open { Press::On } else { Press::Plain }).tip("In this script (Ctrl+F) or in all of them (Ctrl+Shift+F)").clicked() {
                    self.code.find.open = !self.code.find.open;
                    self.code.find.focus = self.code.find.open;
                }
                if theme::press(ui, Icon::Right, "Go to", Press::Plain).tip("Any script and any function by its name, or a line (Ctrl+P)").clicked() {
                    self.code.seek = Some(Seek::default());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let users = self.runners(name);
                    let words = if users.is_empty() { "No node runs it yet".into() } else { format!("Runs on: {}", users.join(", ")) };
                    ui.add(egui::Label::new(theme::dim(words)).truncate());
                });
            });
        });
    }

    /// What the word at the cursor means, and what is wrong.
    fn meaning(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("meaning").resizable(false).exact_size(66.0).frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(8, 5))).show(ui, |ui| {
            egui::ScrollArea::vertical().min_scrolled_height(0.0).auto_shrink(false).show(ui, |ui| {
                let mut go = None;
                let Some(r) = &self.code.read else { return };
                if let Some(w) = &r.wrong {
                    let at = w.place.as_ref().map_or(String::new(), |p| format!("Line {}: ", p.1));
                    if parts::link(ui, format!("{at}{}", w.text), BAD, theme::code(12.0)).clicked() {
                        go = w.place.as_ref().map(|p| p.1 as usize);
                    }
                }
                let word: Option<String> = ui.data(|d| d.get_temp("word".into()));
                let w = word.as_deref().filter(|w| !w.is_empty());
                let made = w.and_then(|w| text::made_at(&r.text, w));
                if let Some(e) = w.filter(|_| made.is_none()).and_then(|w| book::find(w).into_iter().find(|e| broad(e, w))) {
                    help::entry(ui, e);
                } else if let Some((line, about)) = w.and_then(|w| self.about(w)) {
                    ui.label(RichText::new(line).font(theme::code(12.5)).color(HOT));
                    ui.label(about);
                } else if let (Some(w), Some(l)) = (w, made) {
                    ui.label(RichText::new(w).font(theme::code(12.5)).color(HOT));
                    if parts::link(ui, format!("Made in line {l}"), DIM, egui::FontId::proportional(12.5)).clicked() {
                        go = Some(l);
                    }
                } else if let Some(e) = w.and_then(|w| book::find(w).into_iter().next()) {
                    help::entry(ui, e);
                } else if let Some(u) = r.unknown.first() {
                    let line = line_of(&r.text, u.at.start);
                    if parts::link(ui, format!("Line {line}: {}", doubt(u)), DOUBT, theme::code(12.0)).clicked() {
                        go = Some(line);
                    }
                } else if r.wrong.is_none() {
                    ui.label(theme::dim("Put the cursor on a word to see what it does. Right click for everything else."));
                }
                if go.is_some() {
                    self.code.line = go;
                }
            });
        });
    }

    fn find_bar(&mut self, ui: &mut egui::Ui, id: egui::Id, name: &str, words: &mut String) {
        let finds = text::finds(words, &self.code.find.words, self.code.find.exact);
        let many = finds.len();
        self.code.find.now = self.code.find.now.min(many.saturating_sub(1));
        let (mut step, mut one, mut all, mut shut) = (0i32, false, false, false);
        egui::Panel::top("find").frame(egui::Frame::new().fill(theme::STRIP).inner_margin(egui::Margin::symmetric(6, 4))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let f = &mut self.code.find;
                let field = egui::Id::new("find words");
                let r = ui.add(theme::line(&mut f.words, "Find").font(theme::code(12.5)).id(field).wide(170.0));
                if std::mem::take(&mut f.focus) {
                    r.request_focus();
                    let mut s = TextEditState::load(ui.ctx(), field).unwrap_or_default();
                    s.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(f.words.chars().count()))));
                    s.store(ui.ctx(), field);
                }
                if r.changed() {
                    f.now = 0;
                    step = i32::from(!f.words.is_empty()) * 2;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(K::Enter)) {
                    step = if ui.input(|i| i.modifiers.shift) { -1 } else { 1 };
                    r.request_focus();
                }
                shut = ui.input(|i| i.key_pressed(K::Escape)) && !ui.memory(|m| m.has_focus(id));
                let (rect, _) = ui.allocate_exact_size(vec2(58.0, 24.0), egui::Sense::hover());
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, if f.words.is_empty() { String::new() } else if many == 0 { "Nothing".into() } else { format!("{} of {many}", f.now + 1) }, egui::FontId::proportional(12.0), if many == 0 { BAD } else { SOFT });
                if theme::sign(ui, Icon::Up, "The one before (Shift+F3)").clicked() {
                    step = -1;
                }
                if theme::sign(ui, Icon::Down, "The next (F3)").clicked() {
                    step = 1;
                }
                if theme::tool(ui, f.exact, None, "Aa").tip("Large and small letters are not the same").clicked() {
                    f.exact = !f.exact;
                }
                if theme::tool(ui, f.all, None, "All scripts").tip("Lists every place in every script (Ctrl+Shift+F)").clicked() {
                    f.all = !f.all;
                }
                parts::rule(ui);
                ui.add(theme::line(&mut f.with, "Put this there").font(theme::code(12.5)).id(egui::Id::new("find with")).wide(150.0));
                one = ui.add_enabled_ui(many > 0, |ui| theme::press(ui, None, "This one", Press::Plain)).inner.clicked();
                all = ui.add_enabled_ui(!f.words.is_empty(), |ui| theme::press(ui, None, if f.all { "In all scripts" } else { "All of them" }, Press::Plain)).inner.tip("Ctrl+Z takes it back").clicked();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| shut |= theme::sign(ui, Icon::Cross, "Esc").clicked());
            });
        });
        if shut {
            self.code.find.open = false;
            ui.memory_mut(|m| m.request_focus(id));
            return;
        }
        if one && let Some(r) = finds.get(self.code.find.now) {
            words.replace_range(r.clone(), &self.code.find.with);
            step = 2;
        }
        if all {
            let (from, with, exact) = (self.code.find.words.clone(), self.code.find.with.clone(), self.code.find.exact);
            let put = |t: &str| {
                let mut out = t.to_string();
                text::finds(t, &from, exact).into_iter().rev().for_each(|r| out.replace_range(r, &with));
                out
            };
            let mut many = many;
            if self.code.find.all {
                let others: Vec<(String, String)> = self.project.scripts.iter().filter(|s| s.0 != name).map(|(n, t)| (n.clone(), put(t))).filter(|(n, t)| self.project.scripts[n] != *t).collect();
                many += others.iter().map(|(n, _)| text::finds(&self.project.scripts[n], &self.code.find.words, self.code.find.exact).len()).sum::<usize>();
                self.edit(others.into_iter().map(|(name, t)| Edit::Thing { shelf: Shelf::Scripts, name, text: Some(t) }).collect());
            }
            *words = put(words);
            self.say(format!("Changed {many}"), false);
            return;
        }
        if step != 0 {
            self.step_find(ui.ctx(), id, words, step);
        }
    }
    /// To the next place, the one before, or (2) the one that is at the count.
    fn step_find(&mut self, ctx: &egui::Context, id: egui::Id, words: &str, step: i32) {
        let finds = text::finds(words, &self.code.find.words, self.code.find.exact);
        if finds.is_empty() {
            return;
        }
        let many = finds.len() as i32;
        let by = if step == 2 { 0 } else { step };
        self.code.find.now = (self.code.find.now as i32 + by).rem_euclid(many) as usize;
        let r = &finds[self.code.find.now];
        put_mark(ctx, id, words, (r.start, r.end));
        self.code.see = Some(line_of(words, r.start));
    }

    /// Every place in every script.
    fn everywhere(&mut self, ui: &mut egui::Ui) {
        const MOST: usize = 300;
        let f = &self.code.find;
        let mut all: Vec<(String, usize, String)> = Vec::new();
        if !f.words.is_empty() {
            for (name, t) in &self.project.scripts {
                let mut last = 0;
                for r in text::finds(t, &f.words, f.exact) {
                    let line = line_of(t, r.start);
                    if line != last && all.len() < MOST {
                        all.push((name.clone(), line, t.lines().nth(line - 1).unwrap_or("").trim().to_string()));
                        last = line;
                    }
                }
            }
        }
        let mut go = None;
        egui::Panel::bottom("found").resizable(true).default_size(150.0).size_range(60.0..=420.0).frame(egui::Frame::new().fill(theme::WELL).inner_margin(6)).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                if all.is_empty() {
                    ui.label(theme::dim(if f.words.is_empty() { "Write above what to look for" } else { "It is nowhere" }));
                }
                for (i, (script, line, words)) in all.iter().enumerate() {
                    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 19.0), egui::Sense::click());
                    if r.hovered() {
                        ui.painter().rect_filled(rect, 3.0, theme::PLATE);
                    }
                    let p = ui.painter().with_clip_rect(rect);
                    let end = p.text(rect.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, format!("{script}:{line}"), theme::code(12.0), HOT).right();
                    let mut job = colored(words, 12.0);
                    job.wrap.max_width = f32::INFINITY;
                    let galley = ui.painter().layout_job(job);
                    p.galley(pos2(end.max(rect.left() + 130.0) + 10.0, rect.center().y - galley.size().y * 0.5), galley, INK);
                    if r.clicked() {
                        go = Some(i);
                    }
                }
            });
        });
        if let Some(i) = go {
            let (script, line, _) = all.swap_remove(i);
            let t = &self.project.scripts[&script];
            self.code.find.now = text::finds(t, &self.code.find.words, self.code.find.exact).iter().position(|r| line_of(t, r.start) == line).unwrap_or(0);
            self.go_to(&script, line);
        }
    }

    /// The box one goes anywhere with.
    fn seeker(&mut self, ctx: &egui::Context) {
        const WIDE: f32 = 460.0;
        const SEEN: usize = 12;
        let Some(mut seek) = self.code.seek.take() else { return };
        let all: Vec<(&String, Facts)> = self.project.scripts.iter().map(|(n, s)| (n, facts(s))).collect();
        let line = seek.words.trim().trim_start_matches(':').parse::<usize>().ok();
        let list = match (line, self.opened(Shelf::Scripts)) {
            (Some(l), Some(here)) => vec![(format!("Line {l}"), here.clone(), here, l)],
            _ => places(&all, &seek.words),
        };
        let hit = |k| ctx.input_mut(|i| i.consume_key(M::NONE, k));
        let many = list.len().max(1);
        if hit(K::ArrowDown) {
            seek.at = (seek.at + 1) % many;
        }
        if hit(K::ArrowUp) {
            seek.at = (seek.at + many - 1) % many;
        }
        seek.at = seek.at.min(many - 1);
        let mut take = hit(K::Enter).then_some(seek.at);
        let mut shut = hit(K::Escape);
        let r = egui::Area::new("seek".into()).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, 90.0]).show(ctx, |ui| {
            parts::card().inner_margin(8).show(ui, |ui| {
                ui.set_width(WIDE);
                let was = seek.words.clone();
                ui.add(theme::line(&mut seek.words, "A script, a function or a line").font(theme::code(14.0))).request_focus();
                if seek.words != was {
                    seek.at = 0;
                }
                ui.add_space(4.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let from = seek.at.saturating_sub(SEEN - 1);
                for (i, (name, home, ..)) in list.iter().enumerate().skip(from).take(SEEN) {
                    let (rect, r) = ui.allocate_exact_size(vec2(WIDE, 26.0), egui::Sense::click());
                    if i == seek.at || r.hovered() {
                        if i == seek.at { parts::glow(ui.painter(), rect, 5.0, 0.0) } else { ui.painter().rect_filled(rect, 5.0, theme::OVER); }
                    }
                    ui.painter().text(rect.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, name, theme::code(14.0), if i == seek.at { HOT } else { INK });
                    ui.painter().text(rect.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, home, egui::FontId::proportional(12.0), DIM);
                    if r.clicked() {
                        take = Some(i);
                    }
                }
                if list.is_empty() {
                    ui.label(theme::dim(if seek.words.trim() == ":" { "Write the number of the line" } else { "Nothing is called that" }));
                }
            });
        });
        shut |= ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.response.rect.contains(p)));
        if let Some((_, _, script, line)) = take.and_then(|i| list.get(i).cloned()) {
            self.go_to(&script, line);
        } else if !shut {
            self.code.seek = Some(seek);
        }
    }

    // ---- The text ----

    /// What is typed that does more than one letter, before the text itself sees it.
    fn keys(&mut self, ui: &egui::Ui, id: egui::Id, name: &str, words: &mut String) {
        let ctx = ui.ctx();
        let focus = ctx.memory(|m| m.has_focus(id));
        let mut deed = self.code.todo.take();
        let taken = !self.code.offers.is_empty();
        if self.held && focus {
            // The game has the keys.
            ctx.memory_mut(|m| m.surrender_focus(id));
            return;
        }
        if !self.held && self.code.seek.is_none() {
            // (Those that need a cursor only while there is one.)
            let anywhere = |d: Deed| matches!(d, Deed::Find | Deed::FindAll | Deed::Swap | Deed::Seek | Deed::Next | Deed::Last | Deed::Back | Deed::Ahead | Deed::Tab | Deed::TabBack | Deed::Shut | Deed::Again | Deed::Line | Deed::NextStop | Deed::LastStop | Deed::NoStops | Deed::Bigger | Deed::Smaller | Deed::Usual);
            for (d, _, m, k, _) in DEEDS {
                if (focus || anywhere(*d)) && !(taken && *k == K::Tab && *m == M::NONE) && ctx.input_mut(|i| super::keys::struck(i, *m, *k)) {
                    deed = Some(*d);
                    break;
                }
            }
            let zoom = ctx.input(|i| i.zoom_delta());
            if zoom != 1.0 && self.code.over.is_some() {
                self.code.zoom(zoom);
            }
        }
        let mut mark = mark_of(ctx, id, words);
        let before = (mark, words.len());
        if focus && deed.is_none() {
            // Everything that was typed, in its order, until something that the field does itself.
            let mut kept = Vec::new();
            let mut events = ctx.input_mut(|i| std::mem::take(&mut i.events)).into_iter();
            for e in events.by_ref() {
                match &e {
                    Event::Text(t) if !t.contains('\n') => {
                        for c in t.chars() {
                            if !text::typed(words, &mut mark, c) {
                                text::put(words, &mut mark, c.encode_utf8(&mut [0; 4]));
                            }
                        }
                        if words[..mark.1].ends_with("end") {
                            text::settle_end(words, mark.1);
                        }
                    }
                    Event::Key { key: K::Enter, pressed: true, modifiers, .. } if modifiers.is_none() && !taken => {
                        keep_undo(ctx, id, words);
                        text::put(words, &mut mark, "\n");
                        let at = text::enter(words, mark.1);
                        mark = (at, at);
                    }
                    Event::Key { key: K::Backspace, pressed: true, modifiers, .. } if modifiers.is_none() => {
                        if !text::erase(words, &mut mark) {
                            if mark.0 == mark.1 {
                                mark.0 = words[..mark.1].char_indices().next_back().map_or(0, |c| c.0);
                            }
                            text::put(words, &mut mark, "");
                        }
                    }
                    // (Which key a letter was is of no interest: the letter comes by itself.)
                    Event::Key { pressed: true, key, modifiers, .. } if modifiers.command || modifiers.alt || key.name().chars().count() > 1 => {
                        kept.push(e);
                        break;
                    }
                    Event::Paste(_) | Event::Cut => {
                        kept.push(e);
                        break;
                    }
                    _ => {
                        kept.push(e);
                        continue;
                    }
                }
                self.code.away = false;
            }
            kept.extend(events);
            ctx.input_mut(|i| i.events = kept);
        }
        let shape: Option<fn(&mut String, Mark) -> Mark> = match deed {
            Some(Deed::In) => Some(|t, m| text::indent(t, m, false)),
            Some(Deed::Out) => Some(|t, m| text::indent(t, m, true)),
            Some(Deed::Remark) => Some(text::comment),
            Some(Deed::Up) => Some(|t, m| text::shift(t, m, true)),
            Some(Deed::Down) => Some(|t, m| text::shift(t, m, false)),
            Some(Deed::Double) => Some(text::double),
            Some(Deed::Strike) => Some(text::strike),
            Some(Deed::Trim) => Some(text::trim),
            Some(Deed::Large) => Some(|t, m| text::recase(t, m, str::to_uppercase)),
            Some(Deed::Small) => Some(|t, m| text::recase(t, m, str::to_lowercase)),
            Some(Deed::Title) => Some(|t, m| text::recase(t, m, text::titled)),
            _ => None,
        };
        if let Some(f) = shape {
            keep_undo(ctx, id, words);
            mark = f(words, mark);
            ctx.memory_mut(|m| m.request_focus(id));
        } else if let Some(d) = deed {
            self.other_deed(ctx, id, name, words, mark, d);
        }
        if (mark, words.len()) != before {
            self.code.typed = true;
            put_mark(ctx, id, words, mark);
            self.code.follow = true;
        }
    }

    fn other_deed(&mut self, ctx: &egui::Context, id: egui::Id, name: &str, words: &str, mark: Mark, deed: Deed) {
        let line = line_of(words, mark.1) as u32;
        let marked = &words[mark.0.min(mark.1)..mark.0.max(mark.1)];
        let word = if marked.is_empty() || marked.contains('\n') { word_at(words, mark.1).rsplit(['.', ':']).next().unwrap_or("").to_string() } else { marked.to_string() };
        match deed {
            Deed::Find | Deed::Swap | Deed::FindAll => {
                let f = &mut self.code.find;
                (f.open, f.focus, f.all) = (true, true, f.all && deed != Deed::Find || deed == Deed::FindAll);
                if !word.is_empty() && ctx.memory(|m| m.has_focus(id)) {
                    f.words = word;
                    f.now = text::finds(words, &f.words, f.exact).iter().position(|r| r.end >= mark.1).unwrap_or(0);
                }
            }
            Deed::Next | Deed::Last => {
                if self.code.find.words.is_empty() {
                    self.code.find.words = word;
                }
                self.step_find(ctx, id, words, if deed == Deed::Next { 1 } else { -1 });
            }
            Deed::Seek => self.code.seek = Some(Seek::default()),
            Deed::Made => self.go_made(word_at(words, mark.1)),
            Deed::Back | Deed::Ahead => {
                let here = self.here();
                let (from, to) = if deed == Deed::Back { (&mut self.code.back, &mut self.code.ahead) } else { (&mut self.code.ahead, &mut self.code.back) };
                if let Some((script, line)) = from.pop() {
                    to.extend(here);
                    self.show(Shelf::Scripts, &script);
                    self.code.go(line);
                }
            }
            Deed::Stop => self.toggle_stop(name, line),
            Deed::StopIf => self.set_stop(name, line),
            Deed::Help => {
                self.help.open(word_at(words, mark.1));
                self.space = Space::Help;
            }
            Deed::Bigger => self.code.size = (self.code.size + 1.0).min(LARGE),
            Deed::Smaller => self.code.size = (self.code.size - 1.0).max(SMALL),
            Deed::Usual => self.code.size = SIZE,
            Deed::Tab | Deed::TabBack => {
                let many = self.code.tabs.len();
                let i = self.code.tabs.iter().position(|t| t == name).unwrap_or(0);
                let next = self.code.tabs[(i + if deed == Deed::Tab { 1 } else { many - 1 }) % many].clone();
                self.show(Shelf::Scripts, &next);
            }
            Deed::Shut => self.close_tab(name),
            Deed::Again => {
                if let Some(s) = self.code.closed.pop().filter(|s| self.project.scripts.contains_key(s)) {
                    self.show(Shelf::Scripts, &s);
                }
            }
            Deed::Line => self.code.seek = Some(Seek { words: ":".into(), at: 0 }),
            Deed::NextStop | Deed::LastStop => {
                let all: Vec<u32> = self.bug.stops.get(name).into_iter().flatten().map(|s| s.line).collect();
                let to = if deed == Deed::NextStop { all.iter().find(|l| **l > line).or(all.first()) } else { all.iter().rfind(|l| **l < line).or(all.last()) };
                if let Some(l) = to {
                    self.go_to(name, *l as usize);
                }
            }
            Deed::NoStops => {
                self.bug.stops.clear();
                self.stops_changed();
            }
            _ => {}
        }
    }
    /// Asks when a line is to be stopped at. Puts a stop there if there is none.
    fn set_stop(&mut self, name: &str, line: u32) {
        let has = |d: &Self, l: u32| d.bug.stops.get(name).is_some_and(|s| s.iter().any(|s| s.line == l));
        let mut line = line;
        if !has(self, line) {
            self.toggle_stop(name, line);
            // (It may have landed further down.)
            line = (line..).take(200).find(|l| has(self, *l)).unwrap_or(line);
        }
        self.bug.set = Some((name.to_string(), line));
        self.bug.fresh = true;
    }

    /// The sheet one writes on, and all that is drawn around the words.
    fn sheet_of_code(&mut self, ui: &mut egui::Ui, id: egui::Id, name: &str, words: &mut String) {
        let size = self.code.size;
        let tall = high_on(size, ui.pixels_per_point());
        // What is offered takes these keys before the text sees them.
        let mut take = None;
        if !self.code.offers.is_empty() && ui.ctx().memory(|m| m.has_focus(id)) {
            let hit = |k| ui.input_mut(|i| i.consume_key(M::NONE, k));
            let many = self.code.offers.len();
            if hit(K::ArrowDown) {
                self.code.at = (self.code.at + 1) % many;
            }
            if hit(K::ArrowUp) {
                self.code.at = (self.code.at + many - 1) % many;
            }
            if hit(K::Tab) || hit(K::Enter) {
                take = self.code.offers.get(self.code.at).cloned();
            }
            if hit(K::Escape) {
                self.code.offers.clear();
                self.code.away = true;
            }
        }
        if ui.input_mut(|i| i.consume_key(M::COMMAND, K::Space)) {
            self.code.away = false;
        }
        // (Whoever was sent to another script a moment ago is still here for this one picture.)
        let stays = self.opened(Shelf::Scripts).as_deref() == Some(name);
        let go = if stays { self.code.line.take() } else { None };
        let see = go.or(if stays { self.code.see.take() } else { None });
        let clip = ui.available_rect_before_wrap();
        let mut area = egui::ScrollArea::both().auto_shrink(false).id_salt(name);
        let shown = egui::Id::new(("shown lines", name));
        if let Some(l) = see {
            // Only if it is not in sight already.
            let now: Option<(usize, usize)> = ui.data(|d| d.get_temp(shown));
            if now.is_none_or(|(a, b)| l < a + 2 || l + 3 > b) {
                area = area.vertical_scroll_offset((l as f32 * tall - clip.height() * 0.35).max(0.0));
            }
        } else if std::mem::take(&mut self.code.follow) {
            let l = line_of(words, mark_of(ui.ctx(), id, words).1);
            let now: Option<(usize, usize)> = ui.data(|d| d.get_temp(shown));
            if let Some((a, b)) = now && (l < a + 1 || l + 1 > b) {
                area = area.vertical_scroll_offset(((l as f32 - if l < a + 1 { 2.0 } else { (b - a) as f32 - 2.0 }) * tall).max(0.0));
            }
        }
        area.show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (gutter, _) = ui.allocate_exact_size(vec2(GUTTER, tall), egui::Sense::hover());
                // (Drawn first, so that it lies under the words; what it is comes after them.)
                let under = ui.painter().add(Shape::Noop);
                let mut layout = |ui: &egui::Ui, t: &dyn TextBuffer, _: f32| ui.fonts_mut(|f| f.layout_job(colored(t.as_str(), size)));
                let before = words.clone();
                let rows = ((clip.height() - 20.0) / tall) as usize;
                let out = egui::TextEdit::multiline(words).id(id).code_editor().frame(egui::Frame::NONE).margin(egui::Margin::symmetric(4, 6)).desired_width(f32::INFINITY).desired_rows(rows).layouter(&mut layout).show(ui);
                let r = out.response.response.clone();
                if let Some(l) = go {
                    let at = start_of(words, l);
                    let to = at + words[at..].find(|c: char| c != ' ').unwrap_or(0);
                    put_mark(ui.ctx(), id, words, (to, to));
                    r.request_focus();
                }
                let paper = Paper { origin: out.galley_pos, tall, wide: ui.fonts_mut(|f| f.glyph_width(&theme::code(size), '0')), clip, gutter: gutter.left() };
                // What came with this picture's keys.
                let cursor = out.cursor_range.map(|c| byte(words, c.primary.index.into()));
                let mut at = cursor.unwrap_or(0);
                let changed = *words != before;
                // Nothing is offered to who only looks around.
                if !changed && !std::mem::take(&mut self.code.typed) && cursor.is_some() && self.code.last != (words.len(), at) {
                    self.code.away = true;
                }
                self.code.last = (words.len(), at);
                if changed && take.is_none() && words.len() == before.len() + 1 {
                    if words[..at].ends_with('\n') {
                        at = text::enter(words, at);
                        put_mark(ui.ctx(), id, words, (at, at));
                    } else if words[..at].ends_with("end") {
                        text::settle_end(words, at);
                    }
                }
                if changed {
                    self.code.away = false;
                }
                if let Some(o) = take {
                    keep_undo(ui.ctx(), id, words);
                    at = accept(words, at, &o);
                    put_mark(ui.ctx(), id, words, (at, at));
                    self.code.offers.clear();
                    self.code.away = true;
                    return;
                }
                let first = (((clip.top() - paper.origin.y) / tall).floor().max(0.0) as usize) + 1;
                let last = first + (clip.height() / tall) as usize;
                ui.data_mut(|d| d.insert_temp(shown, (first, last)));
                self.read(name, words);
                self.gutter(ui, &paper, name, words, first..=last + 1, at, cursor.is_some());
                let shapes = self.underlay(ui, &paper, name, words, first..=last + 1, at, cursor.is_some() && out.cursor_range.is_some_and(|c| c.is_empty()));
                ui.painter().set(under, Shape::Vec(shapes));
                self.overlay(ui, &paper, name, words, first..=last + 1);
                self.pointed(ui, &r, &paper, name, words, id);
                if cursor.is_none() {
                    self.code.offers.clear();
                    return;
                }
                self.code.asked_line = line_of(words, at);
                ui.data_mut(|d| d.insert_temp("word".into(), word_at(words, at).to_string()));
                let before = &words[..at];
                let plain = r.has_focus() && !text::quiet(before) && out.cursor_range.is_some_and(|c| c.is_empty());
                let in_line = before.rsplit('\n').next().unwrap_or("");
                let offers = if self.code.away || !plain {
                    Vec::new()
                } else if let Some(start) = in_line.strip_prefix("function ") {
                    self.hooks(name, start)
                } else {
                    self.offers(words, word_before(before))
                };
                if offers != self.code.offers {
                    self.code.at = 0;
                    self.code.offers = offers;
                }
                let spot = paper.rect(words, at..at);
                if r.has_focus() && self.code.seek.is_none() && !r.context_menu_opened() {
                    self.given(ui.ctx(), spot, words, at);
                }
                if !self.code.offers.is_empty() {
                    self.offered(ui.ctx(), spot, clip);
                }
            });
        });
    }

    /// The numbers of the lines, and the stops beside them.
    #[allow(clippy::too_many_arguments)]
    fn gutter(&mut self, ui: &mut egui::Ui, paper: &Paper, name: &str, words: &str, lines: std::ops::RangeInclusive<usize>, at: usize, focus: bool) {
        let many = words.matches('\n').count() + 1;
        let now = line_of(words, at);
        let halt = self.halt();
        let frame = halt.as_ref().and_then(|h| h.frames.get(self.bug.frame)).filter(|f| f.script == name).map(|f| f.line as usize);
        let (mut toggle, mut set) = (None, None);
        let strip = Rect::from_min_max(pos2(paper.gutter, paper.clip.top()), pos2(paper.gutter + GUTTER - 6.0, paper.clip.bottom()));
        let r = ui.interact(strip, ui.id().with(("gutter", name)), egui::Sense::click());
        let over = r.hover_pos().map(|p| paper.line(p.y)).filter(|l| (1..=many).contains(l));
        let wrong = self.code.read.as_ref().and_then(|r| r.wrong.as_ref()?.place.as_ref().map(|p| p.1 as usize));
        let p = ui.painter().with_clip_rect(paper.clip);
        for l in lines.filter(|l| *l <= many) {
            let y = paper.y(l);
            let stop = self.bug.stops.get(name).and_then(|s| s.iter().find(|s| s.line as usize == l));
            let dot = pos2(paper.gutter + 11.0, y);
            let round = (paper.tall * 0.27).min(6.5);
            if let Some(s) = stop {
                let ink = if s.tell.is_empty() { STOP } else { TELL };
                if s.off {
                    p.circle_stroke(dot, round - 0.5, Stroke::new(1.5, ink.gamma_multiply(0.7)));
                } else {
                    p.circle_filled(dot, round, ink);
                }
                if !s.when.is_empty() && !s.off {
                    p.hline(dot.x - round * 0.5..=dot.x + round * 0.5, y - 1.5, Stroke::new(1.3, theme::WELL));
                    p.hline(dot.x - round * 0.5..=dot.x + round * 0.5, y + 1.5, Stroke::new(1.3, theme::WELL));
                }
            } else if over == Some(l) {
                p.circle_filled(dot, round, STOP.gamma_multiply(0.35));
            }
            if frame == Some(l) {
                let x = paper.gutter + 10.0;
                let k = paper.tall * 0.3;
                p.add(Shape::convex_polygon(vec![pos2(x - k * 0.6, y - k), pos2(x + k * 1.1, y), pos2(x - k * 0.6, y + k)], if self.bug.frame == 0 { HOT } else { GO }, Stroke::new(1.0, theme::WELL)));
            }
            let ink = if wrong == Some(l) { BAD } else if focus && now == l { HOT } else { Color32::from_rgb(78, 86, 102) };
            p.text(pos2(paper.gutter + GUTTER - 12.0, y), Align2::RIGHT_CENTER, l, theme::code(self.code.size * 0.82), ink);
        }
        if let Some(l) = over {
            if r.clicked() {
                toggle = Some(l);
            }
            if r.secondary_clicked() {
                set = Some(l);
            }
        }
        r.on_hover_text_at_pointer("Stops the game here (F9). Right click: only if something is so.");
        if let Some(l) = toggle {
            self.toggle_stop(name, l as u32);
        }
        if let Some(l) = set {
            self.set_stop(name, l as u32);
        }
        // However the box was asked for, it hangs below its line.
        if let Some((_, l)) = self.bug.set.as_ref().filter(|s| s.0 == name) {
            self.code.stop_at = pos2(paper.gutter + GUTTER, paper.y(*l as usize) + paper.tall * 0.5);
        }
    }

    /// What lies under the words: the line one is on, the one the game stands on, what is wrong, what
    /// was looked for, and what belongs to the cursor.
    #[allow(clippy::too_many_arguments)]
    fn underlay(&self, ui: &egui::Ui, paper: &Paper, name: &str, words: &str, lines: std::ops::RangeInclusive<usize>, at: usize, plain: bool) -> Vec<Shape> {
        let mut out = Vec::new();
        let Some(read) = &self.code.read else { return out };
        let band = |l: usize, c: Color32| Shape::rect_filled(Rect::from_min_size(pos2(paper.gutter + GUTTER - 6.0, paper.y(l) - paper.tall * 0.5), vec2(paper.clip.right() - paper.gutter - GUTTER + 6.0, paper.tall)), 0.0, c);
        let seen = start_of(words, *lines.start())..start_of(words, *lines.end() + 1).max(1);
        let inside = |r: &Range<usize>| r.start < seen.end && r.end > seen.start || r.start == seen.start;
        if plain {
            out.push(band(line_of(words, at), Color32::from_rgb(23, 26, 34)));
        }
        // Every step further in has a line, down to where it ends.
        let ink = Stroke::new(1.0, Color32::from_rgb(35, 40, 51));
        let all: Vec<&str> = words[seen.start.min(words.len())..seen.end.min(words.len())].split('\n').collect();
        for (i, l) in all.iter().enumerate() {
            let pad = |l: &str| l.len() - l.trim_start_matches(' ').len();
            let deep = if l.trim().is_empty() { all[i..].iter().find(|l| !l.trim().is_empty()).map_or(0, |l| pad(l)) } else { pad(l) };
            for k in (text::STEP..deep).step_by(text::STEP) {
                let x = paper.origin.x + k as f32 * paper.wide;
                let y = paper.y(lines.start() + i);
                out.push(Shape::vline(x, y - paper.tall * 0.5..=y + paper.tall * 0.5, ink));
            }
        }
        if let Some(l) = read.wrong.as_ref().and_then(|w| w.place.as_ref()) {
            out.push(band(l.1 as usize, BAD.gamma_multiply(0.13)));
        }
        if self.session.is_some() || !self.log.is_empty() {
            let failed: BTreeSet<usize> = self.log.iter().filter(|l| l.wrong).filter_map(|l| l.place.as_ref()).filter(|p| p.0 == name).map(|p| p.1 as usize).collect();
            out.extend(failed.into_iter().map(|l| band(l, BAD.gamma_multiply(0.10))));
        }
        if let Some(h) = self.halt() {
            for (i, f) in h.frames.iter().enumerate().filter(|f| f.1.script == name) {
                if i == self.bug.frame {
                    let ink = if i == 0 { HOT } else { GO };
                    out.push(band(f.line as usize, ink.gamma_multiply(0.20)));
                }
            }
        }
        if self.code.find.open {
            for (i, r) in text::finds(words, &self.code.find.words, self.code.find.exact).into_iter().enumerate().filter(|r| inside(&r.1)) {
                out.push(Shape::rect_filled(paper.rect(words, r).expand(1.0), 2.0, if i == self.code.find.now { DOUBT.gamma_multiply(0.45) } else { DOUBT.gamma_multiply(0.2) }));
            }
        }
        if plain && ui.memory(|m| m.focused().is_some()) {
            let both = text::partners(words, &read.all, at);
            for r in both.iter().filter(|r| inside(r)) {
                out.push(Shape::rect_filled(paper.rect(words, r.clone()).expand2(vec2(1.0, 0.0)), 3.0, Color32::from_rgb(56, 64, 84)));
            }
            let word = word_at(words, at).rsplit(['.', ':']).next().unwrap_or("");
            if both.is_empty() && word.len() > 1 {
                for (r, _) in read.all.iter().filter(|(r, s)| matches!(s, Sort::Name | Sort::Call) && words[r.clone()] == *word && inside(r)) {
                    out.push(Shape::rect_filled(paper.rect(words, r.clone()).expand2(vec2(1.0, 0.0)), 3.0, Color32::from_rgb(40, 48, 66)));
                }
            }
        }
        out
    }

    /// What lies over them: what is wrong and what is doubtful, what everything is where the game
    /// stands, and where in the whole script all of that is.
    fn overlay(&self, ui: &egui::Ui, paper: &Paper, name: &str, words: &str, lines: std::ops::RangeInclusive<usize>) {
        let Some(read) = &self.code.read else { return };
        let p = ui.painter().with_clip_rect(paper.clip);
        let end = |l: usize| {
            let from = start_of(words, l);
            let line = words[from..].split('\n').next().unwrap_or("");
            pos2(paper.origin.x + (line.chars().count() as f32 + 2.0) * paper.wide, paper.y(l))
        };
        let small = theme::code(self.code.size * 0.86);
        let wrong = read.wrong.as_ref().and_then(|w| Some((w.place.as_ref()?.1 as usize, w)));
        if let Some((l, w)) = wrong.as_ref().filter(|w| lines.contains(&w.0)) {
            let from = start_of(words, *l);
            let line = words[from..].split('\n').next().unwrap_or("");
            let start = from + line.len() - line.trim_start().len();
            wave(&p, paper.rect(words, start..from + line.len().max(1)), BAD);
            p.text(end(*l), Align2::LEFT_CENTER, &w.text, small.clone(), BAD.gamma_multiply(0.9));
        }
        for u in &read.unknown {
            let l = line_of(words, u.at.start);
            if lines.contains(&l) {
                wave(&p, paper.rect(words, u.at.clone()), DOUBT);
                p.text(end(l), Align2::LEFT_CENTER, doubt(u), small.clone(), DOUBT.gamma_multiply(0.75));
            }
        }
        // What everything on a line is, beside it: from the beginning of the function to here.
        let halt = self.halt();
        let frame = halt.as_ref().and_then(|h| h.frames.get(self.bug.frame)).filter(|f| f.script == name);
        if let Some(f) = frame {
            const ROOM: usize = 44;
            for l in (f.from.max(1) as usize..=f.line as usize).filter(|l| lines.contains(l) && wrong.as_ref().is_none_or(|w| w.0 != *l)) {
                let (from, to) = (start_of(words, l), start_of(words, l + 1));
                let mut told: Vec<&str> = Vec::new();
                let mut say = String::new();
                for (r, _) in read.all.iter().filter(|(r, s)| *s == Sort::Name && r.start >= from && r.end <= to) {
                    let n = &words[r.clone()];
                    let part = words[..r.start].ends_with(['.', ':']) && !words[..r.start].ends_with("..");
                    if !part && !told.contains(&n) && let Some(v) = self.bug.near.get(n) {
                        told.push(n);
                        let brief: String = v.chars().take(ROOM).collect();
                        say.push_str(&format!("{}{n} = {brief}{}", if say.is_empty() { "" } else { "   " }, if v.chars().count() > ROOM { "…" } else { "" }));
                    }
                }
                if !say.is_empty() {
                    p.text(end(l), Align2::LEFT_CENTER, say, small.clone(), Color32::from_rgb(120, 150, 196));
                }
            }
        }
        // The whole of it, small, at the right edge.
        let many = words.matches('\n').count() + 1;
        if many as f32 * paper.tall > paper.clip.height() {
            let tick = |l: usize, c: Color32| {
                let y = paper.clip.top() + (l as f32 - 0.5) / many as f32 * paper.clip.height();
                p.rect_filled(Rect::from_center_size(pos2(paper.clip.right() - 11.0, y), vec2(5.0, 3.0)), 1.0, c);
            };
            if self.code.find.open {
                text::finds(words, &self.code.find.words, self.code.find.exact).iter().for_each(|r| tick(line_of(words, r.start), DOUBT.gamma_multiply(0.7)));
            }
            self.bug.stops.get(name).into_iter().flatten().for_each(|s| tick(s.line as usize, STOP));
            read.unknown.iter().for_each(|u| tick(line_of(words, u.at.start), DOUBT));
            wrong.iter().for_each(|w| tick(w.0, BAD));
            frame.iter().for_each(|f| tick(f.line as usize, HOT));
        }
    }

    /// The pointer over a word: what it is, what it means, and where it comes from.
    #[allow(clippy::too_many_arguments)]
    fn pointed(&mut self, ui: &egui::Ui, r: &egui::Response, paper: &Paper, name: &str, words: &str, id: egui::Id) {
        /// So long the pointer has to rest, in seconds.
        const REST: f32 = 0.32;
        // (While a button is down nothing counts as hovered.)
        let hand = if r.secondary_clicked() { ui.input(|i| i.pointer.interact_pos()) } else { r.hover_pos() };
        let place = hand.filter(|p| paper.clip.contains(*p)).and_then(|p| paper.place(words, p));
        let Some(read) = &self.code.read else { return };
        let piece = place.and_then(|at| read.all.iter().find(|(p, s)| p.contains(&at) && matches!(s, Sort::Name | Sort::Call | Sort::Own)));
        let Some((piece, _)) = piece.cloned() else {
            // (Over nothing, but over the text: letters can be made larger here.)
            self.code.over = r.hovered().then_some((0..0, 0.0));
            if r.secondary_clicked() && let Some(p) = hand {
                self.code.asked = paper.near(words, p);
            }
            return self.menu_of(r, name, words, id);
        };
        let dt = ui.input(|i| if i.pointer.is_still() { i.stable_dt } else { 0.0 });
        let time = self.code.over.as_ref().filter(|o| o.0 == piece).map_or(0.0, |o| o.1) + dt;
        self.code.over = Some((piece.clone(), time));
        let word = word_at(words, piece.start + 1).to_string();
        if r.secondary_clicked() {
            self.code.asked = piece.start;
        }
        if ui.input(|i| i.modifiers.command) {
            let rect = paper.rect(words, piece.clone());
            ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, HOT));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if r.clicked() {
                self.go_made(&word);
                return;
            }
        }
        self.menu_of(r, name, words, id);
        if time < REST || r.context_menu_opened() || !self.code.offers.is_empty() {
            return;
        }
        let value = self.worth(&word);
        let about = self.about(&word);
        if value.is_none() && about.is_none() {
            return;
        }
        let rect = paper.rect(words, piece);
        egui::Area::new("pointed".into()).order(egui::Order::Tooltip).interactable(false).pivot(Align2::LEFT_BOTTOM).fixed_pos(rect.left_top() - vec2(4.0, 4.0)).constrain(true).show(ui.ctx(), |ui| {
            parts::card().inner_margin(8).show(ui, |ui| {
                ui.set_max_width(440.0);
                if let Some(v) = value {
                    ui.add(egui::Label::new(RichText::new(format!("{word} = {v}")).font(theme::code(14.0)).color(DOUBT)).wrap());
                }
                if let Some((line, about)) = about {
                    ui.add(egui::Label::new(RichText::new(line).font(theme::code(12.0)).color(GO)).wrap());
                    if !about.is_empty() {
                        ui.add(egui::Label::new(RichText::new(about).size(12.0)).wrap());
                    }
                }
            });
        });
    }
    /// What a word is where the game stands.
    fn worth(&self, word: &str) -> Option<String> {
        self.halt()?;
        let first = word.split(['.', ':']).next()?;
        self.bug.near.get(first).filter(|_| first == word).cloned().or_else(|| {
            // (Never a call: that would do something.)
            (word.contains('.') && !word.contains(':') && self.bug.near.contains_key(first)).then(|| self.session.as_ref()?.engine.answer(self.bug.frame, word).ok().map(|s| s.text)).flatten()
        })
    }

    fn menu_of(&mut self, r: &egui::Response, name: &str, words: &str, id: egui::Id) {
        let at = self.code.asked.min(words.len());
        if !words.is_char_boundary(at) {
            return;
        }
        let word = if at < words.len() { word_at(words, at + words[at..].chars().next().map_or(0, char::len_utf8)) } else { "" };
        // (Just behind a word is still on it.)
        let word = if word.is_empty() { word_at(words, at) } else { word };
        let word = if KEYWORDS.contains(&word) || matches!(word, "true" | "false" | "nil") { String::new() } else { word.to_string() };
        let mut deed = None;
        let mut watch = false;
        r.context_menu(|ui| {
            ui.set_max_width(parts::MENU);
            ui.set_min_width(230.0);
            let mut entry = |ui: &mut egui::Ui, d: Deed, words: String| {
                let keys = DEEDS.iter().find(|e| e.0 == d).map_or("", |e| e.4);
                if parts::act_key(ui, words, keys).clicked() {
                    deed = Some(d);
                    ui.close();
                }
            };
            if !word.is_empty() {
                entry(ui, Deed::Made, format!("Go to where {word} is made"));
                entry(ui, Deed::FindAll, format!("Find {word} in all scripts"));
                entry(ui, Deed::Help, format!("What is {word}?"));
                if parts::act(ui, format!("Watch {word}")).tip("Shows what it is each time the game stops").clicked() {
                    watch = true;
                    ui.close();
                }
                parts::rule(ui);
            }
            entry(ui, Deed::Stop, "Stop here, or not".into());
            entry(ui, Deed::StopIf, "Stop here only if...".into());
            parts::rule(ui);
            entry(ui, Deed::Remark, "Remark, or not".into());
            entry(ui, Deed::In, "Further in".into());
            entry(ui, Deed::Out, "Further out".into());
            entry(ui, Deed::Double, "Line once more".into());
            entry(ui, Deed::Strike, "Line away".into());
        });
        if watch {
            self.watch(&r.ctx, word);
        }
        if let Some(d) = deed {
            // It is about where the menu was opened, unless that is marked already.
            let mark = mark_of(&r.ctx, id, words);
            if !(mark.0.min(mark.1)..=mark.0.max(mark.1)).contains(&at) || mark.0 == mark.1 {
                put_mark(&r.ctx, id, words, (at, at));
            }
            r.ctx.memory_mut(|m| m.request_focus(id));
            let _ = name;
            self.code.todo = Some(d);
        }
    }

    /// What the function one is writing the arguments of wants, and which one it is now.
    fn given(&self, ctx: &egui::Context, spot: Rect, words: &str, at: usize) {
        let Some((word, which)) = text::call_at(words, at) else { return };
        let Some((line, about)) = self.about(&word) else { return };
        let Some((name, all, after)) = arguments(&line) else { return };
        egui::Area::new("given".into()).order(egui::Order::Foreground).interactable(false).pivot(Align2::LEFT_BOTTOM).fixed_pos(spot.left_top() - vec2(0.0, 5.0)).show(ctx, |ui| {
            parts::card().inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
                ui.set_max_width(520.0);
                let mut job = LayoutJob::default();
                let put = |job: &mut LayoutJob, t: &str, c: Color32| job.append(t, 0.0, TextFormat { font_id: theme::code(12.5), color: c, ..Default::default() });
                put(&mut job, name, SOFT);
                put(&mut job, "(", DIM);
                for (i, a) in all.iter().enumerate() {
                    let on = i == which || i + 1 == all.len() && which > i && a.contains("...");
                    put(&mut job, a, if on { HOT } else { SOFT });
                    put(&mut job, if i + 1 < all.len() { ", " } else { "" }, DIM);
                }
                put(&mut job, ")", DIM);
                put(&mut job, after, DIM);
                ui.label(job);
                if let Some(first) = about.lines().next().filter(|l| !l.is_empty()) {
                    ui.label(theme::dim(first));
                }
            });
        });
    }

    /// The list of what fits, and what the lit one does.
    fn offered(&self, ctx: &egui::Context, spot: egui::Rect, clip: egui::Rect) {
        const SEEN: usize = 9;
        let up = spot.bottom() + 230.0 > clip.bottom();
        let (pivot, at) = if up { (Align2::LEFT_BOTTOM, spot.left_top()) } else { (Align2::LEFT_TOP, spot.left_bottom() + vec2(0.0, 2.0)) };
        egui::Area::new("offers".into()).order(egui::Order::Foreground).pivot(pivot).fixed_pos(at).interactable(false).show(ctx, |ui| {
            parts::card().inner_margin(4).show(ui, |ui| {
                ui.set_width(430.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let from = self.code.at.saturating_sub(SEEN - 1);
                for (i, o) in self.code.offers.iter().enumerate().skip(from).take(SEEN) {
                    let on = i == self.code.at;
                    let (rect, _) = ui.allocate_exact_size(vec2(430.0, 18.0), egui::Sense::hover());
                    if on {
                        ui.painter().rect_filled(rect, 3.0, ui.visuals().selection.bg_fill);
                    }
                    let name = o.word.split('(').next().unwrap_or("");
                    let end = ui.painter().text(rect.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, name, theme::code(12.5), if on { HOT } else { INK }).right();
                    let brief = o.about.lines().next().unwrap_or("");
                    ui.painter().with_clip_rect(rect).text(egui::pos2(end.max(rect.left() + 120.0) + 10.0, rect.center().y), Align2::LEFT_CENTER, brief, egui::FontId::proportional(11.0), DIM);
                }
                if let Some(o) = self.code.offers.get(self.code.at) {
                    ui.add_space(3.0);
                    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, theme::PLATE));
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&o.line).font(theme::code(12.0)).color(GO)).wrap());
                    if !o.about.is_empty() {
                        ui.add(egui::Label::new(RichText::new(&o.about).size(12.0)).wrap());
                    }
                }
            });
        });
    }
}

/// Where things are on the sheet: all letters are equally wide, and all lines equally high.
struct Paper {
    origin: egui::Pos2,
    tall: f32,
    wide: f32,
    clip: Rect,
    gutter: f32,
}

impl Paper {
    /// The middle of a line, counted from 1.
    fn y(&self, line: usize) -> f32 {
        self.origin.y + (line as f32 - 0.5) * self.tall
    }
    fn line(&self, y: f32) -> usize {
        ((y - self.origin.y) / self.tall).floor().max(0.0) as usize + 1
    }
    /// Around some letters of one line.
    fn rect(&self, text: &str, r: Range<usize>) -> Rect {
        let from = text[..r.start].rfind('\n').map_or(0, |i| i + 1);
        let x = |at: usize| self.origin.x + text[from..at.clamp(from, text.len())].chars().count() as f32 * self.wide;
        let y = self.y(line_of(text, r.start));
        Rect::from_min_max(pos2(x(r.start), y - self.tall * 0.5), pos2(x(r.end), y + self.tall * 0.5))
    }
    /// The place in the text nearest to a point: behind a line, its end.
    fn near(&self, text: &str, p: egui::Pos2) -> usize {
        let from = start_of(text, self.line(p.y).min(text.matches('\n').count() + 1));
        let words = text[from..].split('\n').next().unwrap_or("");
        let n = ((p.x - self.origin.x) / self.wide).max(0.0) as usize;
        from + words.char_indices().nth(n).map_or(words.len(), |c| c.0)
    }
    /// The letter under a point, if there is one.
    fn place(&self, text: &str, p: egui::Pos2) -> Option<usize> {
        let line = self.line(p.y);
        if p.x < self.origin.x || line > text.matches('\n').count() + 1 {
            return None;
        }
        let from = start_of(text, line);
        let words = text[from..].split('\n').next().unwrap_or("");
        let n = ((p.x - self.origin.x) / self.wide) as usize;
        words.char_indices().nth(n).map(|c| from + c.0)
    }
}

/// What is marked in a field, in bytes.
fn mark_of(ctx: &egui::Context, id: egui::Id, text: &str) -> Mark {
    TextEditState::load(ctx, id).and_then(|s| s.cursor.char_range()).map_or((0, 0), |r| (byte(text, r.secondary.index.into()), byte(text, r.primary.index.into())))
}
pub(super) fn put_mark(ctx: &egui::Context, id: egui::Id, text: &str, mark: Mark) {
    let mut s = TextEditState::load(ctx, id).unwrap_or_default();
    s.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(letter(text, mark.0)), CCursor::new(letter(text, mark.1)))));
    s.store(ctx, id);
}

/// What Ctrl+Z goes back to: how it was before something larger was done.
fn keep_undo(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut s = TextEditState::load(ctx, id).unwrap_or_default();
    let mut undo = s.undoer();
    undo.add_undo(&(s.cursor.char_range().unwrap_or_default(), text.to_string()));
    s.set_undoer(undo);
    s.store(ctx, id);
}

/// Puts in what was offered, in place of what is written of it. Gives where the cursor is then.
fn accept(text: &mut String, at: usize, o: &Offer) -> usize {
    let word = word_before(&text[..at]);
    let start = word.rfind(['.', ':']).map_or(word, |i| &word[i + 1..]).len();
    let (mut put, mut back) = (o.word.clone(), 0);
    if o.line.starts_with("function ") {
        put.push_str("\n    \nend");
        back = "\nend".len();
    } else if o.line.contains('(') && !text[at..].starts_with('(') {
        put.push_str("()");
        back = usize::from(!o.line.contains("()"));
    }
    text.replace_range(at - start..at, &put);
    at - start + put.len() - back
}

/// Whether a word written like that means this for sure: `far` alone may be anything, `world.near`
/// and `tick` are not.
fn broad(e: &book::Entry, word: &str) -> bool {
    word.contains(['.', ':']) || e.home.is_empty() || matches!(e.what, What::Hook | What::Signal)
}

fn doubt(u: &Unknown) -> String {
    match &u.like {
        Some(l) => format!("{} is made nowhere. Did you mean {l}?", u.name),
        None => format!("{} is made nowhere: it is nil", u.name),
    }
}

/// A wavy line under something.
fn wave(p: &egui::Painter, r: Rect, color: Color32) {
    const STEP: f32 = 3.0;
    let many = (r.width().max(8.0) / STEP) as usize;
    let y = r.bottom() - 2.5;
    p.add(Shape::line((0..=many).map(|i| pos2(r.left() + i as f32 * STEP, y + if i % 2 == 0 { 1.2 } else { -1.2 })).collect(), Stroke::new(1.2, color)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_function_is_given_is_read_from_its_line() {
        assert_eq!(arguments("vec(x: number, y: number?): vector"), Some(("vec", vec!["x: number", "y: number?"], ": vector")));
        assert_eq!(arguments("ask(title: string, choices: {string, number}?, f: (a, b) -> c)").map(|a| a.1.len()), Some(3));
        assert_eq!(arguments("now()"), Some(("now", vec![], "")));
        assert_eq!(arguments("speed"), None);
    }

    #[test]
    fn what_is_offered_is_put_in_whole() {
        let put = |text: &str, word: &str, line: &str| {
            let at = text.find('|').unwrap();
            let mut t = text.replace('|', "");
            let at = accept(&mut t, at, &Offer { word: word.into(), line: line.into(), about: String::new() });
            t.insert(at, '|');
            t
        };
        assert_eq!(put("world.sp|", "spawn", "world.spawn(what: string)"), "world.spawn(|)");
        assert_eq!(put("x = self:ju|(3)", "jump", "node:jump(high)"), "x = self:jump|(3)");
        assert_eq!(put("function ti|", "tick(dt: number)", "function tick(dt: number)"), "function tick(dt: number)\n    |\nend");
    }

    #[test]
    fn a_point_beside_the_words_belongs_to_its_line() {
        let paper = Paper { origin: pos2(10.0, 20.0), tall: 10.0, wide: 5.0, clip: Rect::EVERYTHING, gutter: 0.0 };
        let text = "one\n\nü three";
        let at = |x: f32, y: f32| (paper.near(text, pos2(x, y)), paper.place(text, pos2(x, y)));
        assert_eq!(at(16.0, 25.0), (1, Some(1)));
        assert_eq!(at(300.0, 25.0), (3, None));
        assert_eq!(at(40.0, 35.0), (4, None));
        assert_eq!(at(21.0, 45.0), (8, Some(8)));
        assert_eq!(at(0.0, 45.0).0, 5);
        assert_eq!(at(300.0, 900.0), (text.len(), None));
    }

    #[test]
    fn lines_are_as_high_as_the_words_in_them() {
        for dots in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let mut fonts = egui::epaint::text::Fonts::new(Default::default(), egui::FontDefinitions::default());
            fonts.begin_pass(egui::epaint::text::TextOptions::default());
            for size in [SMALL, 13.0, 14.5, LARGE] {
                let sheet = fonts.with_pixels_per_point(dots).layout_job(colored(&"x = 1\n".repeat(200), size));
                let end = sheet.rows[200].pos.y;
                assert!((end - 200.0 * high_on(size, dots)).abs() < 0.5, "{size} at {dots}: {end}");
            }
        }
    }

    #[test]
    fn one_gets_anywhere_by_name() {
        let (a, b) = ("door".to_string(), "hero".to_string());
        let all = vec![(&a, facts("function open() end\nfunction shut() end")), (&b, facts("function hurt(by) end\nfunction open_all() end"))];
        let names = |w: &str| places(&all, w).into_iter().map(|p| p.0).collect::<Vec<_>>();
        assert_eq!(names("open"), ["open()", "open_all()"]);
        assert_eq!(names("hero")[0], "hero");
        assert_eq!(names("hrt"), ["hurt(by)"]);
        assert_eq!(names("zzz"), Vec::<String>::new());
    }

    #[test]
    fn a_jump_waits_for_the_script_it_goes_to() {
        let mut d = Desk::new();
        let mut p = oz_lathe::project::Project::fresh("TRY");
        let text = "local x = 1\n".repeat(60);
        p.scripts.insert("here".into(), text.clone());
        p.scripts.insert("there".into(), text);
        d.project = Arc::new(p);
        d.show(Shelf::Scripts, "here");
        d.go_to("there", 40);
        let ctx = egui::Context::default();
        let draw = |d: &mut Desk, name: &str| {
            let mut words = d.project.scripts[name].clone();
            ctx.run_ui(Default::default(), |ui| d.sheet_of_code(ui, egui::Id::new(name), name, &mut words)).textures_delta.clear();
        };
        // The one being left is drawn once more, and must not take it.
        draw(&mut d, "here");
        assert_eq!(d.code.line, Some(40));
        draw(&mut d, "there");
        assert_eq!(d.code.line, None);
    }

    #[test]
    fn the_demos_use_no_name_that_nobody_made() {
        for demo in crate::demos::DEMOS {
            let mut d = Desk::new();
            d.project = Arc::new((demo.make)());
            for (name, script) in d.project.scripts.clone() {
                d.read(&name, &script);
                let r = d.code.read.as_ref().unwrap();
                assert_eq!(r.wrong, None, "{name}");
                assert_eq!(r.unknown.iter().map(doubt).collect::<Vec<_>>(), Vec::<String>::new(), "{} {name}", d.project.about.title);
            }
        }
    }
}
