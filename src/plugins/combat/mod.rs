use bevy::prelude::*;

mod components;

pub use components::{Combatant, Health};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, _app: &mut App) {
        // Shared combat systems will be registered here later.
        //
        // Examples:
        // - damage
        // - healing
        // - abilities
        // - cooldowns
        // - status effects
        // - death handling
    }
}
