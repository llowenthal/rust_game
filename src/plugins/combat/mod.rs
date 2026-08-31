use bevy::prelude::*;

mod abilities;
mod character_stats;
mod components;
mod equipment;
mod facing;
mod faith;
mod item_effects;
mod item_stats;
mod stat_sources;
mod systems;
mod weapons;

pub use faith::{DEFAULT_MAXIMUM_FAITH, Faith};

pub use stat_sources::{BuffBonuses, TalentBonuses, TemporaryBonuses};

pub use character_stats::CharacterStats;

pub use abilities::{
    AbilityDefinition, AbilityId, AbilityKind, AbilityLoadout, AbilityRecoveryPolicy, AbilityTab,
    ActiveAbilityRules, AutoAttackState, CombatActionPolicy, MELEE_RANGE,
};

pub use equipment::{
    EquipmentItemKind, EquipmentSlot, EquipmentState, EquippedItem, ItemId, WeaponKind,
};

pub use components::{Combatant, Health};

pub use facing::{is_in_back_arc, is_in_front_combat_arc};

pub use item_effects::{ItemEffect, ItemEffectId, ItemEffectStacking};

pub use item_stats::{AttackBonuses, DefenseBonuses, PrimaryStats, SecondaryStats, StatBonuses};

pub use weapons::{CombatStyle, NaturalWeapon, WeaponHandedness, WeaponStats};

pub use systems::{apply_damage, apply_healing};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, _app: &mut App) {}
}
