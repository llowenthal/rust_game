use bevy::prelude::*;

pub mod movement;
pub mod network;
pub mod protocol;

// Re-export the shared API used by both the client and server.
pub use movement::apply_player_movement;
pub use protocol::{NetworkPlayer, NetworkTransform, PlayerInput, ProtocolPlugin};

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, _app: &mut App) {}
}
