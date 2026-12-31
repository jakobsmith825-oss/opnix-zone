//! The engine that gives a stage its mind. Each node with a script has a world of its own in
//! which the script runs: `self` is the node, and what it writes without `local` can be read and
//! called by others as `node.name` and `node:name()`.
//!
//! It is a sandbox: no files, no network, no end to memory, and no script that never ends.
//! Whatever goes wrong is said with its script and line, and the rest goes on.

use crate::{
    api::{self, V},
    debug::{self, Go, Halt, Runner, Seen, Stops, Watch},
    doc::{Shelf, Sort},
    edit::Edit,
    project::Project,
    scene::Id,
    stage::{DT, Event, Person, Stage, Told},
    value::{Value, color},
};
use glam::Vec3;
use mlua::{chunk::{ChunkMode, Compiler}, thread::ThreadStatus, Function, IntoLua, Lua, MetaMethod, MultiValue, Table, Thread, UserData, UserDataMethods, Value as L, VmState};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

/// Functions of a script that are called by themselves, besides those named like a signal:
/// name, what they are told, when.
pub const HOOKS: &[(&str, &str, &str)] = &[
    ("start", "", "Once, when the node is there. What stands in it has started before."),
    ("tick", "dt: number", "Sixty times a second. `dt` is the time that has passed. The only place where `wait` cannot be used."),
    ("preview", "", "At the desk instead of `start`, whenever something was changed: what it spawns and lays is seen in the view, as it will be when the game runs. It is only shown, never saved.\n`function preview() build() end`"),
    ("joined", "player: Player", "Somebody plays from now on. Called for everybody at the beginning too, on every node that has it."),
    ("left", "player: Player", "Somebody is gone. Called on every node that has it."),
];
/// What scripts can use besides [`crate::api`]: name, arguments, what it gives, what it does.
pub const WORDS: &[(&str, &str, &str, &str)] = &[
    ("self", "", "Node", "The node this script runs on."),
    ("wait", "seconds: number?", "", "Pauses here, while everything else goes on. Without a number, until the next step."),
    ("breathe", "", "", "For long work, inside its loop: pauses until the next step, but only if there has been enough work in this one. So\nit is done as soon as can be, and the game goes on smoothly, on a slow computer too.\n`for _, c in cells do grow(c) breathe() end`"),
    ("ask", "title: string, words: string, choices: {string}?", "(number, string, Player)", "Shows words and what one can answer, and waits until somebody has. Gives which one, counted from 1, its words, and who. Everybody else waits too.\n`if ask(\"OLD MARN\", \"WILL YOU HELP US?\", { \"YES\", \"NO\" }) == 1 then ... end`"),
    ("export", "name: string, usual: any, about: string, low: number?, high: number?", "any", "A value that is set in the inspector, for each node. It is a variable from then on.\nFor names of things say which: `export(\"drops\", \"coin\", \"What it leaves\", \"scene\")`."),
    ("signal", "name: string, about: string, ...", "", "Says that this script sends a signal, so that others see it listed. Send it with `self:send(name, ...)`."),
    ("after", "seconds: number, what: function", "", "Calls a function later, unless this node is gone by then."),
    ("every", "seconds: number, what: function", "", "Calls a function again and again, until it gives `false` or this node is gone."),
];

/// [`WORDS`]' `ask`, which is made of the rest.
const ASK: &str = r##"
local open = ...
function ask(title, words, choices)
    local box = open(tostring(title), tostring(words), table.concat(choices or { "GO ON" }, "|"))
    local index, item, who
    box:on("choose", function(i, w, p) index, item, who = i, w, p end)
    while index == nil do wait() end
    box:remove()
    return index, item, who
end
"##;

/// So long may one call take before it is stopped.
pub(crate) const PATIENCE: Duration = Duration::from_millis(250);
/// The most memory scripts can use together, in bytes.
const MOST_MEMORY: usize = 192 << 20;
/// More than this is not kept of what scripts say.
const MOST_SAID: usize = 500;

/// Something a script said, or something that went wrong in one.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// The words.
    pub text: String,
    /// Something is wrong, rather than printed.
    pub wrong: bool,
    /// The script and its line, if known.
    pub place: Option<(String, u32)>,
    /// How often in a row.
    pub times: u32,
}

impl Said {
    /// Something printed.
    pub fn plain(text: String) -> Self {
        Self { text, wrong: false, place: None, times: 1 }
    }
    /// Something wrong. Its place is read from the words of the engine: `name:12: ...`.
    pub fn error(text: &str) -> Self {
        // (What scripts hold of a node has a name of its own only in here.)
        let text = &text.trim_start_matches("runtime error: ").trim_start_matches("syntax error: ").replace(" of Handle", " of a node");
        let first = text.lines().next().unwrap_or("").to_string();
        let place = text.lines().find_map(|line| {
            let line = line.trim();
            let mut parts = line.splitn(3, ':');
            let name = parts.next()?;
            let line: u32 = parts.next()?.trim().chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?;
            (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| (name.to_string(), line))
        });
        let text = match &place {
            Some((name, line)) => first.strip_prefix(&format!("{name}:{line}:")).unwrap_or(&first).trim().to_string(),
            None => first,
        };
        Self { text, wrong: true, place, times: 1 }
    }
}

struct Sleeper {
    thread: Thread,
    who: Id,
    due: f32,
}
struct Later {
    due: f32,
    who: Id,
    remove: bool,
    what: Option<(Function, f32)>,
}
struct Glide {
    who: Id,
    what: String,
    from: Value,
    to: Value,
    gone: f32,
    seconds: f32,
    how: String,
}

/// One script on one node.
struct Mind {
    script: String,
    env: Table,
    tick: Option<Function>,
    /// The script as it was read, to put stops into.
    whole: Option<Function>,
    /// What its variables were right after it was read, to tell what has been changed since.
    first: HashMap<String, Value>,
}

/// What the functions of the engine work with.
pub struct Cx {
    /// The game.
    pub stage: RefCell<Stage>,
    /// The node whose script runs now.
    pub now: Cell<Id>,
    /// Who listens to what.
    pub hears: RefCell<HashMap<(Id, String), Vec<(Id, Function)>>>,
    /// What the game keeps, and whether it has changed since it was last written.
    pub saves: RefCell<(BTreeMap<String, Value>, bool)>,
    said: RefCell<Vec<Said>>,
    codes: RefCell<HashMap<String, Vec<u8>>>,
    shared: RefCell<HashMap<String, Table>>,
    minds: RefCell<HashMap<Id, Mind>>,
    handles: RefCell<HashMap<Id, L>>,
    faces: RefCell<HashMap<u8, (L, Table)>>,
    methods: RefCell<HashMap<&'static str, HashMap<String, Function>>>,
    sleepers: RefCell<Vec<Sleeper>>,
    laters: RefCell<Vec<Later>>,
    glides: RefCell<Vec<Glide>>,
    broken: RefCell<HashSet<Id>>,
    /// Nobody plays: only what scripts show at the desk is made.
    maker: Cell<bool>,
    /// All nodes up to this number have been given their minds.
    seen: Cell<Id>,
    clock: Cell<f32>,
    deep: Cell<u32>,
    until: Cell<Option<Instant>>,
    books: RefCell<HashMap<String, Function>>,
    /// For whoever stops it and looks around.
    pub(crate) watch: Watch,
}

/// The one that belongs to an engine.
pub fn cx(lua: &Lua) -> Rc<Cx> {
    lua.app_data_ref::<Rc<Cx>>().expect("set when the engine is made").clone()
}

/// A property's value for scripts.
pub fn told_of(lua: &Lua, v: Value) -> mlua::Result<L> {
    match v {
        Value::Flag(b) => Ok(L::Boolean(b)),
        Value::Number(n) => n.into_lua(lua),
        Value::Vec(v) => V(v).into_lua(lua),
        Value::Text(t) => t.into_lua(lua),
        Value::Points(p) => p.into_iter().map(V).collect::<Vec<_>>().into_lua(lua),
        Value::Cells(_) => Ok(L::Nil),
    }
}
/// And back, if it can be one.
pub fn value_of(v: &L) -> Option<Value> {
    Some(match v {
        L::Boolean(b) => Value::Flag(*b),
        L::Number(n) => Value::Number(*n as f32),
        L::Integer(n) => Value::Number(*n as f32),
        L::Vector(v) => Value::Vec(Vec3::new(v.x(), v.y(), v.z())),
        L::String(s) => Value::Text(s.to_string_lossy()),
        L::Table(t) => Value::Points(t.sequence_values::<L>().map(|p| match p {
            Ok(L::Vector(v)) => Some(Vec3::new(v.x(), v.y(), v.z())),
            _ => None,
        }).collect::<Option<Vec<_>>>()?),
        _ => return None,
    })
}

