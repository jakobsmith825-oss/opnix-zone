//! The manual, made from the same entries the program runs on: every kind of node with its
//! properties and signals, every function, and what a script can hold. Hovering, F1, the HELP
//! tab, completion while typing and `docs/gos-engine` are all views of [`entries`].

use crate::{api, assets, doc::{Prop, Shelf, Sort}, kinds::{Group, Kind}, guide, script, value::Value};
use std::{fmt::Write, sync::OnceLock};

/// What an entry is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A kind of node.
    Kind,
    /// A property of one.
    Property,
    /// Something that happens to one.
    Signal,
    /// A function.
    Function,
    /// Something every node or player has.
    Field,
    /// A function the engine calls, if a script has it.
    Hook,
    /// A word of the language's own.
    Luau,
}

/// Everything there is to say of one thing.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What it is about.
    pub what: What,
    /// Whose it is: `world`, `Node`, `Player`, a kind; empty for what stands alone.
    pub home: String,
    /// Its name.
    pub name: String,
    /// How it is written.
    pub line: String,
    /// What it does.
    pub about: String,
}

impl Entry {
    /// Its first line.
    pub fn brief(&self) -> &str {
        self.about.lines().next().unwrap_or("").trim()
    }
}

/// The most useful of what Luau itself brings: how it is written, and what it does.
const LUAU: &[(&str, &str)] = &[
    ("math.sin(x: number): number", "A wave between -1 and 1. A whole round is 2 * math.pi."),
    ("math.cos(x: number): number", "The same wave, a quarter of a round ahead."),
    ("math.abs(x: number): number", "Without its minus."),
    ("math.min(a: number, b: number): number", "The smallest."),
    ("math.max(a: number, b: number): number", "The largest."),
    ("math.clamp(x: number, low: number, high: number): number", "The nearest between low and high."),
    ("math.floor(x: number): number", "The next whole number down."),
    ("math.ceil(x: number): number", "The next whole number up."),
    ("math.round(x: number): number", "The nearest whole number."),
    ("math.sqrt(x: number): number", "What times itself is this."),
    ("math.sign(x: number): number", "-1, 0 or 1."),
    ("math.atan2(y: number, x: number): number", "The angle to a point, in radians."),
    ("math.rad(degrees: number): number", "Radians from degrees."),
    ("math.deg(radians: number): number", "Degrees from radians."),
    ("math.pi", "Half a round, in radians."),
    ("math.huge", "More than any number."),
    ("table.insert(list: table, thing: any)", "Puts something at the end of a list."),
    ("table.remove(list: table, place: number?): any", "Takes the last, or the one at a place, out of a list and gives it."),
    ("table.sort(list: table, before: function?)", "Puts a list in order. `before(a, b)` says whether a comes first."),
    ("table.find(list: table, thing: any): number?", "Where in a list something is."),
    ("table.clear(list: table)", "Empties it."),
    ("table.concat(list: table, between: string): string", "All of a list's words as one."),
    ("string.format(how: string, ...any): string", "Words with numbers in them: `string.format(\"%d:%02d\", 3, 7)` is 3:07."),
    ("string.upper(text: string): string", "IN CAPITALS."),
    ("string.sub(text: string, from: number, to: number): string", "A part of it."),
    ("tostring(thing: any): string", "Anything as words."),
    ("tonumber(text: string): number?", "Words as a number."),
    ("ipairs(list: table)", "`for i, thing in ipairs(list) do` goes through a list."),
    ("pairs(table: table)", "`for name, thing in pairs(t) do` goes through everything in a table."),
    ("typeof(thing: any): string", "What something is: \"number\", \"string\", \"vector\"..."),
    ("print(...any)", "Writes to the OUTPUT under the view. Nobody who plays sees it."),
];

