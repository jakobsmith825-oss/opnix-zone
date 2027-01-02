//! What is written down while a game runs, so that when it stops by itself the next start can say why.
//!
//! `log.txt` beside the save: which build, which graphics card, every error, and every few seconds how it is
//! doing. A run that ended as it should says so in its last line. If it does not, the file is kept as
//! `crash.txt` and the main menu offers to copy it.

use crate::{game::game, room::Room, save::{self, Settings}, shell::Shell};
use bevy::{
    log::{BoxedLayer, Level, tracing_subscriber::{self, Layer}},
    prelude::*,
    render::{error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy}, renderer::RenderAdapterInfo},
};
use std::{
    fs::File,
    io::Write,
    path::PathBuf,
    sync::{
        Mutex, Once,
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

const LOG: &str = "log.txt";
const CRASH: &str = "crash.txt";
/// The last line of a run that stopped because somebody wanted it to.
const WELL: &str = "ENDED WELL";
/// How often it says how it is doing.
const EVERY_SECONDS: f32 = 5.0;
/// Without a picture for so long, it is written down that it stands still.
const STILL_SECONDS: u64 = 4;
/// So many lines at most from the engine: one error a frame would fill the disk.
const MOST_LINES: usize = 400;
/// What fits into a message to a friend: the beginning and the end of a long report.
const COPIED: (usize, usize) = (1500, 6000);

static FILE: Mutex<Option<(File, Instant)>> = Mutex::new(None);
/// What the game is doing, in its own words.
static DOING: Mutex<String> = Mutex::new(String::new());
static FRAMES: AtomicU32 = AtomicU32::new(0);
static LINES: AtomicUsize = AtomicUsize::new(0);
/// The run before this one stopped by itself, and nobody has copied why.
static CRASHED: AtomicBool = AtomicBool::new(false);

fn path(name: &str) -> Option<PathBuf> {
    save::home().map(|dir| dir.join(name))
}

/// One line for the log. Safe from anywhere, also while the program falls over.
pub fn write(text: &str) {
    // (Never waits: whoever panics may be holding it.)
    let mut held = match FILE.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            std::thread::sleep(Duration::from_millis(20));
            let Ok(held) = FILE.try_lock() else { return };
            held
        }
    };
    if let Some((file, since)) = held.as_mut() {
        let _ = writeln!(file, "[{:8.1}] {}", since.elapsed().as_secs_f32(), text.trim_end());
        let _ = file.flush();
    }
}

/// What the game is doing right now (which level, how many of what), for the next line about how it goes.
pub fn doing(words: String) {
    if let Ok(mut doing) = DOING.lock() {
        *doing = words;
    }
}

/// Whether the run before stopped by itself and its report was not copied yet.
pub fn crashed() -> bool {
    CRASHED.load(Ordering::Relaxed)
}

/// The report of that run, short enough for a message, for whoever can mend it.
pub fn report() -> Option<String> {
    Some(shortened(&std::fs::read_to_string(path(CRASH)?).ok()?))
}
/// It was copied: the menu need not offer it again.
pub fn told() {
    CRASHED.store(false, Ordering::Relaxed);
}

fn shortened(text: &str) -> String {
    let all: Vec<char> = text.chars().collect();
    if all.len() <= COPIED.0 + COPIED.1 {
        return text.into();
    }
    let part = |a: usize, b: usize| all[a..b].iter().collect::<String>();
    format!("{}\n...\n{}", part(0, COPIED.0), part(all.len() - COPIED.1, all.len()))
}

/// Whether a log tells of a run that stopped by itself.
fn fell(log: &str) -> bool {
    !log.trim().is_empty() && !log.trim_end().ends_with(WELL)
}