impl Cx {
    /// Puts down what somebody said.
    pub fn say(&self, said: Said) {
        let mut all = self.said.borrow_mut();
        if let Some(last) = all.last_mut().filter(|l| l.text == said.text && l.place == said.place && l.wrong == said.wrong) {
            last.times += 1;
        } else if all.len() < MOST_SAID {
            all.push(said);
        }
    }

    /// The one handle of a node: the same each time, so that it can be a key.
    pub fn handle(&self, lua: &Lua, id: Id) -> mlua::Result<L> {
        if let Some(h) = self.handles.borrow().get(&id) {
            return Ok(h.clone());
        }
        let h = L::UserData(lua.create_userdata(Handle(id))?);
        self.handles.borrow_mut().insert(id, h.clone());
        Ok(h)
    }
    fn face(&self, lua: &Lua, id: u8) -> mlua::Result<(L, Table)> {
        if let Some(h) = self.faces.borrow().get(&id) {
            return Ok(h.clone());
        }
        let h = (L::UserData(lua.create_userdata(Face(id))?), lua.create_table()?);
        self.faces.borrow_mut().insert(id, h.clone());
        Ok(h)
    }
    /// The one handle of a player.
    pub fn player(&self, lua: &Lua, id: u8) -> mlua::Result<L> {
        self.face(lua, id).map(|f| f.0)
    }

    /// What was given to a player.
    pub(crate) fn face_vars(&self, lua: &Lua, id: u8) -> mlua::Result<Table> {
        self.face(lua, id).map(|f| f.1)
    }
    /// Whether this is a script of the project.
    pub(crate) fn knows(&self, script: &str) -> bool {
        self.codes.borrow().contains_key(script)
    }
    /// Whether a script runs now.
    pub(crate) fn runs(&self) -> bool {
        self.deep.get() > 0
    }
    /// Whatever runs has so long from now on.
    pub(crate) fn patient(&self, time: Duration) {
        self.until.set(Some(Instant::now() + time));
    }

    /// Runs something as a node, with an end to patience.
    pub(crate) fn within<T>(&self, who: Id, f: impl FnOnce() -> T) -> T {
        let (was, deep) = (self.now.replace(who), self.deep.get());
        if deep == 0 {
            self.patient(PATIENCE);
        }
        self.deep.set(deep + 1);
        let out = f();
        self.deep.set(deep);
        self.now.set(was);
        out
    }
    fn trouble(&self, e: &mlua::Error) {
        if self.watch.over.get() {
            return;
        }
        let mut text = e.to_string();
        if text.contains("attempt to yield") {
            text = text.replace("attempt to yield across metamethod/C-call boundary", "`wait` cannot be used in tick. Put what takes time into a function and start it with run(name)").replace("attempt to yield from outside a coroutine", "`wait` cannot be used in tick");
        }
        self.say(Said::error(&text));
    }

    /// Runs a function beside everything else: it may wait. Gives its results if it is done.
    pub fn launch(&self, lua: &Lua, who: Id, what: Function, args: MultiValue) -> Option<MultiValue> {
        if self.watch.over.get() {
            return None;
        }
        let mut args = args;
        let made = if self.watch.on.get() {
            args.push_front(L::Function(what.clone()));
            self.watch.thread(lua, &what)
        } else {
            lua.create_thread(what)
        };
        let thread = match made {
            Ok(t) => t,
            Err(e) => {
                self.trouble(&e);
                return None;
            }
        };
        self.go_on(who, thread, args)
    }
    fn go_on(&self, who: Id, thread: Thread, args: MultiValue) -> Option<MultiValue> {
        match self.within(who, || if self.watch.on.get() { self.watch.along(who, &thread, || thread.resume::<MultiValue>(args)) } else { thread.resume::<MultiValue>(args) }) {
            Ok(out) if thread.status() == ThreadStatus::Resumable => {
                let pause = out.front().and_then(value_of).map_or(0.0, |v| v.number());
                self.sleepers.borrow_mut().push(Sleeper { thread, who, due: self.clock.get() + pause.max(0.0) });
                None
            }
            Ok(out) => Some(out),
            Err(e) => {
                self.trouble(&e);
                None
            }
        }
    }
    /// Calls a function that may not wait.
    fn at_once(&self, lua: &Lua, who: Id, what: &Function, args: impl mlua::IntoLuaMulti) -> mlua::Result<()> {
        if self.watch.over.get() {
            return Ok(());
        }
        let args = args.into_lua_multi(lua)?;
        self.within(who, || if self.watch.on.get() { self.watch.call(lua, who, what, args).map(|_| ()) } else { what.call::<()>(args) })
    }
    /// Does something later: takes the node away, or calls a function, again and again if a time is given.
    pub fn later(&self, seconds: f32, who: Id, remove: bool, what: Option<(Function, f32)>) {
        self.laters.borrow_mut().push(Later { due: self.clock.get() + seconds.max(0.0), who, remove, what });
    }
    /// Changes something of a node bit by bit.
    pub fn glide(&self, who: Id, what: String, from: Value, to: Value, seconds: f32, how: String) {
        let mut all = self.glides.borrow_mut();
        all.retain(|g| !(g.who == who && g.what == what));
        all.push(Glide { who, what, from, to, gone: 0.0, seconds: seconds.max(DT), how });
    }

    /// The functions of a script that belongs to no node.
    pub fn library(&self, lua: &Lua, name: &str) -> mlua::Result<Table> {
        if let Some(t) = self.shared.borrow().get(name) {
            return Ok(t.clone());
        }
        let code = self.codes.borrow().get(name).cloned().ok_or_else(|| mlua::Error::runtime(format!("there is no script {name:?} that works")))?;
        let env = self.env(lua)?;
        self.shared.borrow_mut().insert(name.into(), env.clone());
        let whole = lua.load(code).set_name(format!("={name}")).set_mode(ChunkMode::Binary).set_environment(env.clone()).into_function()?;
        if self.watch.on.get() {
            self.watch.mark(lua, name, &whole);
            self.books.borrow_mut().insert(name.into(), whole.clone());
        }
        self.at_once(lua, self.now.get(), &whole, ())?;
        Ok(env)
    }
    fn env(&self, lua: &Lua) -> mlua::Result<Table> {
        let env = lua.create_table()?;
        let meta = lua.create_table()?;
        meta.set("__index", lua.globals())?;
        env.set_metatable(Some(meta))?;
        Ok(env)
    }
    /// The variables of a node, made if it has none yet.
    pub(crate) fn vars(&self, lua: &Lua, id: Id) -> mlua::Result<Table> {
        if let Some(m) = self.minds.borrow().get(&id) {
            return Ok(m.env.clone());
        }
        let env = self.env(lua)?;
        self.minds.borrow_mut().insert(id, Mind { script: String::new(), env: env.clone(), tick: None, whole: None, first: HashMap::new() });
        Ok(env)
    }

    /// Reads a node's script, which makes its functions and variables.
    fn wake(&self, lua: &Lua, id: Id, keep: Option<&Mind>) {
        let Some(script) = self.stage.borrow().lives.get(&id).map(|l| l.node.script.clone()).filter(|s| !s.is_empty()) else { return };
        self.broken.borrow_mut().remove(&id);
        let Some(code) = self.codes.borrow().get(&script).cloned() else {
            if !self.stage.borrow().project.scripts.contains_key(&script) {
                self.say(Said::error(&format!("there is no script {script:?}")));
            }
            return;
        };
        let made = (|| {
            let env = self.env(lua)?;
            env.raw_set("self", self.handle(lua, id)?)?;
            // (There already while it is read, for `export` and whoever it calls.)
            let whole = lua.load(code).set_name(format!("={script}")).set_mode(ChunkMode::Binary).set_environment(env.clone()).into_function()?;
            let kept = self.watch.on.get().then(|| whole.clone());
            if kept.is_some() {
                self.watch.mark(lua, &script, &whole);
            }
            self.minds.borrow_mut().insert(id, Mind { script: script.clone(), env: env.clone(), tick: None, whole: kept.clone(), first: HashMap::new() });
            self.at_once(lua, id, &whole, ())?;
            let first = env.pairs::<String, L>().flatten().filter_map(|(k, v)| Some((k, value_of(&v)?))).collect();
            if let Some(old) = keep {
                for (k, v) in old.env.pairs::<String, L>().flatten() {
                    let told = value_of(&v);
                    let changed = !matches!(v, L::Function(_)) && (told.is_none() || old.first.get(&k) != told.as_ref());
                    if changed && k != "self" && !env.raw_get::<L>(k.as_str())?.is_function() {
                        env.raw_set(k, v)?;
                    }
                }
            }
            let tick = env.raw_get::<Option<Function>>("tick").ok().flatten();
            self.minds.borrow_mut().insert(id, Mind { script: script.clone(), env, tick, whole: kept, first });
            Ok::<_, mlua::Error>(())
        })();
        if let Err(e) = made {
            self.trouble(&e);
        }
    }

