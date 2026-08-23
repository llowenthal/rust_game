use bevy::prelude::*;
use rand::Rng;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, Combatant, EquipmentItemKind, EquipmentState,
        Health, PhysicalDamageType, Player, WeaponKind,
    },
    server::combat::{
        AttackOutcome, CombatClock, CombatRecovery, IncomingAttackKind, PendingOffensiveAbility,
        resolve_physical_attack_outcome,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

const THROW_MIN_RANGE: f32 = 8.0;
const THROW_MAX_RANGE: f32 = 30.0;

const THROW_RECOVERY_TICKS: u32 = 3;

/// Resolves offensive abilities that were released from the
/// action queue during CombatPhase::Actions.
pub(crate) fn resolve_pending_offensive_abilities(
    clock: Res<CombatClock>,

    mut players: Query<
        (
            Entity,
            &mut PendingOffensiveAbility,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            &mut CombatRecovery,
        ),
        With<Player>,
    >,

    mut targets: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &mut Health,
            Option<&AbilityLoadout>,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
        ),
        With<Combatant>,
    >,
) {
    for (
        attacker_entity,
        mut pending,
        attacker_profile,
        attacker_transform,
        current_target,
        attacker_stats,
        attacker_equipment,
        mut recovery,
    ) in &mut players
    {
        let Some(ability) = pending.ability.take() else {
            continue;
        };

        match ability {
            AbilityId::Throw => {
                resolve_throw(
                    clock.tick,
                    attacker_entity,
                    attacker_profile,
                    attacker_transform,
                    current_target,
                    attacker_stats,
                    attacker_equipment,
                    &mut recovery,
                    &mut targets,
                );
            }

            AbilityId::FireBow => {
                info!(
                    "SERVER OFFENSIVE: FireBow reached attack resolution \
                     on combat tick {} but is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::IceBolt => {
                info!(
                    "SERVER OFFENSIVE: IceBolt reached attack resolution \
                     on combat tick {} but is not implemented yet",
                    clock.tick,
                );
            }

            _ => {
                warn!(
                    "SERVER OFFENSIVE: unexpected ability {:?} \
                     reached offensive resolution",
                    ability,
                );
            }
        }
    }
}

fn resolve_throw(
    current_tick: u64,

    attacker_entity: Entity,
    attacker_profile: &ActorProfile,
    attacker_transform: &Transform,
    current_target: &CurrentTarget,

    attacker_stats: Option<&CharacterStats>,
    attacker_equipment: Option<&EquipmentState>,

    recovery: &mut CombatRecovery,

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
        ),
        With<Combatant>,
    >,
) {
    let Some(equipment) = attacker_equipment else {
        warn!(
            "THROW: '{}' attempted Throw without equipment state",
            attacker_profile.display_name,
        );

        return;
    };

    let Some(item) = equipment.ranged_weapon.as_ref() else {
        warn!(
            "THROW: '{}' attempted Throw without a ranged weapon",
            attacker_profile.display_name,
        );

        return;
    };

    if !matches!(item.kind, EquipmentItemKind::Weapon(WeaponKind::Thrown)) {
        warn!(
            "THROW: '{}' attempted Throw without a thrown weapon",
            attacker_profile.display_name,
        );

        return;
    }

    let Some(weapon) = item.weapon else {
        warn!(
            "THROW: '{}' has a thrown weapon without WeaponStats",
            attacker_profile.display_name,
        );

        return;
    };

    let Some(target_id) = current_target.0 else {
        info!(
            "THROW: '{}' attempted Throw without a target",
            attacker_profile.display_name,
        );

        return;
    };

    let Some((
        target_entity,
        _,
        target_profile,
        target_transform,
        mut target_health,
        target_loadout,
        target_stats,
        target_equipment,
    )) = targets
        .iter_mut()
        .find(|(_, id, _, _, _, _, _, _)| **id == target_id)
    else {
        return;
    };

    if target_entity == attacker_entity {
        return;
    }

    if target_health.is_dead() {
        return;
    }

    let distance = attacker_transform
        .translation
        .distance(target_transform.translation);

    if distance < THROW_MIN_RANGE || distance > THROW_MAX_RANGE {
        info!(
            "THROW: '{}' target '{}' is out of range ({:.1})",
            attacker_profile.display_name, target_profile.display_name, distance,
        );

        return;
    }

    let outcome = resolve_physical_attack_outcome(
        IncomingAttackKind::Ranged,
        // The opposed physical resolver currently requires a
        // physical damage type. Thrown weapons can use their own
        // Stab/Slash/Crush type for physical attack behavior.
        weapon.physical_damage_type,
        attacker_transform.translation,
        attacker_stats,
        target_transform,
        target_stats,
        target_loadout,
        target_equipment,
    );

    // A real thrown-weapon attack occurred, so establish the
    // shared offensive recovery even on miss/dodge/block.
    recovery.begin_offensive_recovery(current_tick, THROW_RECOVERY_TICKS);

    match outcome {
        AttackOutcome::Hit => {
            let mut rng = rand::rng();

            let base_damage = rng.random_range(weapon.minimum_damage..=weapon.maximum_damage);

            let ranged_bonus = attacker_stats
                .map(|stats| stats.ranged_damage)
                .unwrap_or(0.0);

            let damage = base_damage + ranged_bonus;

            target_health.damage(damage);

            info!(
                "THROW: '{}' hit '{}' for {:.0} damage \
                 (health {:.0}/{:.0})",
                attacker_profile.display_name,
                target_profile.display_name,
                damage,
                target_health.current,
                target_health.maximum,
            );
        }

        AttackOutcome::Dodged => {
            info!(
                "THROW: '{}' dodged '{}'",
                target_profile.display_name, attacker_profile.display_name,
            );
        }

        AttackOutcome::Blocked => {
            info!(
                "THROW: '{}' blocked '{}'",
                target_profile.display_name, attacker_profile.display_name,
            );
        }

        AttackOutcome::Parried => {
            // Ranged attacks should not normally produce Parried,
            // but keep this defensive in case resolver rules change.
            warn!(
                "THROW: unexpected parry by '{}' against '{}'",
                target_profile.display_name, attacker_profile.display_name,
            );
        }

        AttackOutcome::Missed => {
            info!(
                "THROW: '{}' missed '{}'",
                attacker_profile.display_name, target_profile.display_name,
            );
        }
    }
}
