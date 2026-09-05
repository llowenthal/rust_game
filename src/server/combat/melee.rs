//src/server/combat/melee.rs
use bevy::prelude::*;
use rand::Rng;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, AutoAttackState, CharacterStats, CombatStyle, Combatant,
        EquipmentItemKind, EquipmentState, Health, MELEE_RANGE, NaturalWeapon,
        is_in_front_combat_arc,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::{
    AttackOutcome, COMBAT_TICK_SECONDS, CombatActionState, CombatClock, CombatEncounterRegistry,
    CombatRecovery, IncomingAttackKind, ThreatTable, apply_combat_damage, engage_if_hostile,
    resolve_physical_attack_outcome,
};

/// Resolves persistent auto-attacks.
///
/// Auto Attack itself is only an enabled/disabled state.
///
/// The equipped main-hand weapon determines whether the attack
/// uses Melee, Ranged, or Magic combat rules.
///
/// Creatures without equipped weapons may fall back to NaturalWeapon.
pub(crate) fn resolve_auto_attacks(
    clock: Res<CombatClock>,
    mut encounters: ResMut<CombatEncounterRegistry>,

    mut attackers: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            &AbilityLoadout,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            Option<&NaturalWeapon>,
            &AutoAttackState,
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
            Option<&mut ThreatTable>,
        ),
        With<Combatant>,
    >,
) {
    for (
        attacker_entity,
        attacker_id,
        attacker_profile,
        attacker_transform,
        current_target,
        loadout,
        attacker_character_stats,
        attacker_equipment,
        natural_weapon,
        auto_attack,
        mut recovery,
        mut action_state,
    ) in &mut attackers
    {
        // -------------------------------------------------
        // Attacker validation
        // -------------------------------------------------

        let attacker_is_dead = targets
            .iter_mut()
            .find(|(entity, _, _, _, _, _, _, _, _)| *entity == attacker_entity)
            .is_some_and(|(_, _, _, _, health, _, _, _, _)| health.is_dead());

        if attacker_is_dead {
            continue;
        }

        // -------------------------------------------------
        // Auto Attack state
        // -------------------------------------------------

        if !auto_attack.enabled {
            continue;
        }

        if !loadout.has(AbilityId::AutoAttack) {
            continue;
        }

        // -------------------------------------------------
        // Shared offensive timing
        // -------------------------------------------------

        if !recovery.offensive_ready(clock.tick) {
            continue;
        }

        if !action_state.available(clock.tick) {
            continue;
        }

        // -------------------------------------------------
        // Shared target validation
        // -------------------------------------------------

        let Some(target_id) = current_target.0 else {
            // Auto Attack remains enabled.
            // Selecting a target later allows attacking to begin.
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
            target_threat,
        )) = targets
            .iter_mut()
            .find(|(_, id, _, _, _, _, _, _, _)| **id == target_id)
        else {
            continue;
        };

        if target_entity == attacker_entity {
            continue;
        }

        if target_health.is_dead() {
            continue;
        }

        // -------------------------------------------------
        // Facing
        // -------------------------------------------------

        if !is_in_front_combat_arc(attacker_transform, target_transform.translation) {
            continue;
        }

        let distance = attacker_transform
            .translation
            .distance(target_transform.translation);

        // -------------------------------------------------
        // Determine weapon and combat style
        // -------------------------------------------------

        let equipped_weapon = attacker_equipment
            .and_then(|equipment| equipment.main_hand.as_ref())
            .and_then(|item| {
                let EquipmentItemKind::Weapon(kind) = item.kind else {
                    return None;
                };

                let weapon = item.weapon?;

                Some((kind, weapon))
            });

        let style = if let Some((kind, _)) = equipped_weapon {
            kind.combat_style()
        } else if let Some(natural_weapon) = natural_weapon {
            natural_weapon.style
        } else {
            // No valid weapon means there is nothing with which
            // to perform an Auto Attack.
            continue;
        };

        // -------------------------------------------------
        // Range
        // -------------------------------------------------

        let maximum_range = if let Some((_, weapon)) = equipped_weapon {
            weapon.maximum_range
        } else {
            // Natural weapons currently use melee range.
            MELEE_RANGE
        };

        if distance > maximum_range {
            continue;
        }

        // -------------------------------------------------
        // Combat triangle
        // -------------------------------------------------

        let attack_kind = match style {
            CombatStyle::Melee => IncomingAttackKind::Melee,
            CombatStyle::Ranged => IncomingAttackKind::Ranged,
            CombatStyle::Magic => IncomingAttackKind::Spell,
        };

        // -------------------------------------------------
        // Weapon speed
        // -------------------------------------------------

        let Some(attack_interval_ticks) =
            auto_attack_interval_ticks(attacker_equipment, natural_weapon)
        else {
            continue;
        };

        // -------------------------------------------------
        // Accuracy / defense roll
        // -------------------------------------------------

        let outcome = resolve_physical_attack_outcome(
            attack_kind,
            attacker_transform.translation,
            attacker_character_stats,
            target_transform,
            target_character_stats,
            target_loadout,
            target_equipment,
        );

        let mut target_threat = target_threat;

        if let Some(threat) = target_threat.as_deref_mut() {
            engage_if_hostile(&mut encounters, Some(threat), *attacker_id, target_id);
        }

        // Any real attack attempt consumes the offensive cycle.
        //
        // Hit, miss, dodge, parry, and block all count.
        recovery.begin_offensive_recovery(clock.tick, attack_interval_ticks);

        action_state.consume(clock.tick);

        // -------------------------------------------------
        // Result
        // -------------------------------------------------

        match outcome {
            AttackOutcome::Hit => {
                let Some(damage) = auto_attack_damage(
                    attacker_equipment,
                    natural_weapon,
                    attacker_character_stats,
                    style,
                ) else {
                    continue;
                };

                let combat_damage = apply_combat_damage(
                    &mut target_health,
                    target_threat.as_deref_mut(),
                    *attacker_id,
                    attacker_character_stats,
                    damage,
                    1.0,
                );

                info!(
                    "AUTO ATTACK ({:?}): '{}' hit '{}' for {:.0} damage \
     (health {:.0}/{:.0})",
                    style,
                    attacker_profile.display_name,
                    target_profile.display_name,
                    combat_damage.damage.effective,
                    target_health.current,
                    target_health.maximum,
                );
            }

            AttackOutcome::Dodged => {
                info!(
                    "AUTO ATTACK ({:?}): '{}' dodged '{}'",
                    style, target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Parried => {
                info!(
                    "AUTO ATTACK ({:?}): '{}' parried '{}'",
                    style, target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Blocked => {
                info!(
                    "AUTO ATTACK ({:?}): '{}' blocked '{}'",
                    style, target_profile.display_name, attacker_profile.display_name,
                );
            }

            AttackOutcome::Missed => {
                info!(
                    "AUTO ATTACK ({:?}): '{}' missed '{}'",
                    style, attacker_profile.display_name, target_profile.display_name,
                );
            }
        }
    }
}

/// Converts the equipped weapon's attack speed into authoritative
/// 0.6-second combat ticks.
///
/// Creatures without equipped weapons fall back to NaturalWeapon.
fn auto_attack_interval_ticks(
    equipment: Option<&EquipmentState>,
    natural_weapon: Option<&NaturalWeapon>,
) -> Option<u32> {
    let attack_speed_seconds = equipment
        .and_then(|equipment| equipment.main_hand.as_ref())
        .and_then(|item| item.weapon)
        .map(|weapon| weapon.attack_speed_seconds)
        .or_else(|| natural_weapon.map(|weapon| weapon.attack_speed_seconds))?;

    let ticks = (attack_speed_seconds / COMBAT_TICK_SECONDS)
        .round()
        .max(1.0) as u32;

    Some(ticks)
}

/// Rolls base weapon damage and applies the percentage damage
/// modifier corresponding to the current combat style.
///
/// Examples:
///
/// melee_damage = 0.10  -> +10%
/// ranged_damage = 0.20 -> +20%
/// magic_damage = 0.05  -> +5%
fn auto_attack_damage(
    equipment: Option<&EquipmentState>,
    natural_weapon: Option<&NaturalWeapon>,
    character_stats: Option<&CharacterStats>,
    style: CombatStyle,
) -> Option<f32> {
    let mut rng = rand::rng();

    let base_damage = if let Some(weapon) = equipment
        .and_then(|equipment| equipment.main_hand.as_ref())
        .and_then(|item| item.weapon)
    {
        rng.random_range(weapon.minimum_damage..=weapon.maximum_damage)
    } else {
        let natural_weapon = natural_weapon?;

        rng.random_range(natural_weapon.minimum_damage..=natural_weapon.maximum_damage)
    };

    let damage = character_stats
        .map(|stats| match style {
            CombatStyle::Melee => {
                // Flat melee damage bonus.
                base_damage + stats.melee_damage
            }

            CombatStyle::Ranged => {
                // Flat ranged damage bonus.
                base_damage + stats.ranged_damage
            }

            CombatStyle::Magic => {
                // Percentage magic damage modifier.
                //
                // 0.05 = +5%
                base_damage * (1.0 + stats.magic_damage)
            }
        })
        .unwrap_or(base_damage);

    Some(damage)
}
