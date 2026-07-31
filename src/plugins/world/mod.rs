use bevy::prelude::*;

mod components;
mod environment;
mod lighting;

//pub use components::Ground;

use environment::spawn_environment;
use lighting::spawn_lighting;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_environment, spawn_lighting));
    }
}