    /// Gives every new node its mind, then starts them: what stands in a node before the node.
    pub fn born(&self, lua: &Lua) {
        let from = self.seen.get();
        let new: Vec<(Id, Id)> = self.stage.borrow().lives.range(from + 1..).map(|(id, l)| (*id, l.node.parent)).collect();
        let Some(last) = new.last() else { return };
        self.seen.set(last.0);
        // (Before anybody asks what is where.)
        self.stage.borrow_mut().solidify();
        for (id, _) in &new {
            self.wake(lua, *id, None);
        }
        // Upside down it is parents last; and among brothers the first is first.
        let mut kids: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut tops = Vec::new();
        for (id, parent) in &new {
            if *parent > from { kids.entry(*parent).or_default().push(*id) } else { tops.push(*id) }
        }
        fn down(id: Id, kids: &HashMap<Id, Vec<Id>>, out: &mut Vec<Id>) {
            kids.get(&id).into_iter().flatten().for_each(|k| down(*k, kids, out));
            out.push(id);
        }
        let mut order = Vec::new();
        tops.iter().for_each(|t| down(*t, &kids, &mut order));
        for id in order {
            self.call(lua, id, if self.maker.get() { crate::preview::HOOK } else { "start" }, MultiValue::new());
        }
    }

    /// Calls a function of a node's script, if it has it.
    fn call(&self, lua: &Lua, id: Id, name: &str, args: MultiValue) {
        let f = self.minds.borrow().get(&id).and_then(|m| m.env.raw_get::<L>(name).ok());
        if let Some(L::Function(f)) = f {
            self.launch(lua, id, f, args);
        }
    }
    /// Something happened to a node: its own function of that name, and whoever listens.
    pub fn dispatch(&self, lua: &Lua, id: Id, signal: &str, args: MultiValue) {
        if self.deep.get() > 60 {
            return self.say(Said::error(&format!("{signal} is sent again while it is being told, without end")));
        }
        self.call(lua, id, signal, args.clone());
        let ears = self.hears.borrow().get(&(id, signal.to_string())).cloned().unwrap_or_default();
        for (who, f) in ears {
            if who == 0 || self.stage.borrow().lives.contains_key(&who) {
                self.launch(lua, who, f, args.clone());
            }
        }
    }
    /// The same for everybody who has it.
    fn everybody(&self, lua: &Lua, name: &str, args: MultiValue) {
        let ids: Vec<Id> = self.stage.borrow().lives.keys().copied().collect();
        ids.into_iter().for_each(|id| self.call(lua, id, name, args.clone()));
    }

    /// What a variable written in a label is: of the node, of one it stands in, or of its player.
    fn look_up(&self, stage: &Stage, id: Id, name: &str) -> Option<Value> {
        let minds = self.minds.borrow();
        let owner = stage.lives.get(&id)?.owner;
        let mut at = id;
        while let Some(l) = stage.lives.get(&at) {
            if let Some(v) = minds.get(&at).and_then(|m| value_of(&m.env.raw_get::<L>(name).ok()?)) {
                return Some(v);
            }
            // (A node without a script has what was given to it at the desk.)
            if let Some(v) = l.node.vars.get(name) {
                return Some(v.clone());
            }
            if at != id && l.node.kind.prop(name).is_some() {
                return Some(l.node.get(name));
            }
            at = l.node.parent;
        }
        let faces = self.faces.borrow();
        value_of(&faces.get(&owner?)?.1.raw_get::<L>(name).ok()?)
    }
    /// Writes into labels and bars what their variables are now.
    fn labels(&self) {
        use crate::kinds::Kind;
        let mut new: Vec<(Id, Option<String>)> = Vec::new();
        let stage = self.stage.borrow();
        for (id, l) in [Kind::Label, Kind::Bar, Kind::Picture, Kind::Words, Kind::Button, Kind::Switch, Kind::Slider, Kind::Slots, Kind::Dial].into_iter().flat_map(|k| stage.of(k)).filter_map(|id| Some((id, stage.lives.get(id)?))) {
            let shown = match l.node.kind {
                Kind::Label | Kind::Words | Kind::Button | Kind::Switch | Kind::Slider | Kind::Slots => {
                    let text = l.node.word(if l.node.kind == Kind::Slots { "items" } else { "text" });
                    text.contains('{').then(|| Stage::fill(text, |name| self.look_up(&stage, *id, name)))
                }
                k => {
                    let name = l.node.text(if matches!(k, Kind::Bar | Kind::Dial) { "shows" } else { "times" });
                    (!name.is_empty() && name.parse::<f32>().is_err()).then(|| self.look_up(&stage, *id, &name).map_or_else(|| "0".into(), |v| v.number().to_string()))
                }
            };
            if shown != l.shown {
                new.push((*id, shown));
            }
        }
        drop(stage);
        let mut stage = self.stage.borrow_mut();
        for (id, shown) in new {
            if let Some(l) = stage.lives.get_mut(&id) {
                l.shown = shown;
            }
        }
    }
}

/// Sets anything of a node, as `node.name = value` does.
fn set_any(lua: &Lua, cx: &Cx, id: Id, name: &str, value: L) -> mlua::Result<()> {
    if api::set_field(lua, cx, id, name, &value)? {
        return Ok(());
    }
    let kind = cx.stage.borrow().lives[&id].node.kind;
    if let Some(prop) = kind.prop(name) {
        let told = value_of(&value);
        let good = told.is_some_and(|v| cx.stage.borrow_mut().set(id, name, v));
        return if good { Ok(()) } else { Err(mlua::Error::runtime(format!("{name} of a {} is a {}, not {}", kind.facts().name, prop.sort.word(), value.to_string().unwrap_or_default()))) };
    }
    if cx.methods.borrow()["Node"].contains_key(name) {
        return Err(mlua::Error::runtime(format!("{name} is a function every node has; choose another name")));
    }
    cx.vars(lua, id)?.raw_set(name, value)
}

/// Reads anything of a node, as `node.name` does.
fn get_any(lua: &Lua, cx: &Cx, id: Id, name: &str) -> mlua::Result<L> {
    let kind = cx.stage.borrow().lives.get(&id).map(|l| l.node.kind);
    // `lift.on` is whether it goes, `lift:on("arrive", f)` listens to it: the colon says which.
    let called = debug::asked_by_colon();
    if called || kind.is_none_or(|k| k.prop(name).is_none()) {
        let methods = cx.methods.borrow();
        if let Some(f) = methods["Node"].get(name).or_else(|| methods.get(kind?.facts().name)?.get(name)) {
            return Ok(L::Function(f.clone()));
        }
    }
    if let Some(v) = api::field(lua, cx, id, name)? {
        return Ok(v);
    }
    if kind.is_some_and(|k| k.prop(name).is_some()) {
        let v = cx.stage.borrow().lives[&id].node.get(name);
        return told_of(lua, v);
    }
    let v = cx.minds.borrow().get(&id).map(|m| m.env.raw_get::<L>(name)).transpose()?;
    match v {
        // A function of its script: `node:hurt(5)` calls it as that node, without the node itself.
        Some(L::Function(f)) => lua.create_function(move |lua, mut args: MultiValue| {
            if args.front().and_then(|a| a.as_userdata()?.borrow::<Handle>().ok().map(|n| n.0 == id)) == Some(true) {
                args.pop_front();
            }
            // (On its own: it may `wait`, and then the one who called goes on without it.)
            Ok(crate::script::cx(lua).launch(lua, id, f.clone(), args).unwrap_or_default())
        }).map(L::Function),
        Some(v) if !v.is_nil() => Ok(v),
        _ => {
            let v = cx.stage.borrow().lives.get(&id).and_then(|l| l.node.vars.get(name).cloned());
            // (What a model can do can be asked of whatever has one in it, too.)
            let of_model = || cx.methods.borrow().get("Model")?.get(name).cloned().filter(|_| cx.stage.borrow().model_in(id).is_some());
            match v {
                Some(v) => told_of(lua, v),
                None => Ok(of_model().map_or(L::Nil, L::Function)),
            }
        }
    }
}

