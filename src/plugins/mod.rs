use bevy::prelude::*;

use combat::CombatPlugin;
use enemies::EnemyPlugin;
use player::PlayerPlugin;
use world::WorldPlugin;

mod combat;
mod enemies;
mod inventory;
mod player;
mod world;

pub use combat::{
    AbilityDefinition, AbilityId, AbilityKind, AbilityLoadout, AbilityRecoveryPolicy, AbilityTab,
    ActiveAbilityRules, AttackBonuses, AutoAttackState, BuffBonuses, CharacterStats,
    CombatActionPolicy, CombatStyle, Combatant, DefenseBonuses, EquipmentItemKind, EquipmentSlot,
    EquipmentState, EquippedItem, Faith, Health, ItemEffect, ItemEffectId, ItemEffectStacking,
    ItemId, MELEE_RANGE, NaturalWeapon, PrimaryStats, SecondaryStats, StatBonuses, TalentBonuses,
    TemporaryBonuses, WeaponHandedness, WeaponKind, WeaponStats, apply_damage, apply_healing,
    is_in_back_arc, is_in_front_combat_arc,
};

pub use inventory::{
    BAG_SLOT_COUNT, BASE_INVENTORY_SLOTS, BagStats, EquipBagResult, EquippedBag, InventoryItem,
    InventoryItemKind, InventorySlotAddress, InventoryState,
};

pub use enemies::{Enemy, Goblin};
pub use player::{Player, PlayerOwner};

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((CombatPlugin, WorldPlugin, PlayerPlugin, EnemyPlugin));
    }
}
