use bevy::prelude::*;

mod components;

pub use components::{Player, PlayerOwner};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, _app: &mut App) {
        // Player spawning and movement are handled by
        // the authoritative server.
    }
}
