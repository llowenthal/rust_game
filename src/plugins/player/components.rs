use bevy::prelude::*;
use lightyear::prelude::PeerId;

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerOwner(pub PeerId);

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

// const PLAYER_SPEED: f32 = 5.0;
// const JUMP_SPEED: f32 = 7.0;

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
