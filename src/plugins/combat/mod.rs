use bevy::prelude::*;

mod abilities;
mod components;
mod systems;

pub use abilities::{
    AbilityId, AbilityLoadout, MELEE_COOLDOWN_SECONDS, MELEE_DAMAGE, MELEE_RANGE, MeleeState,
};

pub use components::{Combatant, Health};

pub use systems::{apply_damage, apply_healing};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, _app: &mut App) {}
}
