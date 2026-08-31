//src/server/combat/abilities/melee_attack.rs
use bevy::prelude::*;
use rand::Rng;

use crate::{
    plugins::{
        AbilityLoadout, CharacterStats, CombatStyle, Combatant, Enemy, EquipmentItemKind,
        EquipmentState, Health, MELEE_RANGE, is_in_front_combat_arc,
    },
    server::combat::{
        AttackOutcome, COMBAT_TICK_SECONDS, IncomingAttackKind, ThreatTable,
        resolve_physical_attack_outcome,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

pub(crate) struct MeleeAbilityAttack {
    pub outcome: AttackOutcome,

    /// Normal melee weapon damage calculated for a successful hit.
    ///
    /// The ability resolver decides how this value is modified
    /// and when it is actually applied.
    pub damage: Option<f32>,

    pub recovery_ticks: u32,
    pub target_entity: Entity,
    pub target_id: TargetableId,
    pub target_name: String,
}

/// Validates and resolves the common portion of an active melee ability.
///
/// Returns `None` if the attack cannot legitimately occur:
/// - no target
/// - self target
/// - dead target
/// - outside front arc
/// - outside melee range
/// - no equipped melee weapon
///
/// A returned value represents a real attack attempt, including
/// miss, dodge, parry, and block.
pub(crate) fn resolve_melee_ability_attack(
    attacker_entity: Entity,
    attacker_transform: &Transform,
    current_target: &CurrentTarget,
    attacker_stats: Option<&CharacterStats>,
    attacker_equipment: Option<&EquipmentState>,
    targets: &mut Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &mut Health,
            Option<&AbilityLoadout>,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            Option<&Enemy>,
            Option<&mut ThreatTable>,
        ),
        With<Combatant>,
    >,
) -> Option<MeleeAbilityAttack> {
    let target_id = current_target.0?;

    let (
        target_entity,
        target_id,
        target_profile,
        target_transform,
        mut target_health,
        target_loadout,
        target_stats,
        target_equipment,
        _target_enemy,
        _target_threat,
    ) = targets
        .iter_mut()
        .find(|(_, id, _, _, _, _, _, _, _, _)| **id == target_id)?;

    if target_entity == attacker_entity || target_health.is_dead() {
        return None;
    }

    if !is_in_front_combat_arc(attacker_transform, target_transform.translation) {
        return None;
    }

    let distance = attacker_transform
        .translation
        .distance(target_transform.translation);

    if distance > MELEE_RANGE {
        return None;
    }

    let main_hand = attacker_equipment?.main_hand.as_ref()?;

    let EquipmentItemKind::Weapon(weapon_kind) = main_hand.kind else {
        return None;
    };

    if weapon_kind.combat_style() != CombatStyle::Melee {
        return None;
    }

    let weapon = main_hand.weapon?;

    let outcome = resolve_physical_attack_outcome(
        IncomingAttackKind::Melee,
        attacker_transform.translation,
        attacker_stats,
        target_transform,
        target_stats,
        target_loadout,
        target_equipment,
    );

    let recovery_ticks = (weapon.attack_speed_seconds / COMBAT_TICK_SECONDS)
        .round()
        .max(1.0) as u32;

    let damage = if outcome == AttackOutcome::Hit {
        let mut rng = rand::rng();

        let base_damage = rng.random_range(weapon.minimum_damage..=weapon.maximum_damage);

        Some(
            attacker_stats
                .map(|stats| base_damage + stats.melee_damage)
                .unwrap_or(base_damage),
        )
    } else {
        None
    };

    Some(MeleeAbilityAttack {
        outcome,
        damage,
        recovery_ticks,
        target_entity,
        target_id: *target_id,
        target_name: target_profile.display_name.clone(),
    })
}