/// Before anything else of a run: looks how the last one ended, and begins a new log.
pub(crate) fn begin() {
    let (Some(log), Some(crash)) = (path(LOG), path(CRASH)) else { return };
    if let Some(dir) = log.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // (A second copy of the game on this computer leaves the first one's log alone.)
    let Ok(file) = File::options().create(true).append(true).open(&log) else { return };
    if file.try_lock().is_err() {
        return;
    }
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > 0) {
        let _ = file.unlock();
        if fell(&std::fs::read_to_string(&log).unwrap_or_default()) && std::fs::copy(&log, &crash).is_ok() {
            CRASHED.store(true, Ordering::Relaxed);
        }
        let _ = file.try_lock();
    }
    let _ = file.set_len(0);
    if let Ok(mut held) = FILE.lock() {
        *held = Some((file, Instant::now()));
    }
    LINES.store(0, Ordering::Relaxed);
    write(&format!("{} BUILD {} ON {} {}", game().title, game().version, std::env::consts::OS, std::env::consts::ARCH));
    static HOOKED: Once = Once::new();
    HOOKED.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            let thread = std::thread::current();
            write(&format!("PANIC ON {}: {panic}", thread.name().unwrap_or("A THREAD")));
            write(&format!("WHILE {}", now()));
            write(&std::backtrace::Backtrace::force_capture().to_string().lines().take(60).collect::<Vec<_>>().join("\n"));
            before(panic);
        }));
        std::thread::spawn(watch);
    });
}

/// The run ends as it should.
pub(crate) fn end() {
    write(WELL);
    if let Ok(mut held) = FILE.lock() {
        *held = None;
    }
}

/// Looks whether there are still new frames: a program that hangs cannot say so itself.
fn watch() {
    let (mut last, mut still) = (0, 0);
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let frames = FRAMES.load(Ordering::Relaxed);
        if frames != last {
            if still >= STILL_SECONDS {
                write(&format!("GOES ON AFTER {still} SECONDS"));
            }
            (last, still) = (frames, 0);
            continue;
        }
        still += 1;
        if still == STILL_SECONDS {
            write(&format!("NO NEW PICTURE FOR {still} SECONDS WHILE {}", now()));
        }
    }
}

fn now() -> String {
    DOING.try_lock().map(|d| d.clone()).unwrap_or_default()
}

/// Megabytes this program holds, and megabytes the computer has left.
#[cfg(target_os = "linux")]
fn memory() -> Option<(u64, u64)> {
    let of = |file: &str, key: &str| std::fs::read_to_string(file).ok()?.lines().find_map(|l| l.strip_prefix(key)?.split_whitespace().next()?.parse::<u64>().ok());
    Some((of("/proc/self/status", "VmRSS:")? / 1024, of("/proc/meminfo", "MemAvailable:")? / 1024))
}
#[cfg(windows)]
fn memory() -> Option<(u64, u64)> {
    #[repr(C)]
    struct Counters {
        size: u32,
        faults: u32,
        sizes: [usize; 8],
    }
    #[repr(C)]
    struct Status {
        size: u32,
        load: u32,
        sizes: [u64; 7],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, size: u32) -> i32;
        fn GlobalMemoryStatusEx(status: *mut Status) -> i32;
    }
    let mut counters = Counters { size: size_of::<Counters>() as u32, faults: 0, sizes: [0; 8] };
    let mut status = Status { size: size_of::<Status>() as u32, load: 0, sizes: [0; 7] };
    // SAFETY: both are as large as they say, laid out as the system describes them, and live through the calls.
    let known = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.size) != 0 && GlobalMemoryStatusEx(&mut status) != 0 };
    // (The last is what it asked for altogether; the fourth what may still be asked for, with the page file.)
    known.then(|| (counters.sizes[6] as u64 >> 20, status.sizes[3] >> 20))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn memory() -> Option<(u64, u64)> {
    None
}

struct Lines;
impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if LINES.fetch_add(1, Ordering::Relaxed) < MOST_LINES {
            write(&String::from_utf8_lossy(bytes));
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// For the engine's log: its warnings and errors are written down too.
pub(crate) fn layer(_: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(tracing_subscriber::fmt::Layer::default().with_ansi(false).without_time().with_writer(|| Lines).with_filter(tracing_subscriber::filter::LevelFilter::from_level(Level::WARN))))
}

