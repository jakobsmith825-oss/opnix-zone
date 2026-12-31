//! Stopping a game in the middle of a line and looking around in it: where to stop, going on line
//! by line, who called whom, and what everything is right there.
//!
//! The engine runs on a stack of its own while somebody watches. When a line is reached that is to
//! be stopped at, that stack is left as it is and whoever asked for the step goes on: the picture,
//! the desk, friends. Later it is entered again, right where it was left.

use crate::{
    api, kinds::Kind,
    scene::Id,
    script::{Cx, Face, Handle, Heart, PATIENCE, Said, value_of},
    value::{Value, tidy},
};
use corosensei::{Coroutine, CoroutineResult, Yielder, stack::DefaultStack};
use mlua::{Function, Lua, MultiValue, Table, Thread, Value as L, ffi::{self, lua_State}, thread::ThreadStatus};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, VecDeque},
    ffi::{CStr, c_int},
    rc::Rc,
};

/// A line where the game stops.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stop {
    /// Its number, counted from 1.
    pub line: u32,
    /// Only when this is true there. Empty is always.
    #[serde(default)]
    pub when: String,
    /// Says what this is there, and goes on instead of stopping. Empty stops.
    #[serde(default)]
    pub tell: String,
    /// Not used now.
    #[serde(default)]
    pub off: bool,
}

impl Stop {
    /// One that always stops.
    pub fn at(line: u32) -> Self {
        Self { line, ..Self::default() }
    }
}

/// Where to stop: for each script its lines.
pub type Stops = BTreeMap<String, Vec<Stop>>;

/// Why it stands still.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// A line with a [`Stop`] was reached.
    Stop,
    /// It was told to go so far.
    Step,
    /// Somebody wanted it to stop at the next line that runs.
    Asked,
    /// Something went wrong here. This function ends when it goes on.
    Wrong(String),
}

/// How to go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    /// Until something stops it.
    On,
    /// To the next line, and into what this one calls.
    Into,
    /// To the next line of this function.
    Over,
    /// Until this function is done.
    Out,
}

/// One function that has begun and is not done.
#[derive(Clone, Debug)]
pub struct Frame {
    /// The script.
    pub script: String,
    /// The line it is on.
    pub line: u32,
    /// The line it begins on.
    pub from: u32,
    /// Its name; empty is one without, `*` the script itself as it is read.
    pub function: String,
    /// The node it runs for.
    pub who: Id,
    state: *mut lua_State,
    level: c_int,
}

/// A game that stands still in the middle of a line.
#[derive(Clone, Debug)]
pub struct Halt {
    /// Why.
    pub why: Why,
    /// Who called whom; the one that runs is first.
    pub frames: Vec<Frame>,
    /// How often it has stopped. Another number is another stop.
    pub count: u32,
}

/// Where a variable comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// Of this function.
    Here,
    /// Local, but of the function or script around.
    Around,
    /// The node's own; others see it too.
    Node,
    /// It is in something else.
    Inside,
}

/// A value to be shown, and opened if there is more in it.
#[derive(Clone, Debug)]
pub struct Seen {
    /// Its name.
    pub name: String,
    /// What it is, on one line.
    pub text: String,
    /// What kind of thing it is: `number`, `text`, `node` and so on.
    pub sort: &'static str,
    /// Whether something is inside.
    pub deep: bool,
    /// Where it comes from.
    pub from: From,
    value: L,
}

struct Step {
    how: Option<Go>,
    state: *mut lua_State,
    depth: c_int,
    line: u32,
    /// Those who called it.
    under: Vec<*mut lua_State>,
    /// Keeps its state from being cleared away.
    hold: Option<Thread>,
}

/// A thread that runs now, and for whom.
pub(crate) struct Link {
    who: Id,
    thread: Thread,
}

pub(crate) type Job = Box<dyn FnOnce(&Heart)>;

/// All that watching needs.
#[derive(Default)]
pub(crate) struct Watch {
    /// Somebody watches. Set before anything runs.
    pub on: Cell<bool>,
    stops: RefCell<Stops>,
    /// Where those really are: a line without anything to do counts for the next one that has.
    placed: RefCell<HashMap<(String, u32), Stop>>,
    errors: Cell<bool>,
    step: RefCell<Option<Step>>,
    chain: RefCell<Vec<Link>>,
    way_out: Cell<Option<*const Yielder<(), Rest>>>,
    halt: RefCell<Option<Rc<Halt>>>,
    count: Cell<u32>,
    go: Cell<Option<Go>>,
    /// It is to end as quickly as it can.
    pub over: Cell<bool>,
    /// Somebody looks something up: nothing stops now.
    quiet: Cell<bool>,
    jobs: RefCell<VecDeque<Job>>,
    guard: RefCell<Option<Function>>,
}

/// Why the engine's stack was left.
pub(crate) enum Rest {
    Idle,
    Halted,
}

/// The engine's own stack.
pub(crate) type Runner = Coroutine<(), Rest, ()>;