/// What stands for a node inside the engine.
pub struct Handle(pub Id);
/// What stands for a player.
pub struct Face(pub u8);

impl UserData for Handle {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, name: String| get_any(lua, &cx(lua), this.0, &name));
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (name, value): (String, L)| set_any(lua, &cx(lua), this.0, &name, value));
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            let cx = cx(lua);
            let s = cx.stage.borrow();
            Ok(s.lives.get(&this.0).map_or_else(|| "a node that is gone".into(), |l| format!("{} ({})", l.node.name, l.node.kind.facts().name)))
        });
    }
}

impl UserData for Face {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, this, name: String| {
            let cx = cx(lua);
            if let Some(f) = cx.methods.borrow()["Player"].get(&name) {
                return Ok(L::Function(f.clone()));
            }
            match api::player_field(lua, &cx, this.0, &name)? {
                Some(v) => Ok(v),
                None => cx.face(lua, this.0)?.1.raw_get(name),
            }
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, this, (name, value): (String, L)| {
            let cx = cx(lua);
            if api::set_player_field(lua, &cx, this.0, &name, &value)? { Ok(()) } else { cx.face(lua, this.0)?.1.raw_set(name, value) }
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| Ok(cx(lua).stage.borrow().person(this.0).map_or_else(|| "a player who is gone".into(), |p| p.name.clone())));
    }
}

/// How far something has come that goes from 0 to 1.
fn ease(how: &str, k: f32) -> f32 {
    match how {
        "in" => k * k * k,
        "out" => 1.0 - (1.0 - k).powi(3),
        "straight" => k,
        "bounce" => {
            // A ball that lands: each time half as long, a quarter as high.
            let (n, d) = (7.5625, 2.75);
            if k < 1.0 / d { n * k * k } else if k < 2.0 / d { n * (k - 1.5 / d).powi(2) + 0.75 } else if k < 2.5 / d { n * (k - 2.25 / d).powi(2) + 0.9375 } else { n * (k - 2.625 / d).powi(2) + 0.984_375 }
        }
        "spring" if k < 1.0 => 1.0 - (-6.0 * k).exp() * (14.0 * k).cos(),
        "spring" => 1.0,
        _ => k * k * (3.0 - 2.0 * k),
    }
}

/// A game with its scripts: open a scene and step.
pub struct Engine {
    heart: Heart,
    /// The stack it runs on while somebody watches.
    runner: Option<Runner>,
}

/// The engine itself, without the stack it runs on.
#[derive(Clone)]
pub(crate) struct Heart {
    pub lua: Lua,
    pub cx: Rc<Cx>,
}

impl Drop for Engine {
    fn drop(&mut self) {
        debug::finish(&self.heart, &mut self.runner);
    }
}

impl Engine {
    /// One for a project. `saves` is what the game kept before.
    pub fn new(project: Arc<Project>, seed: u64, saves: BTreeMap<String, Value>) -> Self {
        Self { heart: Heart::new(project, seed, saves, false), runner: None }
    }
    /// One that can be stopped and looked into: at these lines, and where something goes wrong. It
    /// is a little slower.
    pub fn watched(project: Arc<Project>, seed: u64, saves: BTreeMap<String, Value>, stops: &Stops) -> Self {
        let engine = Self { heart: Heart::new(project, seed, saves, true), runner: None };
        engine.set_stops(stops);
        engine
    }
    /// Does something with it; while it stands still, only when it goes on again.
    fn perform(&mut self, job: impl FnOnce(&Heart) + 'static) {
        debug::perform(&self.heart, &mut self.runner, Box::new(job));
    }

    /// What it stands still at, if it does. Then nothing goes on until [`Self::go`]; what is asked
    /// of it meanwhile is done after that, and steps are left out.
    pub fn halted(&self) -> Option<Rc<Halt>> {
        self.heart.cx.watch.halted()
    }
    /// Goes on from there.
    pub fn go(&mut self, how: Go) {
        debug::go(&self.heart, &mut self.runner, how);
    }
    /// Stops at the next line of any script.
    pub fn halt_next(&self) {
        self.heart.cx.watch.ask(&self.heart.lua);
    }
    /// Where it stops from now on.
    pub fn set_stops(&self, stops: &Stops) {
        let cx = &self.heart.cx;
        let mut wholes: Vec<(String, Function)> = cx.minds.borrow().values().filter_map(|m| Some((m.script.clone(), m.whole.clone()?))).collect();
        wholes.extend(cx.books.borrow().iter().map(|(n, f)| (n.clone(), f.clone())));
        cx.watch.stops(&self.heart.lua, stops, &wholes);
    }
    /// Whether it stops where something goes wrong. It does unless told otherwise.
    pub fn stop_at_errors(&self, on: bool) {
        self.heart.cx.watch.at_errors(on);
    }
    /// The variables of one of the frames it stands still in: those of the function, those around
    /// it, then the node's.
    pub fn seen(&self, frame: usize) -> Vec<Seen> {
        let Some(h) = self.halted() else { return Vec::new() };
        h.frames.get(frame).map_or_else(Vec::new, |f| debug::variables(&self.heart.lua, &self.heart.cx, f))
    }
    /// What is inside one of these.
    pub fn inside(&self, of: &Seen) -> Vec<Seen> {
        debug::inside(&self.heart.lua, &self.heart.cx, of)
    }
    /// What some words of Luau are in one of the frames, as if they stood there. `hp = 5` changes
    /// it.
    pub fn answer(&self, frame: usize, words: &str) -> Result<Seen, String> {
        let h = self.halted().ok_or("the game does not stand still")?;
        let f = h.frames.get(frame).ok_or("there is no such function")?;
        debug::answer(&self.heart.lua, &self.heart.cx, f, words)
    }

    /// The game itself. Not to be held while the engine steps.
    pub fn stage(&self) -> std::cell::Ref<'_, Stage> {
        self.heart.cx.stage.borrow()
    }
    /// The same, to be changed.
    pub fn stage_mut(&self) -> std::cell::RefMut<'_, Stage> {
        self.heart.cx.stage.borrow_mut()
    }
    /// What scripts said since the last time.
    pub fn said(&self) -> Vec<Said> {
        std::mem::take(&mut *self.heart.cx.said.borrow_mut())
    }
    /// What is to be kept, if it has changed.
    pub fn to_save(&self) -> Option<BTreeMap<String, Value>> {
        let mut saves = self.heart.cx.saves.borrow_mut();
        std::mem::take(&mut saves.1).then(|| saves.0.clone())
    }

    /// Begins a scene.
    pub fn open(&mut self, scene: &str) {
        let scene = scene.to_string();
        self.perform(move |h| h.open(&scene));
    }
    /// Somebody plays from now on.
    pub fn join(&mut self, person: Person) {
        self.perform(move |h| h.join(person));
    }
    /// Somebody is gone.
    pub fn leave(&mut self, person: u8) {
        self.perform(move |h| h.leave(person));
    }
    /// What somebody's hands do from now on.
    pub fn hands(&mut self, person: u8, mut hands: crate::stage::Hands) {
        // (They may come from another machine, and with them anything.)
        let whole = |v: f32| if v.is_finite() { v } else { 0.0 };
        hands.step = glam::Vec2::new(whole(hands.step.x), whole(hands.step.y)).clamp_length_max(1.0);
        (hands.yaw, hands.pitch) = (whole(hands.yaw), whole(hands.pitch).clamp(-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2));
        hands.mouse = hands.mouse.filter(|(from, way)| from.is_finite() && way.is_finite());
        if let Some(p) = self.stage_mut().person_mut(person) {
            p.hands = hands;
        }
    }
    /// Somebody chose something from a node with `Choices`.
    pub fn choose(&mut self, node: Id, index: usize, person: u8) {
        self.perform(move |h| h.choose(node, index, person));
    }
    /// Somebody did something with a widget in a `Menu`: a switch, a slider or a field is like
    /// this now, that tab or slot was chosen (counted from 1), a button was pressed, or the menu left.
    pub fn handle(&mut self, node: Id, value: Value, person: u8) {
        self.perform(move |h| h.handle(node, &value, person));
    }
    /// One step of the game, for the host. None is made while it stands still.
    pub fn step(&mut self) {
        if self.halted().is_none() {
            self.perform(Heart::step);
        }
    }
    /// The project has been changed while it runs: scripts are read again and keep their
    /// variables, properties change at once. New nodes come with the next start.
    pub fn renew(&mut self, project: Arc<Project>, edits: &[Edit]) {
        let edits = edits.to_vec();
        self.perform(move |h| h.renew(project, &edits));
    }

    /// The variables of a node, for whoever looks on.
    pub fn variables(&self, id: Id) -> Vec<(String, String)> {
        let minds = self.heart.cx.minds.borrow();
        let Some(m) = minds.get(&id) else { return Vec::new() };
        let mut all: Vec<(String, String)> = m.env.pairs::<String, L>().flatten().filter(|(k, v)| k != "self" && !v.is_function()).map(|(k, v)| (k, match value_of(&v) {
            Some(Value::Vec(v)) => format!("{:.2}, {:.2}, {:.2}", v.x, v.y, v.z),
            Some(Value::Number(n)) => crate::value::tidy(n),
            _ => v.to_string().unwrap_or_default(),
        })).collect();
        all.sort();
        all
    }

    /// Runs a line in the game as it is, as if it stood in the script of a node: to try things out.
    pub fn run(&mut self, node: Id, line: &str) -> Result<String, String> {
        let out = Rc::new(RefCell::new(Err("it stands still; that is done when it goes on".to_string())));
        let (put, line) = (out.clone(), line.to_string());
        self.perform(move |h| {
            let done = h.run(node, &line);
            *put.borrow_mut() = done;
        });
        out.replace(Ok(String::new()))
    }
}

