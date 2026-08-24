use bevy::prelude::*;

pub mod movement;
pub mod network;
pub mod protocol;

pub use movement::apply_player_movement;

pub use protocol::{
    ActorProfile, CurrentTarget, EnemyKind, EnemyProfile, EquipInventoryItemRequest,
    InventoryChannel, NetworkPlayer, NetworkTransform, PlayerClass, PlayerInput, PlayerProfile,
    PlayerProfileChannel, PlayerProfileRequest, ProtocolPlugin, TargetRequest, TargetableId,
    TargetingChannel,
};

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, _app: &mut App) {}
}