/// All of them. Made once.
pub fn entries() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        let mut put = |what, home: &str, name: &str, line: String, about: &str| out.push(Entry { what, home: home.into(), name: name.into(), line, about: about.into() });
        for (name, args, about) in script::HOOKS {
            put(What::Hook, "", name, format!("function {name}({args})"), about);
        }
        for (name, args, gives, about) in script::WORDS {
            let call = if args.is_empty() { name.to_string() } else { format!("{name}({args})") };
            put(What::Function, "", name, if gives.is_empty() { call } else { format!("{call}: {gives}") }, about);
        }
        for made in api::all() {
            let d = made.deed;
            put(What::Function, d.home, d.name, d.line(), d.about);
        }
        for p in api::FIELDS {
            put(What::Field, "Node", p.name, format!("node.{}: {}", p.name, p.sort.word()), p.about);
        }
        for (name, gives, about) in api::READ_ONLY {
            put(What::Field, "Node", name, format!("node.{name}: {gives}"), &format!("{about} Can only be read."));
        }
        for (name, gives, about) in api::PLAYER_FIELDS {
            put(What::Field, "Player", name, format!("player.{name}: {gives}"), about);
        }
        for kind in Kind::ALL {
            let f = kind.facts();
            put(What::Kind, "", f.name, f.name.into(), f.about);
            for p in kind.props() {
                put(What::Property, f.name, p.name, format!("{}.{}: {}", f.name.to_lowercase(), p.name, p.sort.word()), p.about);
            }
            for s in f.signals {
                let args = s.args.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ");
                put(What::Signal, f.name, s.name, format!("function {}({args})", s.name), s.about);
            }
        }
        for (line, about) in LUAU {
            let call = line.split(['(', ' ']).next().unwrap_or(line);
            let (home, name) = call.split_once('.').unwrap_or(("", call));
            put(What::Luau, home, name, (*line).into(), about);
        }
        out
    })
}

/// Everything called that, the most general first. `world.ray` asks for one of a home.
pub fn find(word: &str) -> Vec<&'static Entry> {
    let (home, name) = word.rsplit_once(['.', ':']).unwrap_or(("", word));
    let all = entries().iter().filter(|e| e.name == name);
    let own: Vec<_> = all.clone().filter(|e| !home.is_empty() && e.home.eq_ignore_ascii_case(home)).collect();
    if own.is_empty() { all.collect() } else { own }
}

/// The page something is explained on, and its name on that page if it is only a part of it. Pages
/// are the chapters of the [`guide`], every kind of node, every home of functions, and
/// "Everywhere" for what stands alone. A kind is found by its name in Godot as well.
pub fn place(word: &str) -> Option<(String, Option<String>)> {
    if let Some(c) = guide::chapter(word) {
        return Some((c.title.into(), None));
    }
    if word == EVERYWHERE || Kind::named(word).is_some() || entries().iter().any(|e| e.home == word) {
        return Some((word.into(), None));
    }
    if let Some(e) = find(word).first() {
        return Some((if e.home.is_empty() { EVERYWHERE.into() } else { e.home.clone() }, Some(e.name.clone())));
    }
    let godot = |k: &&Kind| k.facts().godot.split([' ', '/', ',']).any(|w| w.eq_ignore_ascii_case(word) && w.len() > 3);
    Kind::ALL.iter().find(godot).map(|k| (k.facts().name.into(), None))
}

/// The page of what stands alone.
pub const EVERYWHERE: &str = "Everywhere";

/// The names of the homes that are written with a dot.
pub fn libraries() -> Vec<&'static str> {
    let mut out: Vec<&str> = entries().iter().filter(|e| matches!(e.what, What::Function | What::Luau) && e.line.starts_with(&format!("{}.", e.home)) && !e.home.is_empty()).map(|e| e.home.as_str()).collect();
    out.dedup();
    out.sort();
    out.dedup();
    out
}