impl Heart {
    fn new(project: Arc<Project>, seed: u64, saves: BTreeMap<String, Value>, watched: bool) -> Self {
        let lua = Lua::new();
        let cx = Rc::new(Cx {
            stage: RefCell::new(Stage::new(project, seed)), now: Cell::new(0), hears: RefCell::default(), saves: RefCell::new((saves, false)), said: RefCell::default(), codes: RefCell::default(), shared: RefCell::default(),
            minds: RefCell::default(), handles: RefCell::default(), faces: RefCell::default(), methods: RefCell::default(), sleepers: RefCell::default(), laters: RefCell::default(), glides: RefCell::default(),
            broken: RefCell::default(), maker: Cell::new(false), seen: Cell::new(0), clock: Cell::new(0.0), deep: Cell::new(0), until: Cell::new(None), books: RefCell::default(), watch: Watch::default(),
        });
        lua.set_app_data(cx.clone());
        if let Err(e) = Self::furnish(&lua, &cx) {
            cx.trouble(&e);
        }
        if watched && let Err(e) = debug::equip(&lua, &cx.watch) {
            cx.watch.on.set(false);
            cx.trouble(&e);
        }
        let heart = Self { lua, cx };
        heart.compile(|_| true);
        heart
    }

    /// One in which nobody plays: see [`crate::preview`].
    pub(crate) fn maker(project: Arc<Project>) -> Self {
        let heart = Self::new(project, 1, BTreeMap::new(), false);
        heart.cx.maker.set(true);
        heart
    }
    /// Opens a scene and lets its scripts begin to build. Gives the last number of a node that was
    /// there before.
    pub(crate) fn begin_preview(&self, scene: &str) -> Id {
        self.open(scene);
        self.cx.stage.borrow().built()
    }
    /// Whether something still builds. What happens again and again does not count.
    pub(crate) fn busy(&self) -> bool {
        let cx = &self.cx;
        !cx.sleepers.borrow().is_empty() || !cx.glides.borrow().is_empty() || cx.laters.borrow().iter().any(|l| l.what.as_ref().is_none_or(|w| w.1 <= 0.0))
    }
    /// So much time goes by for it, without physics.
    pub(crate) fn go_on_preview(&self) {
        self.cx.clock.set(self.cx.clock.get() + DT);
        self.due(DT);
        self.cx.born(&self.lua);
        self.happen();
    }
    /// What has become of it.
    pub(crate) fn end_preview(self) -> (Stage, Vec<Said>) {
        self.cx.labels();
        let project = self.cx.stage.borrow().project.clone();
        let mut stage = self.cx.stage.replace(Stage::new(project, 1));
        stage.finish_filling(true);
        (stage, self.cx.said.take())
    }

    /// Puts in everything scripts can use.
    fn furnish(lua: &Lua, cx: &Rc<Cx>) -> mlua::Result<()> {
        let globals = lua.globals();
        for gone in ["require", "loadstring", "getfenv", "setfenv", "collectgarbage", "gcinfo", "newproxy", "print"] {
            globals.raw_set(gone, L::Nil)?;
        }
        let vectors = lua.create_table()?;
        for made in api::all() {
            let f = (made.make)(lua)?;
            let (home, name) = (made.deed.home, made.deed.name);
            match home {
                "" => globals.raw_set(name, f)?,
                "vector" => vectors.raw_set(name, f)?,
                _ if made.deed.method => {
                    cx.methods.borrow_mut().entry(home).or_default().insert(name.into(), f);
                }
                _ => {
                    let table = match globals.raw_get::<L>(home)? {
                        L::Table(t) => t,
                        _ => {
                            let t = lua.create_table()?;
                            globals.raw_set(home, &t)?;
                            t
                        }
                    };
                    table.raw_set(name, f)?;
                }
            }
        }
        debug::tell_colons(lua, Handle(0))?;
        let meta = lua.create_table()?;
        // (`self.at.y` in one go is looked up as if it were the name of a library, and then a
        // vector does not know its own numbers. So they are told here once more.)
        meta.set("__index", lua.create_function(move |_, (v, name): (mlua::Vector, mlua::LuaString)| Ok(match name.as_bytes().as_ref() {
            b"x" => L::Number(v.x() as f64),
            b"y" => L::Number(v.y() as f64),
            b"z" => L::Number(v.z() as f64),
            _ => vectors.raw_get::<L>(name)?,
        }))?)?;
        lua.set_type_metatable::<mlua::Vector>(Some(meta));
        lua.load("function wait(seconds) return coroutine.yield(seconds or 0) end").set_name("=wait").exec()?;
        // So much of a step of 1/60 second long work may take.
        const SHARE: Duration = Duration::from_millis(7);
        let c = Rc::downgrade(cx);
        let tired = lua.create_function(move |_, ()| Ok(c.upgrade().and_then(|c| c.until.get()).is_none_or(|end| end.saturating_duration_since(Instant::now()) + SHARE < PATIENCE)))?;
        lua.load("local tired = ... function breathe() if tired() then coroutine.yield(0) end end").set_name("=wait").call::<()>(tired)?;
        let open = lua.create_function(|lua, (title, words, items): (String, String, String)| {
            let cx = crate::script::cx(lua);
            let mut s = cx.stage.borrow_mut();
            let top = s.top;
            let node = crate::scene::Node::new(crate::kinds::Kind::Choices, "Ask").with("anchor", "bottom").with("offset", Vec3::new(0.0, -46.0, 0.0)).with("title", title).with("words", words).with("items", items);
            let id = s.plant(node, top, ("".into(), 0), None);
            drop(s);
            api::NodeRef(id).into_lua(lua)
        })?;
        lua.load(ASK).set_name("=ask").call::<()>(open)?;
        globals.raw_set("export", lua.create_function(|lua, (name, usual, _about): (String, L, Option<String>)| {
            let cx = crate::script::cx(lua);
            let id = cx.now.get();
            // Others would read the engine's own instead.
            let taken = api::FIELDS.iter().any(|f| f.name == name) || api::READ_ONLY.iter().any(|f| f.0 == name) || cx.stage.borrow().lives.get(&id).is_some_and(|l| l.node.kind.prop(&name).is_some());
            if taken {
                return Err(mlua::Error::runtime(format!("every node like this has a `{name}` already: choose another name to export")));
            }
            let set = cx.stage.borrow().lives.get(&id).and_then(|l| l.node.vars.get(&name).cloned());
            let v = match set {
                // A color's name is as good as the color.
                Some(Value::Text(t)) if usual.is_vector() => color(&t).map_or(Ok(usual), |c| V(c).into_lua(lua))?,
                Some(v) => told_of(lua, v)?,
                None => usual,
            };
            cx.vars(lua, id)?.raw_set(name, v.clone())?;
            Ok(v)
        })?)?;
        globals.raw_set("signal", lua.create_function(|_, _: MultiValue| Ok(()))?)?;
        globals.raw_set("after", lua.create_function(|lua, (seconds, what): (f32, Function)| {
            let cx = crate::script::cx(lua);
            cx.later(seconds, cx.now.get(), false, Some((what, 0.0)));
            Ok(())
        })?)?;
        globals.raw_set("every", lua.create_function(|lua, (seconds, what): (f32, Function)| {
            let cx = crate::script::cx(lua);
            cx.later(seconds, cx.now.get(), false, Some((what, seconds.max(DT))));
            Ok(())
        })?)?;
        lua.sandbox(true)?;
        lua.set_memory_limit(MOST_MEMORY)?;
        lua.set_interrupt(|lua| {
            let cx = crate::script::cx(lua);
            if cx.deep.get() > 0 && cx.until.get().is_some_and(|t| Instant::now() > t) {
                let place = (0..3).find_map(|level| lua.inspect_stack(level, |d| Some(format!("{}:{}:", d.source().short_src?, d.current_line()?))).flatten()).unwrap_or_default();
                return Err(mlua::Error::runtime(format!("{place} this never ends, so it was stopped. Is there a loop without `wait` in it?")));
            }
            Ok(VmState::Continue)
        });
        Ok(())
    }

