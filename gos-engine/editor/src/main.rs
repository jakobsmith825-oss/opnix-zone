//! The program gos-engine by itself. See [`gos_engine::order`] for its command line.

// Release builds on Windows open no console window behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    oz_shell::frame::console();
    std::process::exit(gos_engine::order(&std::env::args().skip(1).collect::<Vec<_>>()));
}
