//! Builds worlds off the main thread, so changing the map or the mode never freezes the
//! screen: the lobby (or the results) stays up and running until the next world is ready.
//!
//! Only windowed clients ask for it ([`WorldLoader::background`]); dedicated servers and
//! tests build in place, which keeps them deterministic frame by frame.

use crate::state::{MatchState, Rules};
use bevy::prelude::*;
use oz_core::worldgen::{World as GameMap, WorldRecipe};
use std::sync::{Arc, Mutex, mpsc};

#[derive(Resource, Default)]
pub struct WorldLoader {
    enabled: bool,
    job: Option<(WorldRecipe, Mutex<mpsc::Receiver<GameMap>>)>,
    ready: Option<(WorldRecipe, Arc<GameMap>)>,
}

impl WorldLoader {
    pub fn background() -> Self {
        Self { enabled: true, ..default() }
    }

    /// Is this world still being built? Starts it if nothing else is under way. Always false
    /// without background loading: the caller builds it itself.
    pub fn loading(&mut self, recipe: &WorldRecipe) -> bool {
        if !self.enabled || self.has(recipe) {
            return false;
        }
        if let Some((built, receiver)) = &self.job {
            let result = receiver.lock().expect("one reader").try_recv();
            match result {
                Ok(world) => {
                    self.ready = Some((*built, Arc::new(world)));
                    self.job = None;
                }
                Err(mpsc::TryRecvError::Empty) => return true,
                // The builder died: leave it to the caller, who will show the error.
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    return false;
                }
            }
            if self.has(recipe) {
                return false;
            }
        }
        let (sender, receiver) = mpsc::channel();
        let wanted = *recipe;
        let started = std::thread::Builder::new().name("world builder".into()).spawn(move || {
            let world = GameMap::generate(wanted);
            // The slow part of drawing it, too.
            world.drawn();
            let _ = sender.send(world);
        });
        if started.is_err() {
            return false;
        }
        self.job = Some((wanted, Mutex::new(receiver)));
        true
    }

    fn has(&self, recipe: &WorldRecipe) -> bool {
        self.ready.as_ref().is_some_and(|(built, _)| built == recipe)
    }

    /// The finished world, if this is the one that was built.
    pub fn take(&mut self, recipe: &WorldRecipe) -> Option<Arc<GameMap>> {
        if self.has(recipe) { self.ready.take().map(|(_, world)| world) } else { None }
    }
}

/// While the host is still choosing, the chosen map is already being built: START is instant.
pub fn build_ahead(mut loader: ResMut<WorldLoader>, rules: Res<Rules>, state: Res<MatchState>) {
    if let Some(chosen) = &state.lobby_rules
        && chosen.recipe != rules.recipe
    {
        loader.loading(&chosen.recipe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_core::worldgen::Biome;

    #[test]
    fn a_world_built_in_the_background_is_the_same_world() {
        let recipe = WorldRecipe::archipelago(3, Biome::ALL[0]);
        assert!(!WorldLoader::default().loading(&recipe), "off by default");
        let mut loader = WorldLoader::background();
        for _ in 0..2000 {
            if !loader.loading(&recipe) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(loader.take(&WorldRecipe::archipelago(4, Biome::ALL[0])).is_none());
        let built = loader.take(&recipe).expect("ready");
        assert_eq!(built.props.len(), GameMap::generate(recipe).props.len());
        assert!(loader.take(&recipe).is_none(), "handed over once");
    }
}