/// How large it is. Scripts call each other through the engine, which takes room.
const STACK: usize = 16 << 20;
/// More of what is on the stack than this is not shown.
const MOST_FRAMES: usize = 60;
/// More of what is in a list than this is not shown.
const MOST_INSIDE: usize = 200;
/// So many letters of a text are shown.
const MOST_LETTERS: usize = 120;

/// Calls what is given, so that an error is seen while everything still stands where it was.
const GUARD: &str = "local pcall, error = pcall, error
local function done(ok, ...) if ok then return ... end error(..., 0) end
return function(f, ...) return done(pcall(f, ...)) end";

/// Makes a stack that does whatever is asked of the engine, one thing after the other.
fn runner(heart: Heart) -> Option<Runner> {
    let stack = DefaultStack::new(STACK).ok()?;
    Some(Coroutine::with_stack(stack, move |out: &Yielder<(), Rest>, ()| {
        let watch = &heart.cx.watch;
        watch.way_out.set(Some(out));
        loop {
            loop {
                let job = watch.jobs.borrow_mut().pop_front();
                let Some(job) = job.filter(|_| !watch.over.get()) else { break };
                job(&heart);
            }
            if watch.over.get() {
                watch.jobs.borrow_mut().clear();
                watch.way_out.set(None);
                return;
            }
            out.suspend(Rest::Idle);
        }
    }))
}

/// Does something with the engine: now, or as soon as it does not stand still any more.
pub(crate) fn perform(heart: &Heart, runner_of: &mut Option<Runner>, job: Job) {
    let watch = &heart.cx.watch;
    if !watch.on.get() {
        return job(heart);
    }
    if runner_of.is_none() {
        *runner_of = runner(heart.clone());
        if runner_of.is_none() {
            // (No room for a second stack: it goes on without stops.)
            watch.on.set(false);
            return job(heart);
        }
    }
    watch.jobs.borrow_mut().push_back(job);
    if watch.halt.borrow().is_none() {
        drive(runner_of);
    }
}

/// Lets it run until it is done or stands still.
fn drive(runner_of: &mut Option<Runner>) {
    if let Some(r) = runner_of
        && let CoroutineResult::Return(()) = r.resume(())
    {
        *runner_of = None;
    }
}

/// Goes on from where it stands still.
pub(crate) fn go(heart: &Heart, runner_of: &mut Option<Runner>, how: Go) {
    let watch = &heart.cx.watch;
    if watch.halt.borrow().is_some() {
        watch.go.set(Some(how));
        drive(runner_of);
    }
}

/// The end: whatever stands still is ended too, so that its stack can go.
pub(crate) fn finish(heart: &Heart, runner_of: &mut Option<Runner>) {
    /// (Each time it is entered it ends at least one function.)
    const TRIES: usize = 10_000;
    heart.cx.watch.over.set(true);
    for _ in 0..TRIES {
        if runner_of.is_none() {
            return;
        }
        drive(runner_of);
    }
    // Better some memory lost than a program that ends here.
    std::mem::forget(runner_of.take());
}

fn arm(state: *mut lua_State, on: bool) {
    // SAFETY: the callbacks belong to the whole engine and live as long as it does.
    unsafe { (*ffi::lua_callbacks(state)).debugstep = if on { Some(on_step) } else { None } };
}

/// Gives the engine what it needs to be watched.
pub(crate) fn equip(lua: &Lua, watch: &Watch) -> mlua::Result<()> {
    watch.on.set(true);
    watch.errors.set(true);
    *watch.guard.borrow_mut() = Some(lua.load(GUARD).set_name("=guard").eval()?);
    // SAFETY: sets a flag of the main state, which all threads begin with, and three callbacks.
    unsafe {
        lua.exec_raw::<()>((), |state| {
            ffi::lua_singlestep(state, 1);
            let calls = ffi::lua_callbacks(state);
            (*calls).debugbreak = Some(on_break);
            (*calls).debugprotectederror = Some(on_error);
        })
    }
}

impl Watch {
    /// What it stands still at.
    pub fn halted(&self) -> Option<Rc<Halt>> {
        self.halt.borrow().clone()
    }
    /// Whether it stops where something goes wrong.
    pub fn at_errors(&self, on: bool) {
        self.errors.set(on);
    }
    /// Stops at the next line of any script.
    pub fn ask(&self, lua: &Lua) {
        if self.on.get() && self.halt.borrow().is_none() {
            *self.step.borrow_mut() = Some(Step { how: None, state: std::ptr::null_mut(), depth: 0, line: 0, under: Vec::new(), hold: None });
            self.armed(lua, true);
        }
    }
    fn armed(&self, lua: &Lua, on: bool) {
        // SAFETY: only sets a callback.
        let _ = unsafe { lua.exec_raw::<()>((), |state| arm(state, on)) };
    }

