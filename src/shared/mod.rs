use bevy::prelude::*;

pub mod network;
pub mod protocol;

pub use protocol::{NetworkPlayer, NetworkTransform, PlayerInput, ProtocolPlugin};

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, _app: &mut App) {}
}
