use bevy::prelude::*;
use rand::random;

use crate::plugins::{
    AbilityId, AbilityLoadout, CombatStats, EquipmentState, Health, apply_damage, is_in_back_arc,
};

/// Broad attack categories used by defensive combat resolution.
///
/// This lets the same defensive pipeline work for melee, bows,
/// thrown weapons, spells, and future abilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IncomingAttackKind {
    Melee,
    Ranged,
    Spell,
}

/// Result of resolving an incoming attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttackOutcome {
    Hit,
    Missed,
    Dodged,
    Parried,
    Blocked,
}

/// Resolves defensive reactions and applies damage if the attack lands.
///
/// Resolution order:
///
/// 1. Rear-arc check
/// 2. Dodge
/// 3. Parry
/// 4. Block
/// 5. Damage
///
/// If the attacker is in the defender's rear 90-degree arc,
/// Dodge, Parry, and Block are all disabled.
pub(crate) fn resolve_incoming_attack(
    kind: IncomingAttackKind,
    damage: f32,

    attacker_position: Vec3,
    attacker_stats: Option<&CombatStats>,

    defender_transform: &Transform,
    defender_loadout: Option<&AbilityLoadout>,
    defender_stats: Option<&CombatStats>,
    defender_equipment: Option<&EquipmentState>,

    defender_health: &mut Health,
) -> AttackOutcome {
    let attacker_is_behind = is_in_back_arc(defender_transform, attacker_position);

    // Rear attacks bypass all active defensive reactions.
    if attacker_is_behind {
        apply_damage(defender_health, damage);

        return AttackOutcome::Hit;
    }

    let hit_chance = attacker_stats.map(|stats| stats.hit_chance).unwrap_or(1.0);

    if !roll_chance(hit_chance) {
        return AttackOutcome::Missed;
    }

    let Some(loadout) = defender_loadout else {
        apply_damage(defender_health, damage);

        return AttackOutcome::Hit;
    };

    let Some(stats) = defender_stats else {
        apply_damage(defender_health, damage);

        return AttackOutcome::Hit;
    };

    // -----------------------------------------------------
    // Dodge
    // -----------------------------------------------------
    //
    // Dodge works against melee and ranged attacks.
    if matches!(kind, IncomingAttackKind::Melee | IncomingAttackKind::Ranged)
        && loadout.has(AbilityId::Dodge)
        && roll_chance(stats.dodge_chance)
    {
        return AttackOutcome::Dodged;
    }

    // -----------------------------------------------------
    // Parry
    // -----------------------------------------------------
    //
    // Parry:
    // - only works against melee
    // - requires the Parry passive
    // - requires an equipped melee weapon
    if kind == IncomingAttackKind::Melee
        && loadout.has(AbilityId::Parry)
        && defender_equipment.is_some_and(EquipmentState::has_melee_weapon)
        && roll_chance(stats.parry_chance)
    {
        return AttackOutcome::Parried;
    }

    // -----------------------------------------------------
    // Block
    // -----------------------------------------------------
    //
    // Block:
    // - works against melee and ranged attacks
    // - requires the Block passive
    // - requires an equipped shield
    if matches!(kind, IncomingAttackKind::Melee | IncomingAttackKind::Ranged)
        && loadout.has(AbilityId::Block)
        && defender_equipment.is_some_and(EquipmentState::has_shield)
        && roll_chance(stats.block_chance)
    {
        return AttackOutcome::Blocked;
    }

    // -----------------------------------------------------
    // Hit
    // -----------------------------------------------------

    apply_damage(defender_health, damage);

    AttackOutcome::Hit
}

/// Performs a normalized probability roll.
///
/// Examples:
///
/// 0.05 = 5%
/// 0.25 = 25%
/// 1.00 = 100%
fn roll_chance(chance: f32) -> bool {
    let chance = chance.clamp(0.0, 1.0);

    random::<f32>() < chance
}
