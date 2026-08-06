use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Marks an entity as participating in the combat system.
///
/// Players, enemies, bosses, NPCs, and other combat-capable
/// entities should all have this marker.
#[derive(Component, Debug, Default)]
pub struct Combatant;

/// Server-authoritative combat statistics shared by players and enemies.
///
/// These values can later be derived from equipment, attributes,
/// buffs, class, level, etc. Clients will only display the replicated
/// values calculated by the server.
#[derive(Component, Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Reflect)]
pub struct CombatStats {
    /// Stored as a normalized value:
    /// 0.05 = 5%
    pub block_chance: f32,

    pub dodge_chance: f32,

    pub parry_chance: f32,

    pub hit_chance: f32,
}

impl Default for CombatStats {
    fn default() -> Self {
        Self {
            block_chance: 0.05,
            dodge_chance: 0.05,
            parry_chance: 0.05,
            hit_chance: 0.95,
        }
    }
}

impl CombatStats {
    pub fn block_percentage(&self) -> f32 {
        self.block_chance * 100.0
    }

    pub fn dodge_percentage(&self) -> f32 {
        self.dodge_chance * 100.0
    }

    pub fn parry_percentage(&self) -> f32 {
        self.parry_chance * 100.0
    }

    pub fn hit_percentage(&self) -> f32 {
        self.hit_chance * 100.0
    }
}

/// Authoritative health shared by all combatants.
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
