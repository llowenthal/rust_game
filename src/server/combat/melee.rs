//src/server/combat/melee.rs
use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, Combatant, EquipmentState, Health, MELEE_RANGE,
        MeleeState, NaturalWeapon, PhysicalDamageType, is_in_front_combat_arc,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use rand::Rng;

use super::{
    AttackOutcome, COMBAT_TICK_SECONDS, CombatActionState, CombatClock, CombatRecovery,
    IncomingAttackKind, resolve_physical_attack_outcome,
};

/// Resolves persistent melee auto-attacks.
///
/// An armed combatant attacks whenever:
///
/// - it possesses Melee
/// - its cooldown is ready
/// - it has a valid CurrentTarget
/// - that target is alive
/// - that target is within melee range
///
/// A successful hit starts the 2.4-second cooldown but does
/// NOT disarm the attacker.
pub(crate) fn resolve_melee_attacks(
    clock: Res<CombatClock>,

    mut attackers: Query<
        (
            Entity,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            &AbilityLoadout,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            Option<&NaturalWeapon>,
            &mut MeleeState,
            &mut CombatRecovery,
            &mut CombatActionState,
        ),
        With<Combatant>,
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
        attacker_profile,
        attacker_transform,
        current_target,
        loadout,
        attacker_character_stats,
        attacker_equipment,
        natural_weapon,
        melee,
        mut recovery,
        mut action_state,
    ) in &mut attackers
    {
        // Auto-attack is not currently armed.
        if !melee.armed {
            continue;
        }

        // The previous offensive action has not recovered yet.
        if !recovery.offensive_ready(clock.tick) {
            continue;
        }

        // Another ability already consumed this actor's combat
        // action for the current tick.
        if !action_state.available(clock.tick) {
            continue;
        }

        if !loadout.has(AbilityId::Attack) {
            continue;
        }

        let Some(target_id) = current_target.0 else {
            // Stay armed. A target can be selected later.
            continue;
        };

        let Some((
            target_entity,
            _,
            target_profile,
            target_transform,
            mut target_health,
            target_loadout,
            target_character_stats,
            target_equipment,
        )) = targets
            .iter_mut()
            .find(|(_, id, _, _, _, _, _, _)| **id == target_id)
        else {
            continue;
        };

        // Melee should never damage the attacker itself.
        if target_entity == attacker_entity {
            continue;
        }

        if target_health.is_dead() {
            continue;
        }

        let distance = attacker_transform
            .translation
            .distance(target_transform.translation);

        if distance > MELEE_RANGE {
            // Remain armed.
            //
            // Being out of range does not consume the combat
            // action and does not begin offensive recovery.
            continue;
        }

        // The rear 120-degree arc is unavailable for offensive actions.
        //
        // If the target is behind the attacker, melee remains armed,
        // but no swing occurs and recovery is not started.
        if !is_in_front_combat_arc(attacker_transform, target_transform.translation) {
            continue;
        }

        let Some(attack_interval_ticks) =
            melee_attack_interval_ticks(attacker_equipment, natural_weapon)
        else {
            continue;
        };

        let Some(damage_type) = melee_damage_type(attacker_equipment, natural_weapon) else {
            continue;
        };

        // -------------------------------------------------
        // A real weapon swing occurs here.
        // -------------------------------------------------
        //
        // Hit, miss, dodge, parry, and block all consume the
        // offensive cycle because the weapon actually swung.

        let outcome = resolve_physical_attack_outcome(
            IncomingAttackKind::Melee,
            damage_type,
            attacker_transform.translation,
            attacker_character_stats,
            target_transform,
            target_character_stats,
            target_loadout,
            target_equipment,
        );

        recovery.begin_offensive_recovery(clock.tick, attack_interval_ticks);

        action_state.consume(clock.tick);

        match outcome {
            AttackOutcome::Hit => {
                let Some(damage) =
                    melee_damage(attacker_equipment, natural_weapon, attacker_character_stats)
                else {
                    continue;
                };

                target_health.damage(damage);

                info!(
                    "MELEE: '{}' hit '{}' for {:.0} damage \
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
                    "MELEE: '{}' dodged '{}'",
                    target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Parried => {
                info!(
                    "MELEE: '{}' parried '{}'",
                    target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Blocked => {
                info!(
                    "MELEE: '{}' blocked '{}'",
                    target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Missed => {
                info!(
                    "MELEE: '{}' missed '{}'",
                    attacker_profile.display_name, target_profile.display_name,
                );
            }
        }
    }
}

fn melee_attack_interval_ticks(
    equipment: Option<&EquipmentState>,
    natural_weapon: Option<&NaturalWeapon>,
) -> Option<u32> {
    let attack_speed_seconds = if let Some(equipment) = equipment {
        equipment
            .main_hand
            .as_ref()
            .and_then(|item| item.weapon)
            .map(|weapon| weapon.attack_speed_seconds)
    } else {
        None
    }
    .or_else(|| natural_weapon.map(|weapon| weapon.attack_speed_seconds))?;

    let ticks = (attack_speed_seconds / COMBAT_TICK_SECONDS)
        .round()
        .max(1.0) as u32;

    Some(ticks)
}

fn melee_damage(
    equipment: Option<&EquipmentState>,
    natural_weapon: Option<&NaturalWeapon>,
    character_stats: Option<&CharacterStats>,
) -> Option<f32> {
    let mut rng = rand::rng();

    let base_damage = if let Some(equipment) = equipment {
        if let Some(main_hand) = equipment.main_hand.as_ref() {
            if let Some(weapon) = main_hand.weapon {
                rng.random_range(weapon.minimum_damage..=weapon.maximum_damage)
            } else {
                let natural_weapon = natural_weapon?;

                rng.random_range(natural_weapon.minimum_damage..=natural_weapon.maximum_damage)
            }
        } else {
            let natural_weapon = natural_weapon?;

            rng.random_range(natural_weapon.minimum_damage..=natural_weapon.maximum_damage)
        }
    } else {
        let natural_weapon = natural_weapon?;

        rng.random_range(natural_weapon.minimum_damage..=natural_weapon.maximum_damage)
    };

    let damage_bonus = character_stats
        .map(|stats| stats.melee_damage)
        .unwrap_or(0.0);

    Some(base_damage + damage_bonus)
}

fn melee_damage_type(
    equipment: Option<&EquipmentState>,
    natural_weapon: Option<&NaturalWeapon>,
) -> Option<PhysicalDamageType> {
    if let Some(equipment) = equipment {
        if let Some(main_hand) = equipment.main_hand.as_ref() {
            if let Some(weapon) = main_hand.weapon {
                return Some(weapon.physical_damage_type);
            }
        }
    }

    natural_weapon.map(|weapon| weapon.physical_damage_type)
}
