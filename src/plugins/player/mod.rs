use bevy::prelude::*;

mod components;

pub use components::{Health, Player, PlayerOwner};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, _app: &mut App) {
        // Players are now spawned and moved by the authoritative server.
    }
}
