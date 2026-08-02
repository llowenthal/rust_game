use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Marks an entity as participating in the combat system.
///
/// Both players and enemies should have this component.
#[derive(Component, Debug, Default)]
pub struct Combatant;

/// Authoritative health state shared by all combatants.
///
/// Players, enemies, bosses, NPCs, and other combat-capable
/// entities should all use this same component.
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

    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }

    pub fn damage(&mut self, amount: f32) {
        self.current = (self.current - amount.max(0.0)).max(0.0);
    }

    pub fn heal(&mut self, amount: f32) {
        self.current = (self.current + amount.max(0.0)).min(self.maximum);
    }
}