    /// Puts the stops of a script into one reading of it.
    pub fn mark(&self, lua: &Lua, script: &str, whole: &Function) {
        for s in self.stops.borrow().get(script).into_iter().flatten().filter(|s| !s.off) {
            if let Some(line) = set(lua, whole, s.line, true) {
                self.placed.borrow_mut().insert((script.into(), line), s.clone());
            }
        }
    }
    /// And takes them out.
    pub fn unmark(&self, lua: &Lua, script: &str, whole: &Function) {
        for (_, line) in self.placed.borrow().keys().filter(|k| k.0 == script) {
            set(lua, whole, *line, false);
        }
    }
    /// These are read again: where their stops were does not count any more.
    pub fn forget(&self, scripts: &std::collections::HashSet<String>) {
        self.placed.borrow_mut().retain(|k, _| !scripts.contains(&k.0));
    }
    /// Other stops, for all that has been read.
    pub fn stops(&self, lua: &Lua, new: &Stops, wholes: &[(String, Function)]) {
        if *self.stops.borrow() == *new {
            return;
        }
        wholes.iter().for_each(|(name, f)| self.unmark(lua, name, f));
        self.placed.borrow_mut().clear();
        *self.stops.borrow_mut() = new.clone();
        wholes.iter().for_each(|(name, f)| self.mark(lua, name, f));
    }
}

/// Puts a stop on a line of a script that has been read, or takes it away. Gives the line it is on.
fn set(lua: &Lua, whole: &Function, line: u32, on: bool) -> Option<u32> {
    // SAFETY: the function is the first thing on this stack; made from Lua, never from C.
    let out = unsafe {
        lua.exec_raw::<i64>(whole, |state| {
            let at = ffi::lua_breakpoint(state, 1, line as c_int, on as c_int);
            ffi::lua_settop(state, 0);
            ffi::lua_pushinteger(state, at as _);
        })
    };
    out.ok().and_then(|l| u32::try_from(l).ok())
}

/// The first line from this one on where the game can stop: remarks and empty lines do nothing.
/// None if there is none, or the script cannot be read.
pub fn stop_line(text: &str, line: u32) -> Option<u32> {
    let lua = Lua::new();
    let whole = lua.load(text).set_compiler(compiler()).into_function().ok()?;
    set(&lua, &whole, line, true)
}

/// How scripts are made ready while somebody watches: with the names of everything, and nothing
/// left out because it is never used or always the same.
pub(crate) fn compiler() -> mlua::chunk::Compiler {
    mlua::chunk::Compiler::new().set_optimization_level(0).set_debug_level(2).set_mutable_globals(["self"])
}

// ---- While it runs -------------------------------------------------------------------------------

