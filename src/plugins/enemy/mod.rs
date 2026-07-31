use bevy::prelude::*;

mod components;
mod spawn;

// pub use components::{Enemy, EnemyHealth};

use spawn::spawn_enemy;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_enemy);
    }
}
