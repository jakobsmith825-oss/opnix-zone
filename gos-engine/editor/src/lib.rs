//! gos-engine: a program to make games with, and to play what was made.
//!
//! What a game *is* lives in [`gos_core`]. Here it gets a picture ([`draw`]), a voice ([`tune`]),
//! menus and friends ([`player`]), and the [`desk`] it is made at.

pub mod blocks;
pub mod board;
pub mod demos;
pub mod desk;
pub mod draw;
pub mod export;
pub mod look;
pub mod player;
pub mod session;
pub mod shapes;
pub mod shelf;
pub mod snap;
pub mod tune;
pub mod widgets;

use std::{path::PathBuf, sync::Arc};

pub use desk::{place as desk_place, run};

/// A game that was made into a program of its own plays itself: whether that is so here. Every
/// program the desk runs in asks this first, for the made program is a copy of it.
pub fn play_carried() -> bool {
    let Some(project) = export::carried() else { return false };
    player::hand_over(player::Ticket { project: Arc::new(project), ..Default::default() });
    player::run();
    true
}

/// A demo of that name, or the project in that folder.
fn game_at(name: &str) -> Result<gos_core::project::Project, String> {
    if let Some(d) = demos::find(name) {
        return Ok((d.make)());
    }
    let (project, wrong) = gos_core::project::Project::load(&PathBuf::from(name)).map_err(|e| format!("there is no game at {name}: {e}"))?;
    wrong.iter().for_each(|w| eprintln!("{w}"));
    Ok(project)
}

/// What was asked for on the command line; gives the number the program ends with.
pub fn order(args: &[String]) -> i32 {
    if play_carried() {
        return 0;
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => run(),
        ["play", name, from @ ..] => {
            let mut project = match game_at(name) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    return 1;
                }
            };
            // Straight to one of its scenes, to try that.
            if let Some(scene) = from.first().filter(|s| project.scenes.contains_key(**s)) {
                (project.about.start, project.about.levels) = (scene.to_string(), Vec::new());
            }
            player::hand_over(player::Ticket { project: Arc::new(project), ..Default::default() });
            player::run();
        }
        // A program of a game, from the command line: for whoever builds theirs by a script.
        ["make", name, system @ ..] => {
            let Some(target) = export::Target::named(system.first().unwrap_or(&"here")) else {
                eprintln!("a program is made for: here, windows, linux");
                return 2;
            };
            let project = match game_at(name) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    return 1;
                }
            };
            let short = PathBuf::from(name).file_name().map_or_else(|| "game".into(), |n| n.to_string_lossy().into_owned());
            match export::export(&project, &short, target) {
                Ok(file) => println!("{}", file.display()),
                Err(e) => {
                    let folder = export::bases().unwrap_or_default();
                    eprintln!("{e}. Fetch it in the desk, or put it into {}", folder.display());
                    return 1;
                }
            }
        }
        ["docs"] => {
            let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/gos-engine"));
            for (file, text) in gos_core::book::pages() {
                if let Err(e) = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(folder.join(file), text)) {
                    eprintln!("could not write {file}: {e}");
                    return 1;
                }
            }
        }
        _ => {
            eprintln!("gos-engine            the desk, to make games at\ngos-engine play <name>     plays a demo or a project folder; add a scene to begin there\ngos-engine make <name> [here|windows|linux]  makes a program of one\ngos-engine docs            writes the manual from the code, into docs/gos-engine\n\ndemos:");
            demos::DEMOS.iter().for_each(|d| eprintln!("  {:<14} {}", d.id, d.kind.to_lowercase()));
            return 2;
        }
    }
    0
}