fn shown(v: &Value) -> String {
    match v {
        Value::Flag(f) => f.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Vec(v) => format!("{}, {}, {}", v.x, v.y, v.z),
        Value::Text(t) if t.is_empty() => "none".into(),
        Value::Text(t) => format!("\"{t}\""),
        _ => "none".into(),
    }
}
/// Safe between the lines of a table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}
fn table(out: &mut String, props: impl Iterator<Item = &'static Prop>) {
    out.push_str("| Property | Holds | Usually | |\n|---|---|---|---|\n");
    for p in props {
        let range = if let Sort::Number(lo, hi, _) = p.sort { format!("number, {lo} to {hi}") } else { p.sort.word() };
        let usual = if p.sort == Sort::Color { oz_hex(&p.usual()) } else { shown(&p.usual()) };
        let _ = writeln!(out, "| `{}` | {} | {} | {} |", p.name, cell(&range), cell(&usual), cell(p.about));
    }
    out.push('\n');
}
fn oz_hex(v: &Value) -> String {
    format!("`{}`", crate::value::hex(v.vec()))
}
fn anchor(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// The guide as a file.
fn told(made: &str) -> String {
    let mut s = format!("{made}# Guide\n\nThe same as under Help in gos-engine; there every word leads on.\n");
    for part in guide::Part::ALL {
        let _ = writeln!(s, "\n**{}**\n", part.title());
        for c in guide::CHAPTERS.iter().filter(|c| c.part == part) {
            let _ = writeln!(s, "* [{}](#{}) - {}", c.title, anchor(&c.title.replace(',', "")), c.brief);
        }
    }
    for c in guide::CHAPTERS {
        let _ = writeln!(s, "\n## {}\n\n*{}.*\n", c.title, c.brief);
        let mut list = false;
        for l in c.text.lines() {
            let point = l.starts_with("- ");
            if point && !list {
                s.push('\n');
            }
            list = point;
            match l.strip_prefix("# ") {
                Some(h) => { let _ = writeln!(s, "\n### {h}\n"); }
                None if point => { let _ = writeln!(s, "{l}"); }
                None => { let _ = writeln!(s, "{l}\n"); }
            }
        }
        if c.title == guide::GODOT {
            s.push_str("\n| In Godot | Here |\n|---|---|\n");
            let kinds = Kind::ALL.iter().map(|k| (k.facts().godot, k.facts().name)).filter(|k| !k.0.is_empty());
            for (godot, ours) in kinds.chain(guide::GODOT_WORDS.iter().copied()) {
                let _ = writeln!(s, "| {godot} | `{ours}` |");
            }
        }
        if !c.code.is_empty() {
            let _ = writeln!(s, "\nOn a `{}`:\n\n```lua\n{}```", c.on.facts().name, c.code);
        }
    }
    s
}

/// The written manual: files and what is in them.
pub fn pages() -> Vec<(&'static str, String)> {
    const MADE: &str = "<!-- Made by `cargo run -p gos-engine -- docs` from the code. Change the code, not this. -->\n\n";
    let mut out = Vec::new();

    let mut s = format!("{MADE}# gos-engine: the manual\n\n* [Guide](guide.md): first steps, the workspaces, and how things are done\n* [Nodes](nodes.md): every kind, its properties and what it signals\n* [Scripts](scripts.md): every function\n* [Workshop](workshop.md): models, sprites, sounds, songs and tiles\n* [`gos.d.luau`](gos.d.luau): the same as types, for editors that know Luau\n\n## Kinds of nodes\n\n");
    for g in Group::ALL {
        let _ = writeln!(s, "**{}**\n", g.title());
        for k in Kind::ALL.iter().filter(|k| k.facts().group == g) {
            let f = k.facts();
            let _ = writeln!(s, "* [{}](nodes.md#{}) - {}", f.name, anchor(f.name), f.about.lines().next().unwrap_or(""));
        }
        s.push('\n');
    }
    out.push(("README.md", s));
    out.push(("guide.md", told(MADE)));

    let mut s = format!("{MADE}# Nodes\n\nA scene is a tree of these. Scripts read and change every property by its name: `lamp.power = 400`.\n\n## What every node has\n\n| | Holds | |\n|---|---|---|\n");
    for e in entries().iter().filter(|e| e.what == What::Field && e.home == "Node") {
        let _ = writeln!(s, "| `{}` | {} | {} |", e.name, cell(e.line.split_once(": ").map_or("", |l| l.1)), cell(&e.about));
    }
    s.push('\n');
    for k in Kind::ALL {
        let f = k.facts();
        let godot = if f.godot.is_empty() { String::new() } else { format!("\n\n*In Godot: {}.*", f.godot) };
        let _ = writeln!(s, "## {}\n\n{}{godot}\n", f.name, f.about);
        if k.props().next().is_some() {
            table(&mut s, k.props());
        }
        if !f.signals.is_empty() {
            s.push_str("A function of one of these names in its script is called when it happens; others listen with `node:on(\"name\", function)`.\n\n");
            for e in entries().iter().filter(|e| e.what == What::Signal && e.home == f.name) {
                let _ = writeln!(s, "* `{}` - {}", e.line.trim_start_matches("function "), e.about.replace('\n', " "));
            }
            s.push('\n');
        }
    }
    out.push(("nodes.md", s));

    let mut s = format!("{MADE}# Scripts\n\nScripts are [Luau](https://luau.org): Lua with types, `+=` and vectors. Each node that runs one has its own. A variable without `local` belongs to the node: others read it as `node.name`, and a `Label` shows it with `{{name}}`.\n\n```lua\n--- A door that opens for whoever has the key.\nlocal high = export(\"high\", 3, \"How far it goes up, in metres.\")\n\nfunction enter(who)\n    if who.player.key then\n        sound.play(\"power\", self.at)\n        self:tween(\"at\", self.at + vec(0, high, 0), 0.6)\n    end\nend\n```\n\n## Called by the engine\n\n");
    for e in entries().iter().filter(|e| e.what == What::Hook) {
        let _ = writeln!(s, "* `{}` - {}", e.line, e.about);
    }
    let mut homes: Vec<&str> = Vec::new();
    for e in entries().iter().filter(|e| e.what == What::Function) {
        if !homes.contains(&e.home.as_str()) {
            homes.push(&e.home);
        }
    }
    for h in homes {
        let title = if h.is_empty() { "Everywhere" } else { h };
        let _ = writeln!(s, "\n## {title}\n");
        for e in entries().iter().filter(|e| e.what == What::Function && e.home == h) {
            let _ = writeln!(s, "**`{}`**  \n{}\n", e.line, e.about.replace('\n', "  \n"));
        }
        if h == "Player" {
            for e in entries().iter().filter(|e| e.what == What::Field && e.home == h) {
                let _ = writeln!(s, "* `{}` - {}", e.line, e.about);
            }
        }
    }
    s.push_str("\n## From Luau itself\n\n");
    for e in entries().iter().filter(|e| e.what == What::Luau) {
        let _ = writeln!(s, "* `{}` - {}", e.line, e.about);
    }
    out.push(("scripts.md", s));

    let mut s = format!("{MADE}# The workshop\n\nWhat is made besides nodes. Each is one readable file in the project's folder: ");
    s.push_str(&Shelf::ALL.map(|f| format!("`{}/`", f.folder())).join(", "));
    let list = |of: &[&str]| of.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(", ");
    let _ = writeln!(s, ".\n\n## Models\n\nPieces: {}. Made of: {}.\n\nA model can be flat (PAPER): its pieces lie in layers and are seen from the side. A `sheet` is a piece with a sprite on it, cut out along its pixels, and a key of a movement can change which picture of the sprite is seen. PUPPET, where sprites are drawn, makes a flat model of what is drawn apart.\n\n## Sprites\n\nPixels are written as letters, `{}`, one for each color; a dot is nothing.\n\n## Sounds\n\nA sound is up to a few layers, each with these. To begin with: {}.\n", assets::Form::ALL.map(|f| format!("{f:?}").to_lowercase()).join(", "), list(assets::SURFACES), assets::INKS, list(&assets::PRESETS));
    table(&mut s, assets::TONE.iter());
    let _ = writeln!(s, "## Songs\n\nEight bars of eighth notes: `1` to `7`, `a` to `g` an octave up, `-` holds, `.` rests.\n\n* Scales: {}\n* Voices: {}\n* Drums: {}\n* Under it all: {}\n\n## Tiles\n\nForms: {}.", list(&assets::SCALES), list(&assets::LEADS), list(&assets::BEATS), list(&assets::PADS), assets::Lay::ALL.map(|f| format!("{f:?}").to_lowercase()).join(", "));
    out.push(("workshop.md", s));

    out.push(("gos.d.luau", types()));
    out
}

/// A type as Luau's own checker writes it.
fn luau(word: &str) -> String {
    if let Some(inner) = word.strip_suffix('?') {
        return format!("{}?", luau(inner));
    }
    if let Some(inner) = word.strip_prefix("...") {
        return format!("...{}", luau(inner));
    }
    match word {
        "color" => "(vector | string)".into(),
        "function" => "(...any) -> ...any".into(),
        "table" => "{ [any]: any }".into(),
        "cells" => "any".into(),
        w if w.starts_with("name of") => "string".into(),
        w if w.starts_with('{') => format!("{{ {} }}", luau(w.trim_matches(['{', '}']))),
        w if w.contains(" | ") => format!("({w})"),
        w => w.into(),
    }
}
/// `(a: x, b: y?): z` as a function's type.
fn signature(line: &str, method: Option<&str>) -> String {
    let (args, gives) = line.split_once('(').and_then(|l| l.1.rsplit_once(')')).unwrap_or(("", ""));
    let mut all: Vec<String> = method.map(|m| format!("self: {m}")).into_iter().collect();
    for a in args.split(", ").filter(|a| !a.is_empty()) {
        all.push(a.split_once(": ").map_or(luau(a), |(n, t)| {
            let t = luau(t);
            // (A function that may be left out needs its brackets.)
            format!("{n}: {}", if t.starts_with("(...any)") && t.ends_with('?') { format!("({})?", t.trim_end_matches('?')) } else { t })
        }));
    }
    let gives = gives.strip_prefix(": ").map_or("()".into(), luau);
    format!("({}) -> {gives}", all.join(", "))
}

/// The same as types: for luau-lsp and other editors.
pub fn types() -> String {
    let mut s = String::from("-- Made by `cargo run -p gos-engine -- docs` from the code. For editors that know Luau.\n\n");
    let doc = |s: &mut String, pad: &str, about: &str| about.lines().for_each(|l| { let _ = writeln!(s, "{pad}--- {}", l.trim()); });
    for home in ["Player", "Node"] {
        let _ = writeln!(s, "declare class {home}");
        for e in entries().iter().filter(|e| e.what == What::Field && e.home == home) {
            doc(&mut s, "    ", &e.about);
            let _ = writeln!(s, "    {}: {}", e.name, luau(e.line.split_once(": ").map_or("any", |l| l.1)));
        }
        // (What only walkers, zones and grids do is a node's too: nobody declares which kind they hold.)
        let of_node = |h: &str| home == "Node" && ["Walker", "Zone", "Grid"].contains(&h);
        for e in entries().iter().filter(|e| e.what == What::Function && (e.home == home || of_node(&e.home))) {
            doc(&mut s, "    ", &e.about);
            let _ = writeln!(s, "    {}: {}", e.name, signature(&e.line, Some(home)));
        }
        s.push_str("    [string]: any\nend\n\n");
    }
    for h in libraries().into_iter().filter(|h| entries().iter().any(|e| e.what == What::Function && e.home == *h)) {
        let _ = writeln!(s, "declare {h}: {{");
        for e in entries().iter().filter(|e| e.what == What::Function && e.home == h) {
            doc(&mut s, "    ", &e.about);
            let _ = writeln!(s, "    {}: {},", e.name, signature(&e.line, None));
        }
        s.push_str("}\n\n");
    }
    for e in entries().iter().filter(|e| e.what == What::Function && e.home.is_empty()) {
        doc(&mut s, "", &e.about);
        let _ = writeln!(s, "declare {}: {}", e.name, if e.line.contains('(') { signature(&e.line, None) } else { "Node".into() });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_goes_unexplained() {
        for e in entries() {
            assert!(e.about.len() > 3 && !e.line.is_empty(), "{e:?}");
        }
        assert!(!find("world.ray").is_empty() && !find("Walker").is_empty());
    }

    #[test]
    fn the_written_manual_is_what_the_code_says() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/gos-engine");
        for (file, text) in pages() {
            let there = std::fs::read_to_string(folder.join(file)).unwrap_or_default();
            assert!(there == text, "docs/gos-engine/{file} is behind: run `cargo run -p gos-engine -- docs`");
        }
    }
}