    fn compile(&self, which: impl Fn(&str) -> bool) {
        let compiler = if self.cx.watch.on.get() { debug::compiler() } else { Compiler::new().set_optimization_level(1).set_debug_level(1).set_mutable_globals(["self"]) };
        let project = self.cx.stage.borrow().project.clone();
        self.cx.codes.borrow_mut().retain(|name, _| project.scripts.contains_key(name));
        for (name, text) in project.scripts.iter().filter(|(n, _)| which(n)) {
            self.cx.shared.borrow_mut().remove(name);
            match check(name, text) {
                None => {
                    if let Ok(code) = compiler.compile(text) {
                        self.cx.codes.borrow_mut().insert(name.clone(), code);
                    }
                }
                Some(said) => {
                    self.cx.codes.borrow_mut().remove(name);
                    self.cx.say(said);
                }
            }
        }
    }

    /// Begins a scene.
    fn open(&self, scene: &str) {
        let cx = &self.cx;
        for list in [&cx.minds as &dyn Clear, &cx.handles, &cx.hears, &cx.sleepers, &cx.laters, &cx.glides, &cx.broken] {
            list.clear();
        }
        cx.seen.set(0);
        cx.clock.set(0.0);
        // Bots belong to the scene that made them.
        let bots: Vec<u8> = cx.stage.borrow().people.iter().filter(|p| p.bot).map(|p| p.id).collect();
        bots.into_iter().for_each(|b| cx.stage.borrow_mut().leave(b));
        cx.stage.borrow_mut().open(scene);
        cx.born(&self.lua);
        let people: Vec<u8> = cx.stage.borrow().people.iter().map(|p| p.id).collect();
        for p in people {
            self.greet("joined", p);
        }
        self.happen();
        cx.labels();
    }
    fn greet(&self, name: &str, person: u8) {
        if let Ok(p) = self.cx.player(&self.lua, person) {
            self.cx.everybody(&self.lua, name, MultiValue::from_vec(vec![p]));
        }
    }
    /// Somebody plays from now on.
    fn join(&self, person: Person) {
        let id = person.id;
        self.cx.stage.borrow_mut().join(person);
        if self.cx.stage.borrow().top != 0 {
            self.cx.born(&self.lua);
            self.greet("joined", id);
            // What is on their screen is right from the first picture on, not only when time goes.
            self.cx.labels();
        }
    }
    /// Somebody is gone.
    fn leave(&self, person: u8) {
        self.greet("left", person);
        self.cx.stage.borrow_mut().leave(person);
        self.cx.faces.borrow_mut().remove(&person);
    }
    /// Somebody chose something from a node with `Choices`.
    fn choose(&self, node: Id, index: usize, person: u8) {
        let mut stage = self.cx.stage.borrow_mut();
        let Some(l) = stage.lives.get(&node).filter(|l| l.node.on("open")) else { return };
        let items = l.node.text("items");
        let Some(item) = items.split('|').nth(index).map(|s| s.trim().to_string()) else { return };
        stage.set(node, "open", false.into());
        stage.signal(node, "choose", vec![Told::Value((index as f32 + 1.0).into()), Told::Value(item.into()), Told::Person(person)]);
        drop(stage);
        self.happen();
    }

    /// Somebody did something with a widget. It may come from anybody: nothing is believed.
    fn handle(&self, node: Id, value: &Value, person: u8) {
        use crate::kinds::Kind;
        let mut stage = self.cx.stage.borrow_mut();
        // Only what is in a menu that is open, or lies on the screen by itself to be clicked, and not another player's.
        let mut at = Some(node);
        let mut menu = None;
        while let Some(l) = at.and_then(|a| stage.lives.get(&a)) {
            if l.owner.is_some_and(|o| o != person) || l.node.hidden {
                return;
            }
            if menu.is_none() && l.node.kind == Kind::Menu && l.node.on("open") {
                menu = at;
            }
            at = Some(l.node.parent);
        }
        let mut up = stage.lives.get(&node).map(|l| l.node.parent);
        let shut = std::iter::from_fn(|| { let l = stage.lives.get(&up?)?; up = Some(l.node.parent); Some(l) }).any(|l| l.node.kind == Kind::Menu && !l.node.on("open"));
        let alone = |l: &crate::stage::Live| !shut && (l.node.kind == Kind::Button || l.node.kind == Kind::Slots && l.node.on("quick"));
        let Some(n) = stage.lives.get(&node).filter(|l| menu.is_some() || alone(l)).map(|l| l.node.clone()) else { return };
        let who = Told::Person(person);
        let entry = |items: &str, i: usize| items.split('|').nth(i.wrapping_sub(1)).map(|s| s.trim().to_string());
        match n.kind {
            Kind::Button if n.on("on") => {
                stage.signal(node, "press", vec![who]);
                match n.word("does") {
                    "go" if stage.project.scenes.contains_key(n.word("scene")) => stage.go_to = Some(n.text("scene")),
                    "again" => stage.go_to = Some(stage.scene.clone()),
                    "open" => {
                        if let Some(m) = stage.near(node, n.word("menu")) {
                            stage.set(m, "open", true.into());
                        }
                    }
                    "shut" => {
                        if let Some(m) = menu {
                            stage.set(m, "open", false.into());
                            stage.signal(m, "closed", vec![Told::Person(person)]);
                        }
                    }
                    _ => {}
                }
            }
            Kind::Menu if n.on("back") => {
                stage.set(node, "open", false.into());
                stage.signal(node, "closed", vec![who]);
            }
            Kind::Switch => {
                let on = *value == Value::Flag(true);
                stage.set(node, "on", on.into());
                stage.signal(node, "change", vec![Told::Value(on.into()), who]);
            }
            Kind::Slider => {
                let (low, high, step) = (n.number("low"), n.number("high"), n.number("step").max(1e-4));
                let v = (low + ((value.number() - low) / step).round() * step).clamp(low.min(high), high.max(low));
                stage.set(node, "value", v.into());
                stage.signal(node, "change", vec![Told::Value(v.into()), who]);
            }
            Kind::Field => {
                let text: String = value.text().chars().filter(|c| !c.is_control()).take(n.number("most") as usize).collect();
                stage.set(node, "value", text.clone().into());
                stage.signal(node, "change", vec![Told::Value(text.into()), who]);
            }
            Kind::Tabs => {
                let i = value.number().max(0.0) as usize;
                let Some(item) = entry(&n.text("items"), i) else { return };
                stage.set(node, "at", (i as f32).into());
                stage.signal(node, "choose", vec![Told::Value((i as f32).into()), Told::Value(item.into()), who]);
            }
            Kind::Slots => {
                // (Below nothing: it is only looked at.)
                let i = value.number().abs() as usize;
                if i == 0 || i > n.number("many") as usize {
                    return;
                }
                if menu.is_none() && value.number() > 0.0 {
                    stage.set(node, "at", (i as f32).into());
                }
                let items = stage.lives.get(&node).and_then(|l| l.shown.clone()).unwrap_or_else(|| n.text("items"));
                let item = entry(&items, i).unwrap_or_default();
                let item = item.split('*').next().unwrap_or_default().trim().trim_start_matches('-').trim().to_string();
                stage.signal(node, if value.number() < 0.0 { "look" } else { "choose" }, vec![Told::Value((i as f32).into()), Told::Value(item.into()), who]);
            }
            _ => return,
        }
        drop(stage);
        self.happen();
    }

