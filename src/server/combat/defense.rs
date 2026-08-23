use bevy::prelude::*;
use rand::{Rng, random};

use crate::plugins::{
    AbilityId, AbilityLoadout, CharacterStats, EquipmentState, Health, PhysicalDamageType,
    apply_damage, is_in_back_arc,
};

const BASE_ATTACK_ROLL: f32 = 100.0;
const BASE_DEFENSE_ROLL: f32 = 100.0;

/// If the attack roll is less than this fraction of the defender's
/// actual roll, treat the failure as a pure miss rather than an
/// active defensive reaction.
const MISS_THRESHOLD_RATIO: f32 = 0.50;

pub(crate) fn resolve_physical_attack_outcome(
    kind: IncomingAttackKind,
    damage_type: PhysicalDamageType,

    attacker_position: Vec3,
    attacker_stats: Option<&CharacterStats>,

    defender_transform: &Transform,
    defender_stats: Option<&CharacterStats>,
    defender_loadout: Option<&AbilityLoadout>,
    defender_equipment: Option<&EquipmentState>,
) -> AttackOutcome {
    let roll = roll_physical_attack(kind, damage_type, attacker_stats, defender_stats);

    info!(
        "PHYSICAL ROLL: kind={:?} damage_type={:?} \
     attack={:.1}/{:.1} \
     defense={:.1}/{:.1}",
        kind,
        damage_type,
        roll.attack_roll,
        roll.max_attack_roll,
        roll.defense_roll,
        roll.max_defense_roll,
    );
    // ---------------------------------------------
    // Attacker wins opposed roll
    // ---------------------------------------------

    if roll.attack_roll > roll.defense_roll {
        info!("PHYSICAL RESULT: HIT");
        return AttackOutcome::Hit;
    }

    if roll.attack_roll > roll.defense_roll {
        return AttackOutcome::Hit;
    }

    // ---------------------------------------------
    // Attacker loses badly
    // ---------------------------------------------

    if physical_roll_is_miss(&roll) {
        info!("PHYSICAL RESULT: MISS");
        return AttackOutcome::Missed;
    }

    if physical_roll_is_miss(&roll) {
        return AttackOutcome::Missed;
    }

    // ---------------------------------------------
    // Defender won closely enough to react
    // ---------------------------------------------

    let attacker_is_behind = is_in_back_arc(defender_transform, attacker_position);

    // Rear attacks disable Dodge / Parry / Block.
    //
    // The attacker can still miss from a sufficiently poor roll,
    // but an otherwise valid rear attack lands.

    if attacker_is_behind {
        info!("PHYSICAL RESULT: REAR HIT");
        return AttackOutcome::Hit;
    }

    if attacker_is_behind {
        return AttackOutcome::Hit;
    }

    let outcome =
        choose_defensive_reaction(kind, defender_stats, defender_loadout, defender_equipment)
            .unwrap_or(AttackOutcome::Missed);

    info!("PHYSICAL RESULT: {:?}", outcome);

    outcome
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PhysicalAttackRoll {
    pub attack_roll: f32,
    pub defense_roll: f32,

    pub max_attack_roll: f32,
    pub max_defense_roll: f32,
}

pub(crate) fn physical_roll_is_miss(roll: &PhysicalAttackRoll) -> bool {
    roll.attack_roll < roll.defense_roll * MISS_THRESHOLD_RATIO
}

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

fn physical_attack_rating(
    stats: Option<&CharacterStats>,
    kind: IncomingAttackKind,
    damage_type: PhysicalDamageType,
) -> f32 {
    let Some(stats) = stats else {
        return 0.0;
    };

    match kind {
        IncomingAttackKind::Melee => match damage_type {
            PhysicalDamageType::Stab => stats.attack.stab,
            PhysicalDamageType::Slash => stats.attack.slash,
            PhysicalDamageType::Crush => stats.attack.crush,
        },

        IncomingAttackKind::Ranged => stats.attack.ranged,

        IncomingAttackKind::Spell => stats.attack.magic,
    }
}

pub(crate) fn roll_physical_attack(
    kind: IncomingAttackKind,
    damage_type: PhysicalDamageType,
    attacker_stats: Option<&CharacterStats>,
    defender_stats: Option<&CharacterStats>,
) -> PhysicalAttackRoll {
    let attack_rating = physical_attack_rating(attacker_stats, kind, damage_type);

    let defense_rating = physical_defense_rating(defender_stats, kind, damage_type);

    let max_attack_roll = (BASE_ATTACK_ROLL + attack_rating).max(1.0);

    let max_defense_roll = (BASE_DEFENSE_ROLL + defense_rating).max(1.0);

    let mut rng = rand::rng();

    let attack_roll = rng.random_range(0.0..=max_attack_roll);

    let defense_roll = rng.random_range(0.0..=max_defense_roll);

    PhysicalAttackRoll {
        attack_roll,
        defense_roll,
        max_attack_roll,
        max_defense_roll,
    }
}

fn physical_defense_rating(
    stats: Option<&CharacterStats>,
    kind: IncomingAttackKind,
    damage_type: PhysicalDamageType,
) -> f32 {
    let Some(stats) = stats else {
        return 0.0;
    };

    match kind {
        IncomingAttackKind::Melee => match damage_type {
            PhysicalDamageType::Stab => stats.defense.stab,
            PhysicalDamageType::Slash => stats.defense.slash,
            PhysicalDamageType::Crush => stats.defense.crush,
        },

        IncomingAttackKind::Ranged => stats.defense.ranged,

        IncomingAttackKind::Spell => stats.defense.magic,
    }
}

fn choose_defensive_reaction(
    kind: IncomingAttackKind,
    defender_stats: Option<&CharacterStats>,
    defender_loadout: Option<&AbilityLoadout>,
    defender_equipment: Option<&EquipmentState>,
) -> Option<AttackOutcome> {
    let Some(stats) = defender_stats else {
        return None;
    };

    let Some(loadout) = defender_loadout else {
        return None;
    };

    let dodge_weight = if matches!(kind, IncomingAttackKind::Melee | IncomingAttackKind::Ranged)
        && loadout.has(AbilityId::Dodge)
    {
        stats.secondary.dodge.max(0.0)
    } else {
        0.0
    };

    let parry_weight = if kind == IncomingAttackKind::Melee
        && loadout.has(AbilityId::Parry)
        && defender_equipment.is_some_and(EquipmentState::has_melee_weapon)
    {
        stats.secondary.parry.max(0.0)
    } else {
        0.0
    };

    let block_weight = if matches!(kind, IncomingAttackKind::Melee | IncomingAttackKind::Ranged)
        && loadout.has(AbilityId::Block)
        && defender_equipment.is_some_and(EquipmentState::has_shield)
    {
        stats.block.max(0.0)
    } else {
        0.0
    };

    let total_weight = dodge_weight + parry_weight + block_weight;

    if total_weight <= 0.0 {
        return None;
    }

    let mut rng = rand::rng();

    let roll = rng.random_range(0.0..total_weight);

    if roll < dodge_weight {
        return Some(AttackOutcome::Dodged);
    }

    if roll < dodge_weight + parry_weight {
        return Some(AttackOutcome::Parried);
    }

    Some(AttackOutcome::Blocked)
}
