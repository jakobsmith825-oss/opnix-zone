//! The game with a window. Its command line is described in `oz_client::launch`.

use crate::EmberAtollPlugin;
use bevy::prelude::*;
use oz_client::{ClientPlugin, launch::launch_from_args};
use oz_sim::prelude::*;

pub fn run() {
    App::new()
        .add_plugins((ClientPlugin { title: "EMBER ATOLL".into() }, SimPlugin, EmberAtollPlugin))
        .add_systems(Startup, launch_from_args)
        .run();
}
