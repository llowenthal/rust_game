use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, Combatant, Enemy, EquipmentState, Faith, Health,
    },
    server::combat::{AttackOutcome, CombatActionState, CombatClock, CombatRecovery, ThreatTable},
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::melee_attack::resolve_melee_ability_attack;

/// Resolves a Templar Smite.
///
/// Smite:
/// - requires enough Faith before reaching this resolver
/// - requires a valid melee attack attempt
/// - spends Faith only after all attack validation succeeds
/// - consumes the combat action
/// - begins normal weapon-speed offensive recovery
/// - currently deals normal melee weapon damage
pub(crate) fn resolve_smite(
    attacker_entity: Entity,
    attacker_profile: &ActorProfile,
    attacker_transform: &Transform,
    current_target: &CurrentTarget,
    attacker_stats: Option<&CharacterStats>,
    attacker_equipment: Option<&EquipmentState>,
    faith: &mut Faith,
    recovery: &mut CombatRecovery,
    action_state: &mut CombatActionState,
    clock: &CombatClock,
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
    let faith_cost = AbilityId::Smite.definition().faith.cost;

    // The queue should already reject unaffordable Smite requests,
    // but keep the authoritative check here as well.
    if !faith.can_spend(faith_cost) {
        return;
    }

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

    // Reaching this point means a legitimate attack attempt occurred.
    //
    // Spend Faith even if the target ultimately dodges, parries,
    // blocks, or the opposed roll misses.
    if !faith.spend(faith_cost) {
        return;
    }

    action_state.consume(clock.tick);

    recovery.begin_offensive_recovery(clock.tick, attack.recovery_ticks);

    match attack.outcome {
        AttackOutcome::Hit => {
            let damage = attack
                .damage
                .expect("successful melee attack must contain damage");

            let Some((_, _, _, _, mut target_health, _, _, _, _, _)) = targets
                .iter_mut()
                .find(|(entity, _, _, _, _, _, _, _, _, _)| *entity == attack.target_entity)
            else {
                warn!("SMITE: target disappeared before damage application");
                return;
            };

            target_health.damage(damage);

            info!(
                "SMITE: '{}' hit '{}' for {:.0} damage \
                 (health {:.0}/{:.0}, faith {}/{}, -{})",
                attacker_profile.display_name,
                attack.target_name,
                damage,
                target_health.current,
                target_health.maximum,
                faith.current,
                faith.maximum,
                faith_cost,
            );
        }

        AttackOutcome::Missed => {
            info!(
                "SMITE: '{}' missed '{}' (faith {}/{}, -{})",
                attacker_profile.display_name,
                attack.target_name,
                faith.current,
                faith.maximum,
                faith_cost,
            );
        }

        AttackOutcome::Dodged => {
            info!(
                "SMITE: '{}' was dodged by '{}' (faith {}/{}, -{})",
                attacker_profile.display_name,
                attack.target_name,
                faith.current,
                faith.maximum,
                faith_cost,
            );
        }

        AttackOutcome::Parried => {
            info!(
                "SMITE: '{}' was parried by '{}' (faith {}/{}, -{})",
                attacker_profile.display_name,
                attack.target_name,
                faith.current,
                faith.maximum,
                faith_cost,
            );
        }

        AttackOutcome::Blocked => {
            info!(
                "SMITE: '{}' was blocked by '{}' (faith {}/{}, -{})",
                attacker_profile.display_name,
                attack.target_name,
                faith.current,
                faith.maximum,
                faith_cost,
            );
        }
    }
}
