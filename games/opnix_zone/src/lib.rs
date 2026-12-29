//! Opnix Zone: every game in one program, and the shelf to pick them from.
//!
//! The program is several things depending on how it is called ([`order`]). Without arguments
//! it keeps no window itself: it starts *itself* again as the shelf, then as the game picked
//! there, then as the shelf again ([`keeper`]). A window system can only be opened once per
//! process, and this way a game that stops in any way at all leads back to the shelf, with all
//! its memory given back.
//!
//! A new game is one entry in [`games::GAMES`].

pub mod games;
pub mod keeper;
pub mod keeping;
pub mod menu;
pub mod order;
pub mod props;
pub mod shelf;
#[cfg(feature = "audio")]
pub mod sound;

use games::GAMES;
use order::Order;

/// Does what the command line asks and returns the exit code.
pub fn run(args: impl Iterator<Item = String>) -> i32 {
    match order::read(args) {
        Order::Keep => keeper::keep(),
        Order::Shelf { stopped } => shelf::run(stopped),
        Order::Play(game) => {
            (GAMES[game].play)();
            0
        }
        Order::Serve(game) => match GAMES[game].serve {
            Some(serve) => {
                serve();
                0
            }
            None => {
                eprintln!("{} has no dedicated server: rooms are hosted from inside the game.", GAMES[game].title);
                2
            }
        },
        Order::Help => {
            println!("{}", order::help());
            0
        }
        Order::Unknown(what) => {
            eprintln!("There is no game called \"{what}\".\n\n{}", order::help());
            2
        }
    }
}