    /// One step of the game, for the host.
    fn step(&self) {
        let (cx, lua) = (&self.cx, &self.lua);
        let (held, pace) = {
            let s = cx.stage.borrow();
            (s.waiting || s.ended.is_some(), s.pace)
        };
        if !held {
            let dt = DT * pace.clamp(0.0, 4.0);
            cx.clock.set(cx.clock.get() + dt);
            self.due(dt);
            let mut ticks: Vec<(Id, Function)> = cx.minds.borrow().iter().filter_map(|(id, m)| Some((*id, m.tick.clone()?))).filter(|(id, _)| !cx.broken.borrow().contains(id)).collect();
            ticks.sort_by_key(|t| t.0);
            for (id, tick) in ticks {
                if !cx.stage.borrow().lives.contains_key(&id) {
                    continue;
                }
                if let Err(e) = cx.at_once(lua, id, &tick, dt) {
                    cx.trouble(&e);
                    cx.broken.borrow_mut().insert(id);
                }
            }
        }
        cx.stage.borrow_mut().step();
        cx.born(lua);
        self.happen();
        cx.labels();
        let mut stage = cx.stage.borrow_mut();
        for p in &mut stage.people {
            p.before = p.hands;
        }
        // Who is gone is forgotten.
        let lives = &stage.lives;
        if cx.handles.borrow().len() + cx.minds.borrow().len() > lives.len() / 2 {
            cx.minds.borrow_mut().retain(|id, _| lives.contains_key(id));
            cx.handles.borrow_mut().retain(|id, _| lives.contains_key(id));
            cx.hears.borrow_mut().retain(|(id, _), ears| {
                ears.retain(|(who, _)| *who == 0 || lives.contains_key(who));
                lives.contains_key(id) && !ears.is_empty()
            });
        }
        let to = stage.go_to.take();
        drop(stage);
        if let Some(to) = to {
            self.open(&to);
        }
    }

    /// Whatever waited until now.
    fn due(&self, dt: f32) {
        let (cx, lua, now) = (&self.cx, &self.lua, self.cx.clock.get());
        let there = |id: Id| id == 0 || cx.stage.borrow().lives.contains_key(&id);
        let mut glides = std::mem::take(&mut *cx.glides.borrow_mut());
        glides.retain_mut(|g| {
            if !there(g.who) {
                return false;
            }
            g.gone += dt;
            let k = ease(&g.how, (g.gone / g.seconds).min(1.0));
            let v = match (&g.from, &g.to) {
                (Value::Number(a), Value::Number(b)) => Value::Number(a + (b - a) * k),
                (a, b) => Value::Vec(a.vec().lerp(b.vec(), k)),
            };
            if let Err(e) = told_of(lua, v).and_then(|v| set_any(lua, cx, g.who, &g.what, v)) {
                cx.trouble(&e);
                return false;
            }
            g.gone < g.seconds
        });
        cx.glides.borrow_mut().extend(glides);
        let ready: Vec<Sleeper> = cx.sleepers.borrow_mut().extract_if(.., |s| s.due <= now).collect();
        for s in ready.into_iter().filter(|s| there(s.who)) {
            cx.go_on(s.who, s.thread, MultiValue::new());
        }
        let ready: Vec<Later> = cx.laters.borrow_mut().extract_if(.., |l| l.due <= now).collect();
        for l in ready.into_iter().filter(|l| there(l.who)) {
            if l.remove {
                cx.stage.borrow_mut().remove(l.who);
            }
            if let Some((what, again)) = l.what {
                let out = cx.launch(lua, l.who, what.clone(), MultiValue::new());
                if again > 0.0 && !matches!(out.as_ref().and_then(|o| o.front()), Some(L::Boolean(false))) {
                    cx.laters.borrow_mut().push(Later { due: (l.due + again).max(now - again), who: l.who, remove: false, what: Some((what, again)) });
                }
            }
        }
    }

    /// Tells scripts what happened, and what happens because of that.
    fn happen(&self) {
        const MOST: usize = 5000;
        for _ in 0..MOST {
            let Some(Event { to, name, args }) = self.cx.stage.borrow_mut().events.pop_front() else { return };
            if name == "#remove" {
                self.cx.stage.borrow_mut().remove(to);
                continue;
            }
            if self.cx.maker.get() || !self.cx.stage.borrow().lives.contains_key(&to) {
                continue;
            }
            let args = args.into_iter().filter_map(|a| api::told(&self.lua, a).ok()).collect();
            self.cx.dispatch(&self.lua, to, &name, args);
            self.cx.born(&self.lua);
        }
        self.cx.say(Said::error("one thing leads to another without end"));
        self.cx.stage.borrow_mut().events.clear();
    }

    /// The project has been changed while it runs: scripts are read again and keep their
    /// variables, properties change at once. New nodes come with the next start.
    fn renew(&self, project: Arc<Project>, edits: &[Edit]) {
        let was = std::mem::replace(&mut self.cx.stage.borrow_mut().project, project.clone());
        for e in edits {
            let Edit::Node { scene, node, .. } = e else { continue };
            let old = was.scenes.get(scene).and_then(|s| s.node(node.id)).cloned();
            let Some(old) = old else { continue };
            // It itself, and what stands on top of a scene also wherever that scene is put in.
            let top = node.parent == 0;
            let placed = |l: &crate::stage::Live| top && project.scenes.get(&*l.from.0).and_then(|s| s.node(l.from.1)).is_some_and(|n| n.kind == crate::kinds::Kind::Scene && n.word("scene") == scene.as_str());
            let live: Vec<(Id, bool)> = self.cx.stage.borrow().lives.iter().filter_map(|(id, l)| if *l.from.0 == **scene && l.from.1 == node.id { Some((*id, true)) } else { placed(l).then_some((*id, false)) }).collect();
            for (id, itself) in live {
                let mut stage = self.cx.stage.borrow_mut();
                for p in node.kind.props().filter(|p| node.kind != crate::kinds::Kind::Scene && node.get(p.name) != old.get(p.name)) {
                    stage.set(id, p.name, node.get(p.name));
                }
                if node.place != old.place && old.parent != 0 {
                    stage.place(id, node.place);
                }
                if itself && let Some(l) = stage.lives.get_mut(&id) {
                    l.node.hidden = node.hidden;
                    l.node.vars.clone_from(&node.vars);
                }
                drop(stage);
                if itself && let Some(m) = self.cx.minds.borrow().get(&id) {
                    for (k, v) in node.vars.iter().filter(|(k, v)| old.vars.get(*k) != Some(v)) {
                        if let Ok(v) = told_of(&self.lua, v.clone()) {
                            let _ = m.env.raw_set(k.as_str(), v);
                        }
                    }
                }
            }
        }
        let changed: HashSet<String> = project.scripts.iter().filter(|(n, t)| was.scripts.get(*n) != Some(t)).map(|(n, _)| n.clone()).collect();
        if changed.is_empty() {
            return;
        }
        // (What still runs of the old ones has other lines.)
        let old: Vec<(String, Function)> = self.cx.minds.borrow().values().filter(|m| changed.contains(&m.script)).filter_map(|m| Some((m.script.clone(), m.whole.clone()?))).collect();
        old.iter().for_each(|(name, f)| self.cx.watch.unmark(&self.lua, name, f));
        self.cx.watch.forget(&changed);
        self.cx.books.borrow_mut().retain(|n, _| !changed.contains(n));
        self.compile(|n| changed.contains(n));
        let minds: Vec<Id> = self.cx.stage.borrow().lives.iter().filter(|(_, l)| changed.contains(&l.node.script)).map(|(id, _)| *id).collect();
        for id in minds {
            // (One that did not work before starts now.)
            let old = self.cx.minds.borrow_mut().remove(&id).filter(|m| !m.script.is_empty());
            let first = old.is_none();
            self.cx.wake(&self.lua, id, old.as_ref());
            if first {
                self.cx.call(&self.lua, id, "start", MultiValue::new());
            } else if let Some(old) = old.filter(|_| !self.cx.minds.borrow().contains_key(&id)) {
                self.cx.minds.borrow_mut().insert(id, old);
            }
        }
    }

