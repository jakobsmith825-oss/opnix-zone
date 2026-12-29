//! Ember Atoll client. Launch shortcuts are described in `oz_client::launch`.

// Release builds on Windows open no console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ember_atoll::client::run();
}
