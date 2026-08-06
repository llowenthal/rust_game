use bevy::prelude::*;

mod abilities;
mod components;
mod equipment;
mod facing;
mod systems;

pub use abilities::{
    AbilityDefinition, AbilityId, AbilityKind, AbilityLoadout, AbilityTab, BACK_COMBAT_ARC_DEGREES,
    FRONT_COMBAT_ARC_DEGREES, MELEE_COOLDOWN_SECONDS, MELEE_DAMAGE, MELEE_RANGE, MeleeState,
};

pub use equipment::{
    EquipmentItemKind, EquipmentSlot, EquipmentState, EquippedItem, ItemId, WeaponKind,
};

pub use components::{CombatStats, Combatant, Health};

pub use facing::{is_in_back_arc, is_in_front_combat_arc};

pub use systems::{apply_damage, apply_healing};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, _app: &mut App) {}
}