thread_local! {
    /// What is looked up right now is called with a colon.
    static COLON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether what is looked up is called with a colon. Asked once for each time.
pub(crate) fn asked_by_colon() -> bool {
    COLON.take()
}

/// `node:name(...)`: looks the name up as `node.name` would, but says that it is called.
unsafe extern "C-unwind" fn by_colon(state: *mut lua_State) -> std::ffi::c_int {
    // SAFETY: only Luau calls this, with the node and what it is told on the stack. Nothing here
    // has to be cleaned up if one of these ends in an error.
    unsafe {
        let name = ffi::lua_namecallatom(state, std::ptr::null_mut());
        if name.is_null() {
            ffi::luaL_error(state, c"only a name can stand after a colon".as_ptr());
        }
        COLON.set(true);
        ffi::lua_getfield(state, 1, name);
        if ffi::lua_isnil(state, -1) != 0 {
            ffi::luaL_error(state, c"a node like this has no function '%s' (a nil value)".as_ptr(), name);
        }
        ffi::lua_insert(state, 1);
        // (What goes wrong in there is raised here once more: only so can the debugger stop at it.)
        if ffi::lua_pcall(state, ffi::lua_gettop(state) - 1, ffi::LUA_MULTRET, 0) != ffi::LUA_OK {
            ffi::lua_error(state);
        }
        ffi::lua_gettop(state)
    }
}

/// Lets everything that is like this one tell apart what is called and what is only read.
pub(crate) fn tell_colons(lua: &Lua, like: impl mlua::UserData + 'static) -> mlua::Result<()> {
    let like = lua.create_userdata(like)?;
    // SAFETY: the metatable is that of our own type, and is only given one more entry.
    unsafe {
        lua.exec_raw::<()>(like, |state| {
            if ffi::lua_getmetatable(state, -1) != 0 {
                let was = ffi::lua_getreadonly(state, -1);
                ffi::lua_setreadonly(state, -1, 0);
                ffi::lua_pushstring(state, c"__namecall".as_ptr());
                ffi::lua_pushcclosured(state, by_colon, c"colon".as_ptr(), 0);
                ffi::lua_rawset(state, -3);
                ffi::lua_setreadonly(state, -1, was);
            }
            ffi::lua_settop(state, 0);
        })
    }
}

/// The engine a state belongs to.
unsafe fn cx_of(state: *mut lua_State) -> Option<(Lua, Rc<Cx>)> {
    // SAFETY: asked from a callback of the engine itself, which is alive then.
    let lua = unsafe { Lua::get_or_init_from_ptr(state) }.clone();
    let cx = lua.app_data_ref::<Rc<Cx>>()?.clone();
    Some((lua, cx))
}

/// Ends the function that runs. Nothing that has to be dropped may be alive.
unsafe fn end(state: *mut lua_State) -> ! {
    // SAFETY: called from a hook, where errors may be raised; there is room for one more thing.
    unsafe {
        ffi::lua_pushstring(state, c"the game was ended".as_ptr());
        ffi::lua_error(state)
    }
}

unsafe extern "C-unwind" fn on_break(state: *mut lua_State, _: *mut ffi::lua_Debug) {
    // SAFETY: what `reached` makes is dropped before anything is raised.
    unsafe {
        if reached(state, true) {
            end(state)
        }
    }
}
unsafe extern "C-unwind" fn on_step(state: *mut lua_State, _: *mut ffi::lua_Debug) {
    // SAFETY: as above.
    unsafe {
        if reached(state, false) {
            end(state)
        }
    }
}
unsafe extern "C-unwind" fn on_error(state: *mut lua_State) {
    // SAFETY: the engine is alive, and nothing is raised here.
    let Some((lua, cx)) = (unsafe { cx_of(state) }) else { return };
    let watch = &cx.watch;
    if watch.quiet.get() || watch.over.get() || !watch.errors.get() || watch.way_out.get().is_none() || !cx.runs() {
        return;
    }
    // Only what nobody caught: the last `pcall` there is, is the engine's own.
    let mut catching = 0;
    let mut level = 0;
    while let Some(i) = info(state, level) {
        catching += usize::from(i.c && i.name.contains("pcall"));
        level += 1;
    }
    if catching > 1 {
        return;
    }
    // SAFETY: what went wrong is the last thing on the stack.
    let what = unsafe {
        lua.exec_raw::<L>((), |s| {
            ffi::lua_checkstack(state, 2);
            // (If it is the same state, this very call stands on top of it now.)
            if s != state {
                ffi::lua_pushvalue(state, -1);
                ffi::lua_xmove(state, s, 1);
            }
        })
    };
    let words = match what {
        Ok(L::Error(e)) => e.to_string(),
        Ok(v) => v.to_string().unwrap_or_default(),
        Err(e) => e.to_string(),
    };
    halt(&lua, &cx, state, Why::Wrong(Said::error(&words).text));
}

struct Info {
    script: String,
    name: String,
    line: u32,
    from: u32,
    c: bool,
}

/// What a state does at a level. 0 is what runs.
fn info(state: *mut lua_State, level: c_int) -> Option<Info> {
    let mut ar: ffi::lua_Debug = unsafe { std::mem::zeroed() };
    // SAFETY: a level that does not exist gives 0; the words belong to the function, which is alive.
    unsafe {
        if ffi::lua_getinfo(state, level, c"sln".as_ptr(), &mut ar) == 0 {
            return None;
        }
        let word = |p: *const std::ffi::c_char| if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
        let c = *ar.what == b'C' as std::ffi::c_char;
        Some(Info { script: word(ar.short_src), name: word(ar.name), line: ar.currentline.max(0) as u32, from: ar.linedefined.max(0) as u32, c })
    }
}

/// A line is reached: stops there if that is wanted. True if all is to end.
unsafe fn reached(state: *mut lua_State, mark: bool) -> bool {
    // SAFETY: called from a hook.
    let Some((lua, cx)) = (unsafe { cx_of(state) }) else { return false };
    let watch = &cx.watch;
    if watch.over.get() {
        return true;
    }
    if watch.quiet.get() || watch.way_out.get().is_none() {
        return false;
    }
    // SAFETY: a number.
    let depth = unsafe { ffi::lua_stackdepth(state) };
    let stepped = watch.steps(state, depth);
    if !mark && !stepped {
        return false;
    }
    let Some(i) = info(state, 0).filter(|i| !i.c && cx.knows(&i.script)) else { return false };
    if stepped && !watch.arrived(state, depth, i.line) && !mark {
        return false;
    }
    let mut why = None;
    if mark {
        let stop = watch.placed.borrow().get(&(i.script.clone(), i.line)).cloned();
        if let Some(stop) = stop {
            let here = Frame { script: i.script.clone(), line: i.line, from: i.from, function: String::new(), who: cx.now.get(), state, level: 0 };
            let say = |words: String, wrong: bool| cx.say(Said { text: words, wrong, place: Some((i.script.clone(), i.line)), times: 1 });
            let true_there = stop.when.trim().is_empty() || match look_up(&lua, &cx, &here, &stop.when) {
                Ok(v) => !matches!(v, L::Nil | L::Boolean(false)),
                Err(e) => {
                    say(format!("STOP ONLY IF {}: {e}", stop.when), true);
                    true
                }
            };
            if true_there && !stop.tell.trim().is_empty() {
                match look_up(&lua, &cx, &here, &stop.tell) {
                    Ok(v) => say(format!("{} = {}", stop.tell.trim(), seen(&cx, String::new(), v, From::Here).text), false),
                    Err(e) => say(format!("{}: {e}", stop.tell), true),
                }
            } else if true_there {
                why = Some(Why::Stop);
            }
        }
    }
    if why.is_none() && stepped && watch.arrived(state, depth, i.line) {
        why = Some(if watch.step.borrow().as_ref().is_some_and(|s| s.how.is_none()) { Why::Asked } else { Why::Step });
    }
    if let Some(why) = why {
        halt(&lua, &cx, state, why);
    }
    watch.over.get()
}

impl Watch {
    /// Whether this might be where a step ends. Asked for everything that is done while stepping,
    /// so it is quick.
    fn steps(&self, state: *mut lua_State, depth: c_int) -> bool {
        let step = self.step.borrow();
        let Some(s) = &*step else { return false };
        let Some(how) = s.how else { return true };
        if s.state == state {
            return how == Go::Into || depth < s.depth || how == Go::Over && depth == s.depth;
        }
        let runs = self.chain.borrow().iter().any(|l| l.thread.state() == s.state);
        // Into what it called, or back to who called it. (One that waits is waited for.)
        if runs { how == Go::Into } else { s.under.contains(&state) && s.hold.as_ref().is_none_or(|t| t.status() != ThreadStatus::Resumable) }
    }
    /// Whether it is, now that the line is known.
    fn arrived(&self, state: *mut lua_State, depth: c_int, line: u32) -> bool {
        self.step.borrow().as_ref().is_some_and(|s| s.how.is_none() || s.state != state || depth != s.depth || line != s.line)
    }

    /// Runs a thread for somebody, so that it is known who runs.
    pub fn along<T>(&self, who: Id, thread: &Thread, f: impl FnOnce() -> T) -> T {
        self.chain.borrow_mut().push(Link { who, thread: thread.clone() });
        let out = f();
        let mut chain = self.chain.borrow_mut();
        chain.pop();
        // A step that has nowhere to go any more is over, and the game runs on.
        let mut step = self.step.borrow_mut();
        let done = |s: &Step| s.how.is_some() && s.hold.as_ref().is_none_or(|t| t.status() != ThreadStatus::Resumable);
        if chain.is_empty() && step.as_ref().is_some_and(done) {
            *step = None;
            arm(thread.state(), false);
        }
        out
    }

    /// Calls something in a thread of its own, but does not let it wait.
    pub fn call(&self, lua: &Lua, who: Id, f: &Function, args: MultiValue) -> mlua::Result<MultiValue> {
        let thread = self.thread(lua, f)?;
        let mut args = args;
        args.push_front(L::Function(f.clone()));
        let out = self.along(who, &thread, || thread.resume::<MultiValue>(args))?;
        if thread.status() == ThreadStatus::Resumable {
            let place = (0..4).filter_map(|n| info(thread.state(), n)).find(|i| !i.c && i.script != "wait").map(|i| format!("{}:{}: ", i.script, i.line)).unwrap_or_default();
            return Err(mlua::Error::runtime(format!("{place}attempt to yield from outside a coroutine")));
        }
        Ok(out)
    }
    /// A thread for something. While somebody watches, it takes the function first.
    pub fn thread(&self, lua: &Lua, f: &Function) -> mlua::Result<Thread> {
        lua.create_thread(self.guard.borrow().as_ref().unwrap_or(f).clone())
    }
}

/// Stands still here until told to go on.
fn halt(lua: &Lua, cx: &Cx, state: *mut lua_State, why: Why) {
    let watch = &cx.watch;
    let Some(out) = watch.way_out.get() else { return };
    let mut frames = Vec::new();
    let chain: Vec<(*mut lua_State, Id)> = watch.chain.borrow().iter().rev().map(|l| (l.thread.state(), l.who)).collect();
    // (A thread a script made for itself is not in the chain.)
    let own = chain.first().is_none_or(|c| c.0 != state).then_some((state, cx.now.get()));
    for (at, who) in own.into_iter().chain(chain.iter().copied()) {
        let mut level = 0;
        while let Some(i) = info(at, level) {
            if !i.c && cx.knows(&i.script) && frames.len() < MOST_FRAMES {
                // (A script itself begins with its first line and has no name.)
                let function = if i.from <= 1 && i.name.is_empty() { "*".into() } else { i.name };
                frames.push(Frame { script: i.script, line: i.line, from: i.from, function, who, state: at, level });
            }
            level += 1;
        }
    }
    if frames.is_empty() {
        return;
    }
    watch.count.set(watch.count.get() + 1);
    let wrong = matches!(why, Why::Wrong(_));
    *watch.halt.borrow_mut() = Some(Rc::new(Halt { why, frames, count: watch.count.get() }));
    *watch.step.borrow_mut() = None;
    watch.armed(lua, false);
    // SAFETY: this runs on that very stack: `runner` is the only one to start scripts while
    // somebody watches, and it stays in its function as long as they run.
    unsafe { (*out).suspend(Rest::Halted) };
    let how = watch.go.take().unwrap_or(Go::On);
    let Some(was) = watch.halt.borrow_mut().take() else { return };
    cx.patient(PATIENCE);
    if how == Go::On || watch.over.get() || wrong {
        return;
    }
    // SAFETY: a number.
    let depth = unsafe { ffi::lua_stackdepth(state) };
    let hold = watch.chain.borrow().last().filter(|l| l.thread.state() == state).map(|l| l.thread.clone());
    *watch.step.borrow_mut() = Some(Step { how: Some(how), state, depth, line: was.frames[0].line, under: chain.iter().map(|c| c.0).filter(|s| *s != state).collect(), hold });
    // (Every single thing that is done is looked at now, which takes its time.)
    cx.patient(PATIENCE * 40);
    watch.armed(lua, true);
}

// ---- Looking around ------------------------------------------------------------------------------

/// A value on one line.
fn seen(cx: &Cx, name: String, value: L, from: From) -> Seen {
    let brief = |t: &str| {
        let mut out: String = t.chars().take(MOST_LETTERS).collect();
        if t.chars().nth(MOST_LETTERS).is_some() {
            out.push('…');
        }
        out
    };
    let stage = cx.stage.borrow();
    let (text, sort, deep) = match &value {
        L::Nil => ("nil".into(), "nil", false),
        L::Boolean(b) => (b.to_string(), "flag", false),
        L::Integer(n) => (n.to_string(), "number", false),
        L::Number(n) => (if n.is_finite() { tidy(*n as f32) } else { n.to_string() }, "number", false),
        L::Vector(v) => (format!("{}, {}, {}", tidy(v.x()), tidy(v.y()), tidy(v.z())), "vector", false),
        L::String(s) => (format!("\"{}\"", brief(&s.to_string_lossy())), "text", false),
        L::Function(f) => {
            let i = f.info();
            (i.line_defined.filter(|_| i.what != "C").map_or("of the engine".into(), |l| format!("{}:{l}", i.short_src.unwrap_or_default())), "function", false)
        }
        L::Table(t) => {
            let many = t.pairs::<L, L>().take(MOST_INSIDE + 1).count();
            let list = t.raw_len() == many;
            let some: Vec<String> = t.pairs::<L, L>().flatten().take(4).map(|(k, v)| {
                let v = match &v { L::Table(_) => "{…}".into(), v => short(&stage, v) };
                if list { v } else { format!("{} = {v}", short(&stage, &k).trim_matches('"')) }
            }).collect();
            let more = if many > some.len() { ", …" } else { "" };
            (format!("{{ {}{more} }}  {}", some.join(", "), if many > MOST_INSIDE { format!("more than {MOST_INSIDE}") } else { many.to_string() }), if list { "list" } else { "table" }, many > 0)
        }
        L::UserData(u) if u.is::<Handle>() => (short(&stage, &value), "node", true),
        L::UserData(u) if u.is::<Face>() => (short(&stage, &value), "player", true),
        v => (v.type_name().into(), "thing", false),
    };
    Seen { name, text, sort, deep, from, value }
}
/// The same without what is inside.
fn short(stage: &crate::stage::Stage, v: &L) -> String {
    match v {
        L::UserData(u) => {
            if let Ok(h) = u.borrow::<Handle>() {
                return stage.lives.get(&h.0).map_or_else(|| "a node that is gone".into(), |l| format!("{} ({})", l.node.name, l.node.kind.facts().name));
            }
            u.borrow::<Face>().ok().and_then(|f| stage.person(f.0).map(|p| p.name.clone())).unwrap_or_else(|| "a player who is gone".into())
        }
        L::String(s) => format!("\"{}\"", s.to_string_lossy().chars().take(24).collect::<String>()),
        L::Function(_) => "function".into(),
        L::Number(n) if n.is_finite() => tidy(*n as f32),
        L::Vector(v) => format!("({}, {}, {})", tidy(v.x()), tidy(v.y()), tidy(v.z())),
        L::Nil => "nil".into(),
        v => v.to_string().unwrap_or_default(),
    }
}

/// A local variable of a frame: its name, what it is, and where it is kept.
struct Local {
    name: String,
    value: L,
    around: bool,
    index: c_int,
}

/// The local variables of a frame, those of the function first. Of two with the same name the one
/// that counts comes later.
/// The variables a function finds when it names something: those of its node, or of the script it
/// was taken from with `use`.
fn home(lua: &Lua, cx: &Cx, frame: &Frame) -> mlua::Result<Table> {
    let (state, level) = (frame.state, frame.level);
    // SAFETY: as in `locals`.
    let got = unsafe {
        lua.exec_raw::<Option<Table>>((), |s| {
            let level = level + c_int::from(s == state);
            ffi::lua_checkstack(s, 4);
            ffi::lua_checkstack(state, 4);
            let mut ar: ffi::lua_Debug = std::mem::zeroed();
            if ffi::lua_getinfo(state, level, c"f".as_ptr(), &mut ar) == 0 {
                return;
            }
            if s != state {
                ffi::lua_xmove(state, s, 1);
            }
            ffi::lua_getfenv(s, -1);
            ffi::lua_remove(s, 1);
        })
    };
    match got {
        Ok(Some(env)) => Ok(env),
        _ => cx.vars(lua, frame.who),
    }
}

fn locals(lua: &Lua, frame: &Frame) -> Vec<Local> {
    let (state, level) = (frame.state, frame.level);
    let mut out = Vec::new();
    for around in [false, true] {
        for index in 1..=200 {
            // SAFETY: the frame's state stands still, so its levels are what they were when it was
            // written down; one more on top if this very call is on the same state. Whatever is
            // pushed on another state is moved over at once.
            let got = unsafe {
                lua.exec_raw::<(Option<mlua::LuaString>, L)>((), |s| {
                    let level = level + c_int::from(s == state);
                    ffi::lua_checkstack(s, 6);
                    ffi::lua_checkstack(state, 6);
                    let name = if around {
                        let mut ar: ffi::lua_Debug = std::mem::zeroed();
                        if ffi::lua_getinfo(state, level, c"f".as_ptr(), &mut ar) == 0 {
                            return;
                        }
                        if s != state {
                            ffi::lua_xmove(state, s, 1);
                        }
                        ffi::lua_getupvalue(s, -1, index)
                    } else {
                        let name = ffi::lua_getlocal(state, level, index);
                        if !name.is_null() && s != state {
                            ffi::lua_xmove(state, s, 1);
                        }
                        name
                    };
                    if name.is_null() {
                        ffi::lua_settop(s, 0);
                        return;
                    }
                    // The name first, then what it is, and nothing else.
                    ffi::lua_pushstring(s, name);
                    ffi::lua_insert(s, 1);
                    if around {
                        ffi::lua_remove(s, 2);
                    }
                })
            };
            let Ok((Some(name), value)) = got else { break };
            let name = name.to_string_lossy();
            if !name.starts_with('(') && !name.is_empty() {
                out.push(Local { name, value, around, index });
            }
        }
    }
    out
}

/// Gives a local variable of a frame another value.
fn put(lua: &Lua, frame: &Frame, local: &Local, value: L) -> mlua::Result<()> {
    let (state, level) = (frame.state, frame.level);
    // SAFETY: as in `locals`.
    unsafe {
        lua.exec_raw::<()>(value, |s| {
            let level = level + c_int::from(s == state);
            ffi::lua_checkstack(state, 6);
            if local.around {
                let mut ar: ffi::lua_Debug = std::mem::zeroed();
                if ffi::lua_getinfo(state, level, c"f".as_ptr(), &mut ar) != 0 {
                    if s != state {
                        ffi::lua_xmove(state, s, 1);
                    }
                    ffi::lua_insert(s, 1);
                    ffi::lua_setupvalue(s, 1, local.index);
                }
            } else {
                if s != state {
                    ffi::lua_xmove(s, state, 1);
                }
                ffi::lua_setlocal(state, level, local.index);
            }
            ffi::lua_settop(s, 0);
        })
    }
}

/// What some words of Luau are, as if they stood on the line where a frame is. What they set is set.
fn look_up(lua: &Lua, cx: &Cx, frame: &Frame, words: &str) -> Result<L, String> {
    let was = cx.watch.quiet.replace(true);
    let out = (|| {
        let all = locals(lua, frame);
        let own = home(lua, cx, frame)?;
        let (env, meta) = (lua.create_table()?, lua.create_table()?);
        let empty = lua.create_table()?;
        // (Those around first: the function's own hide them.)
        for l in all.iter().filter(|l| l.around).chain(all.iter().filter(|l| !l.around)) {
            env.raw_set(l.name.as_str(), l.value.clone())?;
            empty.raw_set(l.name.as_str(), l.value.is_nil())?;
        }
        let read = own.clone();
        let hidden = empty.clone();
        meta.raw_set("__index", lua.create_function(move |_, (_, k): (Table, L)| if hidden.raw_get::<Option<bool>>(k.clone())? == Some(true) { Ok(L::Nil) } else { read.get::<L>(k) })?)?;
        let hidden = empty.clone();
        meta.raw_set("__newindex", lua.create_function(move |_, (env, k, v): (Table, L, L)| if hidden.raw_get::<Option<bool>>(k.clone())?.is_some() { env.raw_set(k, v) } else { own.raw_set(k, v) })?)?;
        env.set_metatable(Some(meta))?;
        let ask = lua.load(format!("return {words}")).set_name("=line").set_environment(env.clone()).into_function();
        let f = match ask {
            Ok(f) => f,
            Err(_) => lua.load(words).set_name("=line").set_environment(env.clone()).into_function()?,
        };
        cx.patient(PATIENCE);
        let out = cx.within(frame.who, || f.call::<MultiValue>(()))?;
        let mut done: Vec<&str> = Vec::new();
        for l in all.iter().rev().filter(|l| !l.around).chain(all.iter().filter(|l| l.around)) {
            // (Of two with one name only the one that was meant.)
            if done.contains(&l.name.as_str()) {
                continue;
            }
            done.push(&l.name);
            let now = env.raw_get::<L>(l.name.as_str())?;
            let same = now == l.value || matches!((&now, &l.value), (L::Number(a), L::Number(b)) if a.is_nan() && b.is_nan());
            if !same {
                put(lua, frame, l, now)?;
            }
        }
        Ok(out.into_iter().next().unwrap_or(L::Nil))
    })();
    cx.watch.quiet.set(was);
    out.map_err(|e: mlua::Error| {
        let text = Said::error(&e.to_string()).text;
        if text.contains("yield") { "that takes time, and time stands still".into() } else { text }
    })
}

/// Looking into a game that stands still.
pub(crate) fn variables(lua: &Lua, cx: &Cx, frame: &Frame) -> Vec<Seen> {
    let was = cx.watch.quiet.replace(true);
    let mut out: Vec<Seen> = Vec::new();
    for l in locals(lua, frame) {
        // Of two with one name the later one counts; functions around are only in the way.
        if l.around && matches!(l.value, L::Function(_)) {
            continue;
        }
        let from = if l.around { From::Around } else { From::Here };
        out.retain(|o| o.name != l.name || o.from != from);
        out.push(seen(cx, l.name, l.value, from));
    }
    if let Ok(env) = home(lua, cx, frame) {
        let mut own: Vec<(String, L)> = env.pairs::<String, L>().flatten().filter(|(k, v)| k != "self" && !v.is_function()).collect();
        own.sort_by(|a, b| a.0.cmp(&b.0));
        if let Ok(me) = env.raw_get::<L>("self") && !me.is_nil() {
            own.insert(0, ("self".into(), me));
        }
        out.extend(own.into_iter().map(|(k, v)| seen(cx, k, v, From::Node)));
    }
    cx.watch.quiet.set(was);
    out
}

/// What is inside of something.
pub(crate) fn inside(lua: &Lua, cx: &Cx, of: &Seen) -> Vec<Seen> {
    let was = cx.watch.quiet.replace(true);
    let mut out: Vec<Seen> = Vec::new();
    let mut add = |name: &str, v: Option<L>| out.extend(v.filter(|v| !v.is_nil()).map(|v| seen(cx, name.into(), v, From::Inside)));
    match &of.value {
        L::Table(t) => {
            let mut all: Vec<(L, L)> = t.pairs::<L, L>().flatten().take(MOST_INSIDE).collect();
            all.sort_by(|(a, _), (b, _)| match (value_of(a), value_of(b)) {
                (Some(Value::Number(a)), Some(Value::Number(b))) => a.total_cmp(&b),
                (Some(Value::Number(_)), _) => std::cmp::Ordering::Less,
                (_, Some(Value::Number(_))) => std::cmp::Ordering::Greater,
                (Some(Value::Text(a)), Some(Value::Text(b))) => a.cmp(&b),
                _ => std::cmp::Ordering::Equal,
            });
            for (k, v) in all {
                let name = short(&cx.stage.borrow(), &k);
                add(name.trim_matches('"'), Some(v));
            }
        }
        L::UserData(u) => {
            if let Ok(h) = u.borrow::<Handle>() {
                // What it has as a node, then what is particular to its kind, then what scripts gave it.
                let id = h.0;
                for name in ["own_at", "parent"] {
                    add(name, api::field(lua, cx, id, name).ok().flatten());
                }
                let node = cx.stage.borrow().lives.get(&id).map(|l| l.node.clone());
                if let Some(node) = node {
                    for p in node.kind.props().filter(|_| node.kind != Kind::Scene) {
                        add(p.name, crate::script::told_of(lua, node.get(p.name)).ok());
                    }
                }
                if let Ok(env) = cx.vars(lua, id) {
                    let mut own: Vec<(String, L)> = env.pairs::<String, L>().flatten().filter(|(k, v)| k != "self" && !v.is_function()).collect();
                    own.sort_by(|a, b| a.0.cmp(&b.0));
                    own.into_iter().for_each(|(k, v)| add(&k, Some(v)));
                }
            } else if let Ok(f) = u.borrow::<Face>() {
                for name in ["name", "number", "node", "team"] {
                    add(name, api::player_field(lua, cx, f.0, name).ok().flatten());
                }
                if let Ok(own) = cx.face_vars(lua, f.0) {
                    let mut own: Vec<(String, L)> = own.pairs::<String, L>().flatten().collect();
                    own.sort_by(|a, b| a.0.cmp(&b.0));
                    own.into_iter().for_each(|(k, v)| add(&k, Some(v)));
                }
            }
        }
        _ => {}
    }
    cx.watch.quiet.set(was);
    out
}

/// What some words are where a frame is.
pub(crate) fn answer(lua: &Lua, cx: &Cx, frame: &Frame, words: &str) -> Result<Seen, String> {
    let v = look_up(lua, cx, frame, words)?;
    Ok(seen(cx, words.trim().into(), v, From::Inside))
}
