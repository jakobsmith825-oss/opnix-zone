//! Goes back and forth between the shelf and the games, each a process of its own.

use crate::{
    games::GAMES,
    order::{SHELF, STOPPED},
};
use std::process::{Command, ExitStatus};

/// The shelf tells which game was picked by its exit code, counted from here.
const PICKED: u8 = 40;

pub fn code_for(game: usize) -> u8 {
    PICKED + game as u8
}

fn picked(code: Option<i32>) -> Option<usize> {
    let game = usize::try_from(code? - PICKED as i32).ok()?;
    (game < GAMES.len()).then_some(game)
}

pub fn keep() -> i32 {
    let mut stopped: Option<usize> = None;
    loop {
        let mut shelf = vec![SHELF];
        if let Some(game) = stopped.take() {
            shelf.extend([STOPPED, GAMES[game].id]);
        }
        let status = match start(&shelf) {
            Ok(status) => status,
            Err(error) => {
                eprintln!("Could not start: {error}");
                return 1;
            }
        };
        let Some(game) = picked(status.code()) else {
            if !status.success() {
                eprintln!("The game shelf stopped ({status}). A game can also be started directly:\n\n{}", crate::order::help());
                return 1;
            }
            return 0;
        };
        match start(&[GAMES[game].id]) {
            Ok(status) if status.success() => {}
            Ok(status) => {
                eprintln!("{} stopped ({status}).", GAMES[game].title);
                stopped = Some(game);
            }
            Err(error) => {
                eprintln!("Could not start {}: {error}", GAMES[game].title);
                stopped = Some(game);
            }
        }
    }
}

/// Runs this same program as something else until it is done.
fn start(args: &[&str]) -> std::io::Result<ExitStatus> {
    Command::new(std::env::current_exe()?).args(args).env(oz_core::launcher::LAUNCHED, "1").status()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_say_which_game_and_nothing_else_does() {
        for game in 0..GAMES.len() {
            assert_eq!(picked(Some(code_for(game) as i32)), Some(game));
        }
        // Quit, a panic, a signal, a Windows crash, and one past the last game.
        for code in [Some(0), Some(1), Some(101), None, Some(-1_073_741_819), Some(code_for(GAMES.len()) as i32)] {
            assert_eq!(picked(code), None, "{code:?}");
        }
    }
}
