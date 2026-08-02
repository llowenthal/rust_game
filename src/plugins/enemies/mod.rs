use bevy::prelude::*;

mod components;
pub mod goblin;

pub use components::Enemy;
pub use goblin::Goblin;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, _app: &mut App) {
        // Enemy entities are spawned by the authoritative server.
    }
}
