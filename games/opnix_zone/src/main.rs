//! Every Opnix Zone game in one program. See `opnix_zone::order` for the command line.

// Release builds on Windows open no console window behind the games.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    use_the_callers_console();
    std::process::exit(opnix_zone::run(std::env::args().skip(1)));
}

/// A Windows program without a console of its own prints nowhere, not even when started from
/// one. The dedicated servers have a join code to show, so borrow the caller's if there is one.
#[cfg(windows)]
fn use_the_callers_console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const PARENT: u32 = u32::MAX;
    // SAFETY: takes a plain number and touches no memory of ours; without a console it fails
    // and changes nothing.
    unsafe { AttachConsole(PARENT) };
}
