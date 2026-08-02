use bevy::prelude::*;
use lightyear::prelude::PeerId;

/// Marks a gameplay entity as a player.
#[derive(Component)]
pub struct Player;

/// Identifies which network peer owns this authoritative player.
///
/// This remains player-specific because enemies do not have
/// network-client ownership.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerOwner(pub PeerId);
