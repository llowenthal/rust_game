use bevy::prelude::*;
use lightyear::prelude::PeerId;
use serde::{Deserialize, Serialize};

/// Marks a gameplay entity as a player.
#[derive(Component)]
pub struct Player;

/// Identifies which network peer owns this authoritative player.
///
/// This is currently server-side gameplay state.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerOwner(pub PeerId);

/// Authoritative health state.
///
/// This is serializable so we can replicate it from the server to
/// clients for player frames, target frames, enemies, etc.
#[derive(Component, Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Reflect)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

impl Health {
    pub fn new(maximum: f32) -> Self {
        Self {
            current: maximum,
            maximum,
        }
    }

    pub fn percentage(&self) -> f32 {
        if self.maximum <= 0.0 {
            return 0.0;
        }

        (self.current / self.maximum).clamp(0.0, 1.0)
    }
}
