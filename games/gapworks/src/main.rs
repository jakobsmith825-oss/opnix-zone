//! Gapworks: build a contraption on a workbench, wire it up yourself, drive it over the gap.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod art;
mod bench;
mod drive;
mod font;
mod game;
mod hud;
mod maker;
mod maker_view;
mod net;
mod panels;
mod play;
mod save;
mod scene;
mod scenery;
mod shapes;
mod shots;
mod table;
mod textures;
mod tutor;
mod ui;

use bevy::{prelude::*, window::WindowResolution};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: "Gapworks".into(), resolution: WindowResolution::new(1600.0, 900.0), ..default() }),
            ..default()
        }))
        .add_plugins((scene::plugin, shots::plugin, drive::plugin))
        .run();
}
