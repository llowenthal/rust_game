use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, CombatStats, Combatant, EquipmentState, Health,
        MELEE_RANGE, MeleeState, is_in_front_combat_arc,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use rand::Rng;

/// Counts down melee cooldowns.
///
/// Cooldown only exists after a successful hit.
/// Being armed while out of range does not start or reset it.
pub(crate) fn tick_melee_cooldowns(time: Res<Time>, mut combatants: Query<&mut MeleeState>) {
    let delta = time.delta_secs();

    for mut melee in &mut combatants {
        melee.tick_cooldown(delta);
    }
}

use super::{AttackOutcome, IncomingAttackKind, resolve_physical_attack_outcome};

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
    mut attackers: Query<
        (
            Entity,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            &AbilityLoadout,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            &mut MeleeState,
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
        mut melee,
    ) in &mut attackers
    {
        if !melee.armed {
            continue;
        }

        if !melee.ready() {
            continue;
        }

        if !loadout.has(AbilityId::Attack) {
            continue;
        }

        let Some(target_id) = current_target.0 else {
            // Stay armed.
            // A target can be selected later.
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
            // Important:
            // remain armed and do NOT start cooldown.
            continue;
        }
        // The rear 120-degree arc is unavailable for offensive actions.
        //
        // If the target is behind the attacker, melee remains armed,
        // but no damage occurs and no cooldown starts. If either actor
        // moves or turns so the target enters the usable 240-degree
        // combat arc, the attack can then fire immediately.
        if !is_in_front_combat_arc(attacker_transform, target_transform.translation) {
            continue;
        }

        let Some(attack_speed_seconds) = melee_attack_speed(attacker_equipment) else {
            // No valid main-hand weapon means no melee swing.
            continue;
        };

        let Some(damage_type) = melee_damage_type(attacker_equipment) else {
            continue;
        };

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

        melee.start_cooldown(attack_speed_seconds);

        match outcome {
            AttackOutcome::Hit => {
                let Some(damage) = melee_damage(attacker_equipment, attacker_character_stats)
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

fn melee_attack_speed(equipment: Option<&EquipmentState>) -> Option<f32> {
    let equipment = equipment?;

    let main_hand = equipment.main_hand.as_ref()?;

    let weapon = main_hand.weapon?;

    Some(weapon.attack_speed_seconds)
}

fn melee_damage(
    equipment: Option<&EquipmentState>,
    character_stats: Option<&CharacterStats>,
) -> Option<f32> {
    let equipment = equipment?;

    let main_hand = equipment.main_hand.as_ref()?;

    let weapon = main_hand.weapon?;

    let mut rng = rand::rng();

    let base_damage = rng.random_range(weapon.minimum_damage..=weapon.maximum_damage);

    let damage_bonus = character_stats
        .map(|stats| stats.melee_damage)
        .unwrap_or(0.0);

    Some(base_damage + damage_bonus)
}

fn melee_damage_type(
    equipment: Option<&EquipmentState>,
) -> Option<crate::plugins::PhysicalDamageType> {
    let equipment = equipment?;

    let main_hand = equipment.main_hand.as_ref()?;

    let weapon = main_hand.weapon?;

    Some(weapon.physical_damage_type)
}
