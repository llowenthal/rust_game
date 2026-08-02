use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Identifies a gameplay ability.
///
/// This enum can grow as abilities are implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub enum AbilityId {
    Melee,
    FireBow,
    Heal,
    IceBolt,
}

pub const MELEE_COOLDOWN_SECONDS: f32 = 2.4;
pub const MELEE_RANGE: f32 = 2.5;
pub const MELEE_DAMAGE: f32 = 10.0;

#[derive(Component, Debug, Default)]
pub struct MeleeState {
    /// Persistent auto-attack state.
    ///
    /// Pressing the melee hotkey toggles this on/off.
    /// A successful hit does NOT disarm melee.
    pub armed: bool,

    /// Remaining cooldown after a successful melee hit.
    ///
    /// Cooldown only starts when damage is actually applied.
    pub cooldown_remaining: f32,
}

impl MeleeState {
    pub fn ready(&self) -> bool {
        self.cooldown_remaining <= 0.0
    }

    pub fn start_cooldown(&mut self) {
        self.cooldown_remaining = MELEE_COOLDOWN_SECONDS;
    }

    pub fn tick_cooldown(&mut self, delta_seconds: f32) {
        self.cooldown_remaining = (self.cooldown_remaining - delta_seconds).max(0.0);
    }

    pub fn toggle(&mut self) {
        self.armed = !self.armed;
    }
}

/// Abilities available to a combatant.
///
/// Both players and enemies use the same component.
#[derive(Component, Debug, Clone, Default)]
pub struct AbilityLoadout {
    pub abilities: Vec<AbilityId>,
}

impl AbilityLoadout {
    pub fn new(abilities: impl IntoIterator<Item = AbilityId>) -> Self {
        Self {
            abilities: abilities.into_iter().collect(),
        }
    }

    pub fn has(&self, ability: AbilityId) -> bool {
        self.abilities.contains(&ability)
    }
}