/// So many errors of the graphics within so many seconds are borne; then it is no picture any more.
const BORNE: (usize, u64) = (30, 10);

/// The engine would end the game at the first thing its graphics are unhappy with. Most of that costs one thing in
/// one frame; and if the card's memory is full, a plainer picture needs less.
fn bear(error: &RenderError, world: &mut World, _: &mut World) -> RenderErrorPolicy {
    static SINCE: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
    write(&format!("GRAPHICS {:?}: {} WHILE {}", error.ty, error.description.lines().take(12).collect::<Vec<_>>().join(" / "), now()));
    let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
    since.retain(|t| t.elapsed() < Duration::from_secs(BORNE.1));
    since.push(Instant::now());
    if matches!(error.ty, ErrorType::DeviceLost) || since.len() > BORNE.0 {
        write("THE GRAPHICS ARE GONE: THE GAME ENDS");
        world.write_message(AppExit::error());
        return RenderErrorPolicy::StopRendering;
    }
    if matches!(error.ty, ErrorType::OutOfMemory) && let Some(mut settings) = world.get_resource_mut::<Settings>() {
        let now = settings.pick("quality");
        if now > 0 {
            settings.set("quality", now as f32 - 1.0);
            settings.save();
            if let Some(mut shell) = world.get_resource_mut::<Shell>() {
                shell.say("THE GRAPHICS CARD IS FULL: QUALITY WENT DOWN ONE STEP");
            }
        }
    }
    RenderErrorPolicy::Ignore
}

#[derive(Default)]
struct Pace {
    since: f32,
    frames: u32,
    worst: f32,
}

fn beat(time: Res<Time<Real>>, room: Res<Room>, shell: Res<Shell>, mut pace: Local<Pace>) {
    FRAMES.fetch_add(1, Ordering::Relaxed);
    let dt = time.delta_secs();
    (pace.since, pace.frames, pace.worst) = (pace.since + dt, pace.frames + 1, pace.worst.max(dt));
    if pace.since < EVERY_SECONDS {
        return;
    }
    let (held, left) = memory().unwrap_or_default();
    let role = if room.hosting() && room.online() { "HOST" } else if room.online() { "GUEST" } else { "ALONE" };
    let mending = if room.mending() { ", LINE BROKEN" } else { "" };
    write(&format!(
        "{role} WITH {}{mending}, {}, {:.0} FRAMES A SECOND, WORST {:.0} MS, {held} MB, {left} MB FREE, {}",
        room.here().count(),
        shell.page().map_or("PLAYING".into(), |p| format!("{p:?}")),
        pace.frames as f32 / pace.since,
        pace.worst * 1000.0,
        now()
    ));
    *pace = default();
}

fn card(card: Option<Res<RenderAdapterInfo>>) {
    if let Some(card) = card {
        write(&format!("GRAPHICS CARD: {} ({:?}, {:?}, {} {})", card.name, card.device_type, card.backend, card.driver, card.driver_info));
    }
}

pub(crate) fn install(app: &mut App) {
    app.insert_resource(RenderErrorHandler(bear)).add_systems(Startup, card).add_systems(First, beat);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_run_that_said_so_ended_well() {
        assert!(!fell("") && !fell("[     1.0] A\n[     2.0] ENDED WELL\n"));
        assert!(fell("[     1.0] ENDED WELL\n[     2.0] PANIC") && fell("[     1.0] A"));
    }

    #[test]
    fn a_long_report_keeps_its_beginning_and_its_end() {
        let long = format!("FIRST{}LAST", "é".repeat(20_000));
        let short = shortened(&long);
        assert!(short.starts_with("FIRST") && short.ends_with("LAST") && short.chars().count() < COPIED.0 + COPIED.1 + 10);
        assert_eq!(shortened("SHORT"), "SHORT");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn memory_is_known() {
        assert!(memory().is_some_and(|(held, left)| held > 0 && left > 0));
    }
}
