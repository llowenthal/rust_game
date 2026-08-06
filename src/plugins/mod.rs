use bevy::prelude::*;

use combat::CombatPlugin;
use enemies::EnemyPlugin;
use player::PlayerPlugin;
use world::WorldPlugin;

mod combat;
mod enemies;
mod player;
mod world;

pub use combat::{
    AbilityDefinition, AbilityId, AbilityKind, AbilityLoadout, AbilityTab, CombatStats, Combatant,
    EquipmentItemKind, EquipmentSlot, EquipmentState, EquippedItem, Health, ItemId,
    MELEE_COOLDOWN_SECONDS, MELEE_DAMAGE, MELEE_RANGE, MeleeState, WeaponKind, apply_damage,
    apply_healing, is_in_back_arc, is_in_front_combat_arc,
};

pub use enemies::{Enemy, Goblin};
pub use player::{Player, PlayerOwner};

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((CombatPlugin, WorldPlugin, PlayerPlugin, EnemyPlugin));
    }
}
