//src/server/combat/abilities/righteous_strike.rs
use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, Combatant, Enemy, EquipmentState, Faith, Health,
    },
    server::combat::{
        AttackOutcome, CombatActionState, CombatClock, CombatEncounterRegistry, CombatRecovery,
        ThreatTable, engage_player_with_hostile,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::melee_attack::resolve_melee_ability_attack;

/// Resolves a Templar Righteous Strike.
///
/// A legitimate attack attempt:
/// - consumes the current combat action
/// - begins normal weapon-speed offensive recovery
/// - generates 1 Faith
///
/// Miss, dodge, parry, and block still count as legitimate
/// attack attempts.
pub(crate) fn resolve_righteous_strike(
    attacker_entity: Entity,
    attacker_id: &TargetableId,
    attacker_profile: &ActorProfile,
    attacker_transform: &Transform,
    current_target: &CurrentTarget,
    attacker_stats: Option<&CharacterStats>,
    attacker_equipment: Option<&EquipmentState>,
    faith: &mut Faith,
    recovery: &mut CombatRecovery,
    action_state: &mut CombatActionState,
    clock: &CombatClock,
    encounters: &mut CombatEncounterRegistry,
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
) {
    let Some(attack) = resolve_melee_ability_attack(
        attacker_entity,
        attacker_transform,
        current_target,
        attacker_stats,
        attacker_equipment,
        targets,
    ) else {
        return;
    };

    // A successfully resolved attack attempt is enough to enter combat,
    //
    // even if the attack ultimately misses, is dodged, parried, or blocked.
    if let Some((_, _, _, _, _, _, _, _, Some(_), Some(mut threat))) = targets
        .iter_mut()
        .find(|(entity, _, _, _, _, _, _, _, _, _)| *entity == attack.target_entity)
    {
        engage_player_with_hostile(encounters, &mut threat, *attacker_id, attack.target_id);
    }

    // A real attack attempt occurred.
    action_state.consume(clock.tick);

    recovery.begin_offensive_recovery(clock.tick, attack.recovery_ticks);

    let faith_generation = AbilityId::RighteousStrike.definition().faith.generation;

    let gained_faith = faith.generate(faith_generation);

    match attack.outcome {
        AttackOutcome::Hit => {
            let damage = attack
                .damage
                .expect("successful melee attack must contain damage");

            let Some((_, _, _, _, mut target_health, _, _, _, target_enemy, target_threat)) =
                targets
                    .iter_mut()
                    .find(|(entity, _, _, _, _, _, _, _, _, _)| *entity == attack.target_entity)
            else {
                warn!("RIGHTEOUS STRIKE: target disappeared before damage application");
                return;
            };

            let effective_damage = target_health.damage(damage);

            // Damage generates threat only against hostile NPCs that actually
            // have an authoritative threat table.
            if target_enemy.is_some()
                && let Some(mut threat) = target_threat
            {
                threat.add_threat(*attacker_id, effective_damage);
            }

            info!(
                "RIGHTEOUS STRIKE: '{}' hit '{}' for {:.0} damage \
     (health {:.0}/{:.0}, faith {}/{}, +{})",
                attacker_profile.display_name,
                attack.target_name,
                effective_damage,
                target_health.current,
                target_health.maximum,
                faith.current,
                faith.maximum,
                gained_faith,
            );
        }
        AttackOutcome::Missed => {
            info!(
                "RIGHTEOUS STRIKE: '{}' missed '{}' (faith {}/{})",
                attacker_profile.display_name, attack.target_name, faith.current, faith.maximum,
            );
        }

        AttackOutcome::Dodged => {
            info!(
                "RIGHTEOUS STRIKE: '{}' was dodged by '{}' (faith {}/{})",
                attacker_profile.display_name, attack.target_name, faith.current, faith.maximum,
            );
        }

        AttackOutcome::Parried => {
            info!(
                "RIGHTEOUS STRIKE: '{}' was parried by '{}' (faith {}/{})",
                attacker_profile.display_name, attack.target_name, faith.current, faith.maximum,
            );
        }

        AttackOutcome::Blocked => {
            info!(
                "RIGHTEOUS STRIKE: '{}' was blocked by '{}' (faith {}/{})",
                attacker_profile.display_name, attack.target_name, faith.current, faith.maximum,
            );
        }
    }
}