    /// Runs a line in the game as it is, as if it stood in the script of a node: to try things out.
    fn run(&self, node: Id, line: &str) -> Result<String, String> {
        let cx = &self.cx;
        let id = if node == 0 { cx.stage.borrow().top } else { node };
        let out = (|| {
            let env = cx.vars(&self.lua, id)?;
            if env.raw_get::<L>("self")?.is_nil() {
                env.raw_set("self", cx.handle(&self.lua, id)?)?;
            }
            // An expression says what it is.
            let ask = self.lua.load(format!("return {line}")).set_name("=line").set_environment(env.clone()).into_function();
            let f = match ask {
                Ok(f) => f,
                Err(_) => self.lua.load(line).set_name("=line").set_environment(env).into_function()?,
            };
            cx.within(id, || f.call::<MultiValue>(()))
        })();
        cx.born(&self.lua);
        self.happen();
        out.map(|v| v.iter().map(|v| v.to_string().unwrap_or_default()).collect::<Vec<_>>().join(" ")).map_err(|e: mlua::Error| Said::error(&e.to_string()).text)
    }
}

/// Anything that can be emptied.
trait Clear {
    fn clear(&self);
}
impl<K, W> Clear for RefCell<HashMap<K, W>> {
    fn clear(&self) {
        self.borrow_mut().clear();
    }
}
impl<K> Clear for RefCell<HashSet<K>> {
    fn clear(&self) {
        self.borrow_mut().clear();
    }
}
impl<K> Clear for RefCell<Vec<K>> {
    fn clear(&self) {
        self.borrow_mut().clear();
    }
}

/// Every name a script can use without making it first: functions, libraries, what Luau brings.
pub fn globals() -> &'static std::collections::BTreeSet<String> {
    static ALL: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let heart = Heart::new(Arc::new(Project::default()), 0, BTreeMap::new(), false);
        let mut out: std::collections::BTreeSet<String> = ["self".to_string()].into();
        // (Behind the sandbox the engine's own are one table further back.)
        let mut at = Some(heart.lua.globals());
        while let Some(t) = at {
            out.extend(t.pairs::<L, L>().flatten().filter_map(|(k, _)| k.as_string().map(|s| s.to_string_lossy())));
            at = t.metatable().and_then(|m| m.raw_get::<Option<Table>>("__index").ok().flatten());
        }
        out
    })
}

/// What is wrong with how a script is written, if anything: the first thing, with its line.
pub fn check(name: &str, text: &str) -> Option<Said> {
    let lua = Lua::new();
    let e = lua.load(text).set_name(format!("={name}")).into_function().err()?;
    Some(Said::error(&e.to_string()))
}

// ---- What a script says about itself --------------------------------------------------------------

/// A value a script asks for in the inspector.
#[derive(Clone, Debug, PartialEq)]
pub struct Export {
    /// Its name.
    pub name: String,
    /// What it is for.
    pub about: String,
    /// What it can hold.
    pub sort: Sort,
    /// What it is unless somebody changes it.
    pub usual: Value,
}

/// What can be read from a script without running it. It works while the script is half written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// The `---` lines at its top.
    pub about: String,
    /// What it asks for in the inspector.
    pub exports: Vec<Export>,
    /// What it sends: name, what is told with it, when.
    pub signals: Vec<(String, String, String)>,
    /// Its functions: name, arguments, the `---` lines above. And the line it is on.
    pub functions: Vec<(String, String, String, usize)>,
    /// The same of its `local` functions, which nobody else can call.
    pub helpers: Vec<(String, String, String, usize)>,
}

/// Reads them.
pub fn facts(text: &str) -> Facts {
    let mut out = Facts::default();
    let mut above: Vec<&str> = Vec::new();
    let mut top = true;
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if let Some(words) = t.strip_prefix("---") {
            above.push(words.trim());
            continue;
        }
        if top && !above.is_empty() && !t.starts_with("function") && !t.starts_with("local function") {
            out.about = above.join("\n");
            above.clear();
        }
        top &= t.is_empty() && out.about.is_empty();
        // `local x = export(...)` is an export too.
        if let Some(at) = line.find("export(").filter(|a| *a == 0 || line[..*a].trim_end().ends_with('=')) {
            let args = parts(&line[at + 7..]);
            if let (Some(name), Some(usual)) = (args.first().and_then(|a| quoted(a)), args.get(1)) {
                let about = args.get(2).and_then(|a| quoted(a)).unwrap_or_default();
                let kind = args.get(3).and_then(|a| quoted(a));
                let range = (args.get(3).and_then(|a| a.parse::<f32>().ok()), args.get(4).and_then(|a| a.parse::<f32>().ok()));
                if let Some((usual, sort)) = literal(usual, kind.as_deref(), range) {
                    out.exports.push(Export { name, about, sort, usual });
                }
            }
        } else if let Some(rest) = t.strip_prefix("signal(") {
            let args = parts(rest);
            if let Some(name) = args.first().and_then(|a| quoted(a)) {
                out.signals.push((name, args.iter().skip(2).filter_map(|a| quoted(a)).collect::<Vec<_>>().join(", "), args.get(1).and_then(|a| quoted(a)).unwrap_or_default()));
            }
        } else if let Some(rest) = line.strip_prefix("local ").unwrap_or(line).strip_prefix("function ")
            && let Some((name, rest)) = rest.split_once('(')
        {
            let list = if line.starts_with("local ") { &mut out.helpers } else { &mut out.functions };
            list.push((name.trim().into(), rest.split(')').next().unwrap_or("").trim().into(), above.join("\n"), n + 1));
        }
        if !t.is_empty() {
            above.clear();
        }
    }
    out
}

/// The arguments of a call up to its `)`.
fn parts(text: &str) -> Vec<String> {
    let (mut out, mut now, mut deep, mut quote) = (Vec::new(), String::new(), 0, None);
    for c in text.chars() {
        match (quote, c) {
            (Some(q), c) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(' | '{' | '[') => deep += 1,
            (None, ')') if deep == 0 => break,
            (None, ')' | '}' | ']') => deep -= 1,
            (None, ',') if deep == 0 => {
                out.push(std::mem::take(&mut now).trim().to_string());
                continue;
            }
            _ => {}
        }
        now.push(c);
    }
    out.push(now.trim().to_string());
    out
}
fn quoted(text: &str) -> Option<String> {
    let q = text.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    Some(text.strip_prefix(q)?.strip_suffix(q)?.to_string())
}
fn literal(text: &str, kind: Option<&str>, range: (Option<f32>, Option<f32>)) -> Option<(Value, Sort)> {
    if let Some(t) = quoted(text) {
        let sort = match kind {
            Some("node") => Sort::Node,
            Some("color") => return Some((Value::Vec(color(&t)?), Sort::Color)),
            Some(k) => Shelf::ALL.iter().find(|s| s.one() == k).map_or(Sort::Text, |s| Sort::Of(*s)),
            None => Sort::Text,
        };
        return Some((Value::Text(t), sort));
    }
    if text == "true" || text == "false" {
        return Some((Value::Flag(text == "true"), Sort::Flag));
    }
    if let Some(inner) = text.strip_prefix("color(") {
        return Some((Value::Vec(color(&quoted(inner.strip_suffix(')')?.trim())?)?), Sort::Color));
    }
    if let Some(inner) = text.strip_prefix("vec(") {
        let n: Vec<f32> = inner.strip_suffix(')')?.split(',').map(|n| n.trim().parse().unwrap_or(0.0)).collect();
        return Some((Value::Vec(Vec3::new(n.first().copied().unwrap_or(0.0), n.get(1).copied().unwrap_or(0.0), n.get(2).copied().unwrap_or(0.0))), Sort::Vec));
    }
    let n: f32 = text.parse().ok()?;
    let (lo, hi) = (range.0.unwrap_or(if n < 0.0 { n * 10.0 } else { 0.0 }), range.1.unwrap_or((n.abs() * 10.0).max(10.0)));
    let step = if n.fract() == 0.0 && hi - lo > 20.0 { 1.0 } else if hi - lo > 5.0 { 0.1 } else { 0.01 };
    Some((Value::Number(n), Sort::Number(lo, hi.max(lo), step)))
}
