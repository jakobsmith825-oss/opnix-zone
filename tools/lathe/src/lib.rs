//! LATHE: a program to make games with, and to play what was made.
//!
//! What a game *is* lives in [`oz_lathe`]. Here it gets a picture ([`draw`]), a voice ([`tune`]),
//! menus and friends ([`player`]), and the [`desk`] it is made at.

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

/// What was asked for on the command line; gives the number the program ends with.
pub fn order(args: &[String]) -> i32 {
    if play_carried() {
        return 0;
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => run(),
        ["play", name, from @ ..] => {
            let mut project = match demos::find(name) {
                Some(d) => (d.make)(),
                None => match oz_lathe::project::Project::load(&PathBuf::from(name)) {
                    Ok((p, wrong)) => {
                        wrong.iter().for_each(|w| eprintln!("{w}"));
                        p
                    }
                    Err(e) => {
                        eprintln!("there is no game at {name}: {e}");
                        return 1;
                    }
                },
            };
            // Straight to one of its scenes, to try that.
            if let Some(scene) = from.first().filter(|s| project.scenes.contains_key(**s)) {
                (project.about.start, project.about.levels) = (scene.to_string(), Vec::new());
            }
            player::hand_over(player::Ticket { project: Arc::new(project), ..Default::default() });
            player::run();
        }
        ["docs"] => {
            let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/lathe"));
            for (file, text) in oz_lathe::book::pages() {
                if let Err(e) = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(folder.join(file), text)) {
                    eprintln!("could not write {file}: {e}");
                    return 1;
                }
            }
        }
        _ => {
            eprintln!("lathe                 the desk, to make games at\nlathe play <name>     plays a demo or a project folder; add a scene to begin there\nlathe docs            writes the manual from the code, into docs/lathe\n\ndemos:");
            demos::DEMOS.iter().for_each(|d| eprintln!("  {:<14} {}", d.id, d.kind.to_lowercase()));
            return 2;
        }
    }
    0
}
